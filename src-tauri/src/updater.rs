#[cfg(not(target_os = "linux"))]
use serde_json::json;
#[cfg(not(target_os = "linux"))]
use std::time::Duration;
use tauri::AppHandle;
#[cfg(not(target_os = "linux"))]
use tauri::Emitter;
#[cfg(not(target_os = "linux"))]
use tauri_plugin_updater::{Update, UpdaterExt};

#[cfg(not(target_os = "linux"))]
async fn available(app: &AppHandle) -> Result<Option<Update>, String> {
    app.updater()
        .map_err(|error| error.to_string())?
        .check()
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<Option<String>, String> {
    #[cfg(target_os = "linux")]
    {
        let _ = app;
        return Ok(None);
    }
    #[cfg(not(target_os = "linux"))]
    Ok(available(&app).await?.map(|update| update.version))
}

#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        let _ = app;
        return Ok(());
    }
    #[cfg(not(target_os = "linux"))]
    {
    let Some(update) = available(&app).await? else {
        return Ok(());
    };
    let mut downloaded = 0;
    let bytes = update
        .download(
            |chunk, total| {
                downloaded += chunk;
                app.emit(
                    "update://progress",
                    json!({ "downloaded": downloaded, "total": total }),
                )
                .ok();
            },
            || {},
        )
        .await
        .map_err(|error| error.to_string())?;
    tokio::time::timeout(
        Duration::from_secs(10),
        crate::sync::gdrive::manager::pause(),
    )
    .await
    .ok();
    crate::sync::storage::wait_for_writes();
    update.install(bytes).map_err(|error| error.to_string())?;
    #[cfg(target_os = "macos")]
    if let Some(bundle) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.ancestors().nth(3).map(|path| path.to_path_buf()))
    {
        std::process::Command::new("open")
            .arg("-n")
            .arg(bundle)
            .spawn()
            .map_err(|error| error.to_string())?;
        app.exit(0);
        return Ok(());
    }
    app.request_restart();
    Ok(())
    }
}
