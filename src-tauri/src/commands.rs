use rezonance_server::error::ErrorPayload;
use rezonance_server::models::{
    AniListImportResponse, BootstrapResponse, ExportResponse, HistoryEntry, MediaItem, Profile,
    ProfilePatch, RawRecommendInput, RecommendResponse,
};
use rezonance_server::AppService;
use tauri::State;

pub struct DesktopState {
    pub service: AppService,
}

impl DesktopState {
    pub fn new(service: AppService) -> Self {
        Self { service }
    }
}

#[tauri::command]
pub async fn bootstrap(state: State<'_, DesktopState>) -> Result<BootstrapResponse, ErrorPayload> {
    state.service.bootstrap().await.map_err(|e| e.payload())
}

#[tauri::command]
pub async fn search_catalog(
    state: State<'_, DesktopState>,
    query: String,
) -> Result<Vec<MediaItem>, ErrorPayload> {
    state
        .service
        .search_catalog(&query)
        .await
        .map_err(|e| e.payload())
}

#[tauri::command]
pub async fn get_history(state: State<'_, DesktopState>) -> Result<Vec<HistoryEntry>, ErrorPayload> {
    state.service.history().await.map_err(|e| e.payload())
}

#[tauri::command]
pub async fn export_profile(state: State<'_, DesktopState>) -> Result<ExportResponse, ErrorPayload> {
    state.service.export().await.map_err(|e| e.payload())
}

#[tauri::command]
pub async fn patch_profile(
    state: State<'_, DesktopState>,
    patch: ProfilePatch,
) -> Result<Profile, ErrorPayload> {
    state
        .service
        .patch_profile(patch)
        .await
        .map_err(|e| e.payload())
}

#[tauri::command]
pub async fn toggle_saved(
    state: State<'_, DesktopState>,
    id: String,
) -> Result<Profile, ErrorPayload> {
    state
        .service
        .toggle_saved(&id)
        .await
        .map_err(|e| e.payload())
}

#[tauri::command]
pub async fn toggle_seen(
    state: State<'_, DesktopState>,
    id: String,
) -> Result<Profile, ErrorPayload> {
    state
        .service
        .toggle_seen(&id)
        .await
        .map_err(|e| e.payload())
}

#[tauri::command]
pub async fn rate_item(
    state: State<'_, DesktopState>,
    id: String,
    rating: serde_json::Value,
) -> Result<Profile, ErrorPayload> {
    state
        .service
        .rate_item(&id, rating)
        .await
        .map_err(|e| e.payload())
}

#[tauri::command]
pub async fn recommend_items(
    state: State<'_, DesktopState>,
    input: RawRecommendInput,
) -> Result<RecommendResponse, ErrorPayload> {
    state
        .service
        .recommend(input)
        .await
        .map_err(|e| e.payload())
}

#[tauri::command]
pub async fn import_anilist(
    state: State<'_, DesktopState>,
    username: String,
) -> Result<AniListImportResponse, ErrorPayload> {
    state
        .service
        .import_anilist(&username)
        .await
        .map_err(|e| e.payload())
}
