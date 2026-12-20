mod commands;

use std::path::PathBuf;

use commands::DesktopState;
use rezonance_server::{AppService, Database};
use tauri::Manager;

fn resolve_db_path(app: &tauri::AppHandle) -> Result<PathBuf, Box<dyn std::error::Error>> {
    if let Ok(explicit_db) = std::env::var("REZONANCE_DATABASE") {
        return Ok(PathBuf::from(explicit_db));
    }

    if cfg!(debug_assertions) {
        let cwd = std::env::current_dir()?;
        let base_dir = if cwd.file_name().is_some_and(|n| n == "src-tauri") {
            cwd.parent().unwrap_or(&cwd).join(".data")
        } else {
            cwd.join(".data")
        };
        return Ok(base_dir.join("rezonance.sqlite"));
    }

    let app_dir = app.path().app_data_dir()?;
    Ok(app_dir.join("rezonance.sqlite"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let db_path = resolve_db_path(app.handle())?;
            let db = Database::open(&db_path)?;
            let service = AppService::new(db);
            app.manage(DesktopState::new(service));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::bootstrap,
            commands::search_catalog,
            commands::get_history,
            commands::export_profile,
            commands::patch_profile,
            commands::toggle_saved,
            commands::toggle_seen,
            commands::rate_item,
            commands::recommend_items,
            commands::import_anilist,
        ])
        .run(tauri::generate_context!())
        .expect("Failed to launch Rezonance");
}
