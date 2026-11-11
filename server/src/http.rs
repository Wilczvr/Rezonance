use std::collections::HashSet;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::{
    body::Bytes,
    extract::{ConnectInfo, Extension, FromRequest, Query, Request, State},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, patch, post},
    Json, Router,
};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use tower_http::services::{ServeDir, ServeFile};

use crate::auth::{build_session_cookie, SESSION_COOKIE_NAME};
use crate::error::AppError;
use crate::models::{
    AuthResponse, HealthResponse, ItemIdInput, LoginInput, OkResponse, ProfilePatch, RateInput,
    RawRecommendInput, RegisterInput, SessionResponse,
};
use crate::service::{AppService, RegisterInputPayload};

const MAX_BODY_BYTES: usize = 32_768;
const CSP: &str = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'self'; frame-ancestors 'none'; form-action 'self'";

#[derive(Clone)]
pub struct HttpConfig {
    pub allowed_origins: Arc<HashSet<String>>,
    pub allowed_hosts: Arc<HashSet<String>>,
    pub secure_cookies: bool,
    pub static_dir: Option<PathBuf>,
}

impl HttpConfig {
    pub fn for_local_port(port: u16, public_origin: Option<&str>, static_dir: Option<PathBuf>) -> Result<Self, AppError> {
        let mut allowed_origins = HashSet::new();
        let mut secure_cookies = false;

        if let Some(origin_raw) = public_origin {
            let parsed = url::Url::parse(origin_raw).map_err(|_| AppError::OriginForbidden)?;
            let is_local = matches!(parsed.host_str(), Some("localhost" | "127.0.0.1"));
            if parsed.scheme() != "https" && !is_local {
                return Err(AppError::OriginForbidden);
            }
            secure_cookies = parsed.scheme() == "https";
            allowed_origins.insert(parsed.origin().ascii_serialization());
        } else {
            allowed_origins.insert(format!("http://127.0.0.1:{port}"));
            allowed_origins.insert(format!("http://localhost:{port}"));
            // Vite dev server proxy origin during `npm run dev`
            allowed_origins.insert("http://127.0.0.1:5173".to_string());
            allowed_origins.insert("http://localhost:5173".to_string());
        }

        let allowed_hosts: HashSet<String> = allowed_origins
            .iter()
            .filter_map(|origin| {
                let parsed = url::Url::parse(origin).ok()?;
                let host = parsed.host_str()?;
                match parsed.port() {
                    Some(p) => Some(format!("{host}:{p}")),
                    None => Some(host.to_string()),
                }
            })
            .collect();

        Ok(Self {
            allowed_origins: Arc::new(allowed_origins),
            allowed_hosts: Arc::new(allowed_hosts),
            secure_cookies,
            static_dir,
        })
    }
}

#[derive(Clone)]
struct HttpState {
    service: AppService,
    config: HttpConfig,
}

pub fn build_router(service: AppService, config: HttpConfig) -> Router {
    let static_dir = config.static_dir.clone();
    let state = HttpState { service, config };

    let api = Router::new()
        .route("/health", get(health))
        .route("/auth/session", get(auth_session))
        .route("/auth/register", post(auth_register))
        .route("/auth/login", post(auth_login))
        .route("/auth/logout", post(auth_logout))
        .route("/bootstrap", get(bootstrap))
        .route("/search", get(search))
        .route("/history", get(history))
        .route("/export", get(export))
        .route("/profile", patch(patch_profile))
        .route("/saved", post(toggle_saved))
        .route("/seen", post(toggle_seen))
        .route("/ratings", post(rate_item))
        .route("/recommend", post(recommend))
        .fallback(api_not_found);

    let mut router = Router::new()
        .nest("/api", api)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            security_middleware,
        ))
        .with_state(state);

    if let Some(dir) = static_dir {
        if dir.exists() {
            let index = dir.join("index.html");
            let serve = ServeDir::new(&dir).fallback(ServeFile::new(index));
            router = router.fallback_service(serve);
        }
    }

    router
}

async fn security_middleware(
    State(state): State<HttpState>,
    req: Request,
    next: Next,
) -> Response {
    let headers = req.headers();
    let host = headers.get(header::HOST).and_then(|v| v.to_str().ok());
    if !host.is_some_and(|h| state.config.allowed_hosts.contains(h)) {
        return with_security_headers(AppError::HostForbidden.into_response(), state.config.secure_cookies);
    }

    let origin = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok());
    if let Some(orig) = origin {
        if !state.config.allowed_origins.contains(orig) {
            return with_security_headers(AppError::OriginForbidden.into_response(), state.config.secure_cookies);
        }
    }

    let is_mutating = matches!(
        *req.method(),
        Method::POST | Method::PATCH | Method::PUT | Method::DELETE
    );
    if is_mutating {
        let origin_ok = origin.is_some_and(|o| state.config.allowed_origins.contains(o));
        let client_ok = headers
            .get("x-rezonance-client")
            .and_then(|v| v.to_str().ok())
            == Some("web");
        if !origin_ok || !client_ok {
            return with_security_headers(
                AppError::ClientHeaderRequired.into_response(),
                state.config.secure_cookies,
            );
        }
    }

    let res = next.run(req).await;
    with_security_headers(res, state.config.secure_cookies)
}

fn with_security_headers(mut res: Response, secure: bool) -> Response {
    let headers = res.headers_mut();
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("same-origin"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(CSP),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(
        header::HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
    if secure {
        headers.insert(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=31536000"),
        );
    }
    res
}

struct StrictJson<T>(T);

impl<S, T> FromRequest<S> for StrictJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let content_type = req
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if !content_type.starts_with("application/json") {
            return Err(AppError::UnsupportedMediaType);
        }

        let bytes = Bytes::from_request(req, state)
            .await
            .map_err(|_| AppError::PayloadTooLarge)?;
        if bytes.len() > MAX_BODY_BYTES {
            return Err(AppError::PayloadTooLarge);
        }

        let slice = if bytes.is_empty() { b"{}" } else { bytes.as_ref() };
        let val: serde_json::Value =
            serde_json::from_slice(slice).map_err(|_| AppError::InvalidJson)?;
        if !val.is_object() {
            return Err(AppError::InvalidJson);
        }
        let typed = serde_json::from_value(val).map_err(|_| AppError::InvalidJson)?;
        Ok(Self(typed))
    }
}

fn extract_cookie_token(headers: &HeaderMap) -> Option<String> {
    let cookie_header = headers.get(header::COOKIE)?.to_str().ok()?;
    for part in cookie_header.split(';') {
        let trimmed = part.trim();
        if let Some(val) = trimmed.strip_prefix(&format!("{SESSION_COOKIE_NAME}=")) {
            return Some(val.to_string());
        }
    }
    None
}

fn remote_key(headers: &HeaderMap, addr: Option<SocketAddr>) -> String {
    if let Some(ip) = addr {
        return ip.ip().to_string();
    }
    headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("local")
        .to_string()
}

fn no_store_json<T: serde::Serialize>(status: StatusCode, payload: T) -> Response {
    let mut res = (status, Json(payload)).into_response();
    res.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("no-store"),
    );
    res
}

async fn require_authenticated(
    state: &HttpState,
    headers: &HeaderMap,
    is_mutating: bool,
) -> Result<(crate::models::SessionRecord, Option<String>), AppError> {
    let raw_token = extract_cookie_token(headers);
    let session = state
        .service
        .session_from_token(raw_token.as_deref())
        .await?
        .ok_or(AppError::Unauthorized)?;

    if is_mutating {
        let csrf = headers
            .get("x-csrf-token")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if csrf != session.csrf_token {
            return Err(AppError::CsrfInvalid);
        }
    }

    Ok((session, raw_token))
}

async fn health() -> Response {
    no_store_json(
        StatusCode::OK,
        HealthResponse {
            status: "ok",
            version: "2.0.0",
        },
    )
}

async fn auth_session(State(state): State<HttpState>, headers: HeaderMap) -> Result<Response, AppError> {
    let token = extract_cookie_token(&headers);
    let session = state.service.session_from_token(token.as_deref()).await?;
    let payload = match session {
        Some(s) => SessionResponse {
            user: Some(crate::models::PublicUser {
                id: s.user_id,
                email: s.email,
                created_at: None,
            }),
            csrf: Some(s.csrf_token),
        },
        None => SessionResponse {
            user: None,
            csrf: None,
        },
    };
    Ok(no_store_json(StatusCode::OK, payload))
}

async fn auth_register(
    State(state): State<HttpState>,
    headers: HeaderMap,
    addr: Option<Extension<ConnectInfo<SocketAddr>>>,
    StrictJson(input): StrictJson<RegisterInput>,
) -> Result<Response, AppError> {
    let old_token = extract_cookie_token(&headers);
    let remote = remote_key(&headers, addr.map(|Extension(a)| a.0));
    let issued = state
        .service
        .register(
            &remote,
            RegisterInputPayload {
                email: input.email,
                password: input.password,
                name: input.name,
            },
            old_token.as_deref(),
        )
        .await?;

    let mut res = no_store_json(
        StatusCode::CREATED,
        AuthResponse {
            user: issued.user,
            csrf: issued.csrf,
        },
    );
    let cookie = build_session_cookie(Some(&issued.token), state.config.secure_cookies);
    if let Ok(val) = HeaderValue::from_str(&cookie) {
        res.headers_mut().insert(header::SET_COOKIE, val);
    }
    Ok(res)
}

async fn auth_login(
    State(state): State<HttpState>,
    headers: HeaderMap,
    addr: Option<Extension<ConnectInfo<SocketAddr>>>,
    StrictJson(input): StrictJson<LoginInput>,
) -> Result<Response, AppError> {
    let old_token = extract_cookie_token(&headers);
    let remote = remote_key(&headers, addr.map(|Extension(a)| a.0));
    let issued = state
        .service
        .login(&remote, input, old_token.as_deref())
        .await?;

    let mut res = no_store_json(
        StatusCode::OK,
        AuthResponse {
            user: issued.user,
            csrf: issued.csrf,
        },
    );
    let cookie = build_session_cookie(Some(&issued.token), state.config.secure_cookies);
    if let Ok(val) = HeaderValue::from_str(&cookie) {
        res.headers_mut().insert(header::SET_COOKIE, val);
    }
    Ok(res)
}

async fn auth_logout(
    State(state): State<HttpState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let (_, raw_token) = require_authenticated(&state, &headers, true).await?;
    state.service.logout(raw_token.as_deref()).await?;

    let mut res = no_store_json(StatusCode::OK, OkResponse { ok: true });
    let cookie = build_session_cookie(None, state.config.secure_cookies);
    if let Ok(val) = HeaderValue::from_str(&cookie) {
        res.headers_mut().insert(header::SET_COOKIE, val);
    }
    Ok(res)
}

async fn bootstrap(
    State(state): State<HttpState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let (session, _) = require_authenticated(&state, &headers, false).await?;
    let payload = state
        .service
        .bootstrap(crate::models::PublicUser {
            id: session.user_id,
            email: session.email,
            created_at: None,
        })
        .await?;
    Ok(no_store_json(StatusCode::OK, payload))
}

#[derive(Deserialize)]
struct SearchQuery {
    q: Option<String>,
}

async fn search(
    State(state): State<HttpState>,
    headers: HeaderMap,
    Query(query): Query<SearchQuery>,
) -> Result<Response, AppError> {
    let _ = require_authenticated(&state, &headers, false).await?;
    let results = state
        .service
        .search_catalog(query.q.as_deref().unwrap_or(""))
        .await?;
    Ok(no_store_json(StatusCode::OK, results))
}

async fn history(
    State(state): State<HttpState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let (session, _) = require_authenticated(&state, &headers, false).await?;
    let results = state.service.history(&session.user_id).await?;
    Ok(no_store_json(StatusCode::OK, results))
}

async fn export(
    State(state): State<HttpState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let (session, _) = require_authenticated(&state, &headers, false).await?;
    let payload = state
        .service
        .export(crate::models::PublicUser {
            id: session.user_id,
            email: session.email,
            created_at: None,
        })
        .await?;
    Ok(no_store_json(StatusCode::OK, payload))
}

async fn patch_profile(
    State(state): State<HttpState>,
    headers: HeaderMap,
    StrictJson(patch): StrictJson<ProfilePatch>,
) -> Result<Response, AppError> {
    let (session, _) = require_authenticated(&state, &headers, true).await?;
    let profile = state
        .service
        .patch_profile(&session.user_id, patch)
        .await?;
    Ok(no_store_json(StatusCode::OK, profile))
}

async fn toggle_saved(
    State(state): State<HttpState>,
    headers: HeaderMap,
    StrictJson(input): StrictJson<ItemIdInput>,
) -> Result<Response, AppError> {
    let (session, _) = require_authenticated(&state, &headers, true).await?;
    let profile = state
        .service
        .toggle_saved(&session.user_id, &input.id)
        .await?;
    Ok(no_store_json(StatusCode::OK, profile))
}

async fn toggle_seen(
    State(state): State<HttpState>,
    headers: HeaderMap,
    StrictJson(input): StrictJson<ItemIdInput>,
) -> Result<Response, AppError> {
    let (session, _) = require_authenticated(&state, &headers, true).await?;
    let profile = state
        .service
        .toggle_seen(&session.user_id, &input.id)
        .await?;
    Ok(no_store_json(StatusCode::OK, profile))
}

async fn rate_item(
    State(state): State<HttpState>,
    headers: HeaderMap,
    StrictJson(input): StrictJson<RateInput>,
) -> Result<Response, AppError> {
    let (session, _) = require_authenticated(&state, &headers, true).await?;
    let profile = state
        .service
        .rate_item(&session.user_id, &input.id, input.rating)
        .await?;
    Ok(no_store_json(StatusCode::OK, profile))
}

async fn recommend(
    State(state): State<HttpState>,
    headers: HeaderMap,
    StrictJson(input): StrictJson<RawRecommendInput>,
) -> Result<Response, AppError> {
    let (session, _) = require_authenticated(&state, &headers, true).await?;
    let response = state
        .service
        .recommend_for_user(&session.user_id, input)
        .await?;
    Ok(no_store_json(StatusCode::OK, response))
}

async fn api_not_found(State(state): State<HttpState>, headers: HeaderMap) -> Result<Response, AppError> {
    let _ = require_authenticated(&state, &headers, false).await?;
    Err(AppError::NotFound)
}
