use std::path::PathBuf;

use rezonance_server::error::{AppError, ErrorPayload};
use rezonance_server::models::{
    AuthResponse, BootstrapResponse, ExportResponse, HistoryEntry, LoginInput, MediaItem,
    OkResponse, Profile, ProfilePatch, PublicUser, RawRecommendInput, RecommendResponse,
    RegisterInput, SessionRecord, SessionResponse,
};
use rezonance_server::{AppService, RegisterInputPayload};
use tauri::State;
use tokio::sync::Mutex;

pub struct DesktopState {
    pub service: AppService,
    pub token_path: PathBuf,
    pub session_token: Mutex<Option<String>>,
}

impl DesktopState {
    pub fn new(service: AppService, token_path: PathBuf) -> Self {
        let initial_token = std::fs::read_to_string(&token_path)
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        Self {
            service,
            token_path,
            session_token: Mutex::new(initial_token),
        }
    }

    async fn persist_token(&self, token: Option<&str>) {
        let mut guard = self.session_token.lock().await;
        match token {
            Some(t) => {
                *guard = Some(t.to_string());
                if let Some(parent) = self.token_path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = write_private_file(&self.token_path, t);
            }
            None => {
                *guard = None;
                let _ = std::fs::remove_file(&self.token_path);
            }
        }
    }

    async fn current_token(&self) -> Option<String> {
        self.session_token.lock().await.clone()
    }

    async fn require_session(&self) -> Result<SessionRecord, ErrorPayload> {
        let token = self.current_token().await;
        let session = self
            .service
            .session_from_token(token.as_deref())
            .await
            .map_err(|e| e.payload())?;
        match session {
            Some(s) => Ok(s),
            None => {
                if token.is_some() {
                    self.persist_token(None).await;
                }
                Err(AppError::Unauthorized.payload())
            }
        }
    }
}

fn write_private_file(path: &PathBuf, content: &str) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .mode(0o600)
            .open(path)?;
        file.write_all(content.as_bytes())
    }
    #[cfg(not(unix))]
    {
        std::fs::write(path, content)
    }
}

#[tauri::command]
pub async fn auth_session(state: State<'_, DesktopState>) -> Result<SessionResponse, ErrorPayload> {
    let token = state.current_token().await;
    let session = state
        .service
        .session_from_token(token.as_deref())
        .await
        .map_err(|e| e.payload())?;
    match session {
        Some(s) => Ok(SessionResponse {
            user: Some(PublicUser {
                id: s.user_id,
                email: s.email,
                created_at: None,
            }),
            csrf: Some(s.csrf_token),
        }),
        None => {
            if token.is_some() {
                state.persist_token(None).await;
            }
            Ok(SessionResponse {
                user: None,
                csrf: None,
            })
        }
    }
}

#[tauri::command]
pub async fn auth_register(
    state: State<'_, DesktopState>,
    input: RegisterInput,
) -> Result<AuthResponse, ErrorPayload> {
    let old_token = state.current_token().await;
    let issued = state
        .service
        .register(
            "desktop",
            RegisterInputPayload {
                email: input.email,
                password: input.password,
                name: input.name,
            },
            old_token.as_deref(),
        )
        .await
        .map_err(|e| e.payload())?;

    state.persist_token(Some(&issued.token)).await;
    Ok(AuthResponse {
        user: issued.user,
        csrf: issued.csrf,
    })
}

#[tauri::command]
pub async fn auth_login(
    state: State<'_, DesktopState>,
    input: LoginInput,
) -> Result<AuthResponse, ErrorPayload> {
    let old_token = state.current_token().await;
    let issued = state
        .service
        .login("desktop", input, old_token.as_deref())
        .await
        .map_err(|e| e.payload())?;

    state.persist_token(Some(&issued.token)).await;
    Ok(AuthResponse {
        user: issued.user,
        csrf: issued.csrf,
    })
}

#[tauri::command]
pub async fn auth_logout(state: State<'_, DesktopState>) -> Result<OkResponse, ErrorPayload> {
    let token = state.current_token().await;
    state
        .service
        .logout(token.as_deref())
        .await
        .map_err(|e| e.payload())?;
    state.persist_token(None).await;
    Ok(OkResponse { ok: true })
}

#[tauri::command]
pub async fn bootstrap(state: State<'_, DesktopState>) -> Result<BootstrapResponse, ErrorPayload> {
    let session = state.require_session().await?;
    state
        .service
        .bootstrap(PublicUser {
            id: session.user_id,
            email: session.email,
            created_at: None,
        })
        .await
        .map_err(|e| e.payload())
}

#[tauri::command]
pub async fn search_catalog(
    state: State<'_, DesktopState>,
    query: String,
) -> Result<Vec<MediaItem>, ErrorPayload> {
    let _ = state.require_session().await?;
    state
        .service
        .search_catalog(&query)
        .await
        .map_err(|e| e.payload())
}

#[tauri::command]
pub async fn get_history(state: State<'_, DesktopState>) -> Result<Vec<HistoryEntry>, ErrorPayload> {
    let session = state.require_session().await?;
    state
        .service
        .history(&session.user_id)
        .await
        .map_err(|e| e.payload())
}

#[tauri::command]
pub async fn export_profile(state: State<'_, DesktopState>) -> Result<ExportResponse, ErrorPayload> {
    let session = state.require_session().await?;
    state
        .service
        .export(PublicUser {
            id: session.user_id,
            email: session.email,
            created_at: None,
        })
        .await
        .map_err(|e| e.payload())
}

#[tauri::command]
pub async fn patch_profile(
    state: State<'_, DesktopState>,
    patch: ProfilePatch,
) -> Result<Profile, ErrorPayload> {
    let session = state.require_session().await?;
    state
        .service
        .patch_profile(&session.user_id, patch)
        .await
        .map_err(|e| e.payload())
}

#[tauri::command]
pub async fn toggle_saved(
    state: State<'_, DesktopState>,
    id: String,
) -> Result<Profile, ErrorPayload> {
    let session = state.require_session().await?;
    state
        .service
        .toggle_saved(&session.user_id, &id)
        .await
        .map_err(|e| e.payload())
}

#[tauri::command]
pub async fn toggle_seen(
    state: State<'_, DesktopState>,
    id: String,
) -> Result<Profile, ErrorPayload> {
    let session = state.require_session().await?;
    state
        .service
        .toggle_seen(&session.user_id, &id)
        .await
        .map_err(|e| e.payload())
}

#[tauri::command]
pub async fn rate_item(
    state: State<'_, DesktopState>,
    id: String,
    rating: serde_json::Value,
) -> Result<Profile, ErrorPayload> {
    let session = state.require_session().await?;
    state
        .service
        .rate_item(&session.user_id, &id, rating)
        .await
        .map_err(|e| e.payload())
}

#[tauri::command]
pub async fn recommend_items(
    state: State<'_, DesktopState>,
    input: RawRecommendInput,
) -> Result<RecommendResponse, ErrorPayload> {
    let session = state.require_session().await?;
    state
        .service
        .recommend_for_user(&session.user_id, input)
        .await
        .map_err(|e| e.payload())
}
