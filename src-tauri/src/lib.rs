mod commands;

use std::path::PathBuf;

use commands::DesktopState;
use rezonance_server::{AppService, Database};
use tauri::Manager;

fn resolve_data_paths(app: &tauri::AppHandle) -> Result<(PathBuf, PathBuf), Box<dyn std::error::Error>> {
    if let Ok(explicit_db) = std::env::var("REZONANCE_DATABASE") {
        let db_path = PathBuf::from(explicit_db);
        let token_path = db_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| p.join("desktop.session"))
            .unwrap_or_else(|| PathBuf::from(".data/desktop.session"));
        return Ok((db_path, token_path));
    }

    if cfg!(debug_assertions) {
        let cwd = std::env::current_dir()?;
        let base_dir = if cwd.file_name().is_some_and(|n| n == "src-tauri") {
            cwd.parent().unwrap_or(&cwd).join(".data")
        } else {
            cwd.join(".data")
        };
        return Ok((
            base_dir.join("rezonance.sqlite"),
            base_dir.join("desktop.session"),
        ));
    }

    let app_dir = app.path().app_data_dir()?;
    Ok((
        app_dir.join("rezonance.sqlite"),
        app_dir.join("desktop.session"),
    ))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let (db_path, token_path) = resolve_data_paths(app.handle())?;
            let db = Database::open(&db_path)?;
            let service = AppService::new(db);
            app.manage(DesktopState::new(service, token_path));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::auth_session,
            commands::auth_register,
            commands::auth_login,
            commands::auth_logout,
            commands::bootstrap,
            commands::search_catalog,
            commands::get_history,
            commands::export_profile,
            commands::patch_profile,
            commands::toggle_saved,
            commands::toggle_seen,
            commands::rate_item,
            commands::recommend_items,
        ])
        .run(tauri::generate_context!())
        .expect("Failed to launch Rezonance");
}
