use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Emitter, Manager};

use crate::{error::CommandResult, services::update, state::AppState};

static INSTALLING: AtomicBool = AtomicBool::new(false);

/// Downloads the latest installer, starts it and closes the app.
/// The installer replaces the app and opens it again.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> CommandResult<()> {
    if !cfg!(target_os = "windows") {
        return Err("Automatic updates are only available on Windows.".to_string());
    }
    if INSTALLING.swap(true, Ordering::SeqCst) {
        return Err("The update is already being installed.".to_string());
    }

    let app_handle = app.clone();
    let result =
        tauri::async_runtime::spawn_blocking(move || download_and_start_installer(&app_handle))
            .await
            .map_err(|e| e.to_string())
            .and_then(|result| result);
    INSTALLING.store(false, Ordering::SeqCst);

    if result.is_ok() {
        app.exit(0);
    }
    result
}

fn ensure_no_export(app: &AppHandle) -> CommandResult<()> {
    let state = app.state::<AppState>();
    let guard = state
        .active_export
        .lock()
        .map_err(|_| "Internal state lock poisoned.".to_string())?;
    if guard.is_some() {
        return Err("Wait for the export to finish before updating.".to_string());
    }
    Ok(())
}

fn download_and_start_installer(app: &AppHandle) -> CommandResult<()> {
    ensure_no_export(app)?;
    let current_version = app.package_info().version.to_string();
    let installer = update::download_latest_installer(&current_version, |percent| {
        let _ = app.emit("update:progress", percent);
    })?;

    // an export may have been started during the download
    ensure_no_export(app)?;
    std::process::Command::new(&installer)
        // progress bar only, update in place, reopen the app
        .args(["/P", "/UPDATE", "/R"])
        .spawn()
        .map_err(|e| format!("Failed to start the installer: {e}"))?;
    Ok(())
}
