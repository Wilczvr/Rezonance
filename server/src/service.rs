use std::collections::HashSet;
use std::sync::Arc;

use chrono::{SecondsFormat, Utc};
use tokio::sync::Semaphore;
use uuid::Uuid;

use crate::auth::{
    digest_token, dummy_hash, generate_token, hash_password, is_valid_token, normalize_email,
    validate_password, validate_profile_name, verify_password, SESSION_TTL_MS, THROTTLE_WINDOW_MS,
};
use crate::catalog::{recommend, search, validate_recommendation};
use crate::db::Database;
use crate::error::AppError;
use crate::models::{
    BootstrapResponse, ExportResponse, HistoryEntry, LoginInput, MediaItem, MediaType, Profile,
    ProfilePatch, PublicUser, RawRecommendInput, RecommendMode, RecommendResponse,
    RecommendationFilters, RecommendationInput, SessionRecord, GENRES,
};

#[derive(Clone)]
pub struct AppService {
    db: Database,
    hash_semaphore: Arc<Semaphore>,
}

pub struct IssuedSession {
    pub user: PublicUser,
    pub token: String,
    pub csrf: String,
}

impl AppService {
    pub fn new(db: Database) -> Self {
        Self {
            db,
            hash_semaphore: Arc::new(Semaphore::new(2)),
        }
    }

    pub fn db(&self) -> &Database {
        &self.db
    }

    pub async fn session_from_token(
        &self,
        raw_token: Option<&str>,
    ) -> Result<Option<SessionRecord>, AppError> {
        let Some(token) = raw_token else {
            return Ok(None);
        };
        if !is_valid_token(token) {
            return Ok(None);
        }
        let token_hash = digest_token(token);
        let now = Utc::now().timestamp_millis();
        self.db
            .run(move |conn| Database::find_valid_session_sync(conn, &token_hash, now))
            .await
    }

    pub async fn register(
        &self,
        remote_key: &str,
        input: RegisterInputPayload,
        old_token: Option<&str>,
    ) -> Result<IssuedSession, AppError> {
        let email = normalize_email(input.email.as_deref())?;
        let password = validate_password(input.password.as_deref())?.to_string();
        let name = validate_profile_name(input.name.as_deref())?;

        self.enforce_throttles(remote_key, &email).await?;

        let _permit = self
            .hash_semaphore
            .clone()
            .try_acquire_owned()
            .map_err(|_| AppError::ServerBusy)?;

        let password_hash = tokio::task::spawn_blocking(move || hash_password(&password))
            .await
            .map_err(AppError::internal)??;

        let user_id = Uuid::new_v4().to_string();
        let now = Utc::now().timestamp_millis();
        let profile = Profile::empty(name);

        let user = self
            .db
            .run(move |conn| {
                Database::create_user_with_profile_sync(
                    conn,
                    &user_id,
                    &email,
                    &password_hash,
                    &profile,
                    now,
                )
            })
            .await?;

        self.issue_session(user, old_token).await
    }

    pub async fn login(
        &self,
        remote_key: &str,
        input: LoginInput,
        old_token: Option<&str>,
    ) -> Result<IssuedSession, AppError> {
        let email = normalize_email(input.email.as_deref())?;
        let password = match input.password {
            Some(pw) if pw.chars().count() <= 128 => pw,
            _ => return Err(AppError::InvalidCredentials),
        };

        self.enforce_throttles(remote_key, &email).await?;

        let _permit = self
            .hash_semaphore
            .clone()
            .try_acquire_owned()
            .map_err(|_| AppError::ServerBusy)?;

        let email_lookup = email.clone();
        let stored_user = self
            .db
            .run(move |conn| Database::find_user_by_email_sync(conn, &email_lookup))
            .await?;

        let target_hash = stored_user
            .as_ref()
            .map(|u| u.password_hash.clone())
            .unwrap_or_else(|| dummy_hash().to_string());

        let valid =
            tokio::task::spawn_blocking(move || verify_password(&password, &target_hash))
                .await
                .map_err(AppError::internal)?;

        let Some(user) = stored_user.filter(|_| valid) else {
            return Err(AppError::InvalidCredentials);
        };

        let public_user = PublicUser {
            id: user.id,
            email: user.email,
            created_at: Some(user.created_at),
        };

        self.issue_session(public_user, old_token).await
    }

    pub async fn logout(&self, raw_token: Option<&str>) -> Result<(), AppError> {
        let Some(token) = raw_token.filter(|t| is_valid_token(t)) else {
            return Ok(());
        };
        let token_hash = digest_token(token);
        self.db
            .run(move |conn| Database::revoke_session_sync(conn, &token_hash))
            .await
    }

    pub async fn bootstrap(&self, user: PublicUser) -> Result<BootstrapResponse, AppError> {
        let user_id = user.id.clone();
        let (catalog, profile) = self
            .db
            .run(move |conn| {
                let catalog = Database::read_catalog_sync(conn)?;
                let profile = Database::read_profile_sync(conn, &user_id)?;
                Ok((catalog, profile))
            })
            .await?;

        let creators = unique_creators(&catalog);
        let recommendations = recommend(
            &catalog,
            &RecommendationInput {
                media_type: MediaType::Movies,
                mode: RecommendMode::Taste,
                query: String::new(),
                seed_id: None,
                moods: Vec::new(),
                filters: RecommendationFilters::default(),
            },
            &profile,
        );

        Ok(BootstrapResponse {
            catalog,
            profile,
            user: PublicUser {
                id: user.id,
                email: user.email,
                created_at: None,
            },
            genres: GENRES.to_vec(),
            creators,
            recommendations,
        })
    }

    pub async fn search_catalog(&self, query: &str) -> Result<Vec<MediaItem>, AppError> {
        let truncated: String = query.chars().take(200).collect();
        let catalog = self.db.run(|conn| Database::read_catalog_sync(conn)).await?;
        Ok(search(&catalog, &truncated))
    }

    pub async fn history(&self, user_id: &str) -> Result<Vec<HistoryEntry>, AppError> {
        let uid = user_id.to_string();
        let profile = self
            .db
            .run(move |conn| Database::read_profile_sync(conn, &uid))
            .await?;
        Ok(profile.history)
    }

    pub async fn export(&self, user: PublicUser) -> Result<ExportResponse, AppError> {
        let uid = user.id.clone();
        let profile = self
            .db
            .run(move |conn| Database::read_profile_sync(conn, &uid))
            .await?;
        Ok(ExportResponse {
            application: "Rezonance",
            version: 2,
            exported_at: Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
            account: PublicUser {
                id: user.id,
                email: user.email,
                created_at: None,
            },
            profile,
        })
    }

    pub async fn patch_profile(
        &self,
        user_id: &str,
        patch: ProfilePatch,
    ) -> Result<Profile, AppError> {
        let uid = user_id.to_string();
        let now = Utc::now().timestamp_millis();

        self.db
            .run(move |conn| {
                let catalog = Database::read_catalog_sync(conn)?;
                let creators = unique_creators(&catalog);
                let mut profile = Database::read_profile_sync(conn, &uid)?;

                if let Some(name_val) = patch.name {
                    let s = name_val.as_str().ok_or(AppError::InvalidProfileName)?;
                    profile.name = validate_profile_name(Some(s))?;
                }

                if let Some(genres_val) = patch.genres {
                    let arr = genres_val.as_array().ok_or(AppError::UnknownGenre)?;
                    let mut next = Vec::with_capacity(arr.len());
                    let mut seen = HashSet::new();
                    for val in arr {
                        let g = val.as_str().ok_or(AppError::UnknownGenre)?;
                        if !GENRES.contains(&g) {
                            return Err(AppError::UnknownGenre);
                        }
                        if seen.insert(g.to_string()) {
                            next.push(g.to_string());
                        }
                    }
                    profile.genres = next;
                }

                if let Some(creators_val) = patch.creators {
                    let arr = creators_val.as_array().ok_or(AppError::UnknownCreator)?;
                    let mut next = Vec::with_capacity(arr.len());
                    let mut seen = HashSet::new();
                    for val in arr {
                        let c = val.as_str().ok_or(AppError::UnknownCreator)?;
                        if !creators.iter().any(|known| known == c) {
                            return Err(AppError::UnknownCreator);
                        }
                        if seen.insert(c.to_string()) {
                            next.push(c.to_string());
                        }
                    }
                    profile.creators = next;
                }

                if let Some(settings) = patch.settings {
                    if let Some(v) = settings.compact {
                        profile.settings.compact = v.as_bool().ok_or(AppError::InvalidSetting)?;
                    }
                    if let Some(v) = settings.animations {
                        profile.settings.animations =
                            v.as_bool().ok_or(AppError::InvalidSetting)?;
                    }
                    if let Some(v) = settings.hide_seen {
                        profile.settings.hide_seen = v.as_bool().ok_or(AppError::InvalidSetting)?;
                    }
                    if let Some(v) = settings.font_scale {
                        let n = v.as_f64().ok_or(AppError::InvalidFontScale)?;
                        if !n.is_finite() || !(1.0..=2.0).contains(&n) {
                            return Err(AppError::InvalidFontScale);
                        }
                        profile.settings.font_scale = (n * 20.0).round() / 20.0;
                    }
                    if let Some(v) = settings.language {
                        match v {
                            serde_json::Value::Null => profile.settings.language = None,
                            serde_json::Value::String(lang)
                                if lang == "pl" || lang == "en" =>
                            {
                                profile.settings.language = Some(lang);
                            }
                            _ => return Err(AppError::InvalidLanguage),
                        }
                    }
                }

                Database::save_profile_sync(conn, &uid, &profile, now)?;
                Ok(profile)
            })
            .await
    }

    pub async fn toggle_saved(&self, user_id: &str, id: &str) -> Result<Profile, AppError> {
        self.toggle_collection_item(user_id, id, CollectionList::Saved)
            .await
    }

    pub async fn toggle_seen(&self, user_id: &str, id: &str) -> Result<Profile, AppError> {
        self.toggle_collection_item(user_id, id, CollectionList::Seen)
            .await
    }

    async fn toggle_collection_item(
        &self,
        user_id: &str,
        id: &str,
        list: CollectionList,
    ) -> Result<Profile, AppError> {
        let uid = user_id.to_string();
        let item_id = id.to_string();
        let now = Utc::now().timestamp_millis();

        self.db
            .run(move |conn| {
                let catalog = Database::read_catalog_sync(conn)?;
                if !catalog.iter().any(|x| x.id == item_id) {
                    return Err(AppError::ItemNotFound);
                }
                let mut profile = Database::read_profile_sync(conn, &uid)?;
                let target = match list {
                    CollectionList::Saved => &mut profile.saved,
                    CollectionList::Seen => &mut profile.seen,
                };
                if target.contains(&item_id) {
                    target.retain(|x| x != &item_id);
                } else {
                    target.insert(0, item_id);
                }
                Database::save_profile_sync(conn, &uid, &profile, now)?;
                Ok(profile)
            })
            .await
    }

    pub async fn rate_item(
        &self,
        user_id: &str,
        id: &str,
        rating_val: serde_json::Value,
    ) -> Result<Profile, AppError> {
        let rating = rating_val
            .as_i64()
            .filter(|&n| (0..=5).contains(&n))
            .map(|n| n as u8)
            .ok_or(AppError::InvalidRating)?;

        let uid = user_id.to_string();
        let item_id = id.to_string();
        let now = Utc::now().timestamp_millis();

        self.db
            .run(move |conn| {
                let catalog = Database::read_catalog_sync(conn)?;
                if !catalog.iter().any(|x| x.id == item_id) {
                    return Err(AppError::ItemNotFound);
                }
                let mut profile = Database::read_profile_sync(conn, &uid)?;
                if rating > 0 {
                    profile.ratings.insert(item_id, rating);
                } else {
                    profile.ratings.remove(&item_id);
                }
                Database::save_profile_sync(conn, &uid, &profile, now)?;
                Ok(profile)
            })
            .await
    }

    pub async fn recommend_for_user(
        &self,
        user_id: &str,
        raw: RawRecommendInput,
    ) -> Result<RecommendResponse, AppError> {
        let uid = user_id.to_string();
        let now = Utc::now().timestamp_millis();

        self.db
            .run(move |conn| {
                let catalog = Database::read_catalog_sync(conn)?;
                let input = validate_recommendation(raw, &catalog)?;
                let mut profile = Database::read_profile_sync(conn, &uid)?;
                let results = recommend(&catalog, &input, &profile);

                let entry = HistoryEntry {
                    id: Uuid::new_v4().to_string(),
                    at: Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
                    media_type: input.media_type,
                    mode: input.mode,
                    query: input.query,
                    seed_id: input.seed_id,
                    moods: input.moods,
                    filters: input.filters,
                    result_ids: results.iter().map(|r| r.item.id.clone()).collect(),
                };

                if !catalog.is_empty() {
                    profile.history.insert(0, entry.clone());
                    profile.history.truncate(100);
                }
                Database::save_profile_sync(conn, &uid, &profile, now)?;

                Ok(RecommendResponse {
                    results,
                    entry,
                    profile,
                })
            })
            .await
    }

    async fn enforce_throttles(&self, remote_key: &str, email: &str) -> Result<(), AppError> {
        let ip_key = format!("ip:{remote_key}");
        let email_key = format!("email:{email}");
        let now = Utc::now().timestamp_millis();

        self.db
            .run(move |conn| {
                Database::check_and_increment_throttle_sync(
                    conn,
                    &ip_key,
                    50,
                    THROTTLE_WINDOW_MS,
                    now,
                )?;
                Database::check_and_increment_throttle_sync(
                    conn,
                    &email_key,
                    12,
                    THROTTLE_WINDOW_MS,
                    now,
                )?;
                Ok(())
            })
            .await
    }

    async fn issue_session(
        &self,
        user: PublicUser,
        old_token: Option<&str>,
    ) -> Result<IssuedSession, AppError> {
        let token = generate_token();
        let csrf = generate_token();
        let token_hash = digest_token(&token);
        let old_token_hash = old_token.filter(|t| is_valid_token(t)).map(digest_token);
        let now = Utc::now().timestamp_millis();
        let expires_at = now + SESSION_TTL_MS;
        let user_id = user.id.clone();
        let csrf_clone = csrf.clone();

        self.db
            .run(move |conn| {
                Database::create_session_sync(
                    conn,
                    &user_id,
                    old_token_hash.as_deref(),
                    &token_hash,
                    &csrf_clone,
                    now,
                    expires_at,
                )
            })
            .await?;

        Ok(IssuedSession { user, token, csrf })
    }
}

pub struct RegisterInputPayload {
    pub email: Option<String>,
    pub password: Option<String>,
    pub name: Option<String>,
}

#[derive(Clone, Copy)]
enum CollectionList {
    Saved,
    Seen,
}

fn unique_creators(catalog: &[MediaItem]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut creators = Vec::new();
    for item in catalog {
        if seen.insert(item.creator.clone()) {
            creators.push(item.creator.clone());
        }
    }
    creators
}
