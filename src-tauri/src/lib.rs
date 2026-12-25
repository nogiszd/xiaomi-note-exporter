mod commands;
mod db;
mod error;
mod models;
mod services;
mod state;
#[cfg(test)]
mod tests;

use std::{fs, io};

use tauri::Manager;

use crate::{
    db::sessions::init_db,
    services::{settings, update},
    state::AppState,
};

#[tauri::command]
fn close_splashscreen(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(splashscreen_window) = app.get_webview_window("splashscreen") {
        splashscreen_window
            .close()
            .map_err(|error| error.to_string())?;
    }

    let main_window = app
        .get_webview_window("main")
        .ok_or_else(|| String::from("Main window not found"))?;

    main_window.show().map_err(|error| error.to_string())?;
    main_window.set_focus().map_err(|error| error.to_string())?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "windows")]
    {
        // Safety: this runs at startup before worker threads are spawned.
        std::env::set_var(
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
            "--disable-features=CalculateNativeWinOcclusion",
        );
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .map_err(|error| io::Error::other(error.to_string()))?;
            fs::create_dir_all(&app_data_dir)?;

            let db_path = app_data_dir.join("sessions.db");
            let settings_path = app_data_dir.join("settings.json");
            let documents_dir = app
                .path()
                .document_dir()
                .unwrap_or_else(|_| app_data_dir.clone());
            init_db(&db_path).map_err(|error| io::Error::other(error.to_string()))?;
            settings::bootstrap_settings(&settings_path, &documents_dir)
                .map_err(|error| io::Error::other(error.to_string()))?;
            app.manage(AppState::new(db_path, settings_path));
            update::remove_old_installers_in_background();
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::export::start_export,
            commands::export::download_scrape_image,
            commands::export::cancel_export,
            commands::export::report_export_total,
            commands::export::get_scrape_resume_point,
            commands::export::append_scraped_note,
            commands::export::finish_scrape,
            commands::export::fail_scrape,
            commands::sessions::get_sessions,
            commands::sessions::get_session,
            commands::sessions::delete_session,
            commands::files::read_export_file,
            commands::files::write_export_file,
            commands::files::list_export_files,
            commands::files::open_in_explorer,
            commands::converter::convert_to_json,
            commands::settings::get_app_settings,
            commands::settings::update_app_settings,
            commands::settings::check_latest_release_version,
            commands::update::install_update,
            close_splashscreen
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
