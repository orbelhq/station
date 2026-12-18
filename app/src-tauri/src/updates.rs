use tauri::{AppHandle, Emitter};
use tauri_plugin_updater::UpdaterExt;

/// Looks for a newer version once at startup, installs it in the background, then tells the window
/// with an `update-ready` event carrying the new version. It takes effect at the next start.
pub fn check(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        if let Err(error) = install(&app).await {
            eprintln!("Update check failed: {error}");
        }
    });
}

async fn install(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let Some(update) = app.updater()?.check().await? else {
        return Ok(());
    };

    update.download_and_install(|_, _| {}, || {}).await?;
    app.emit("update-ready", &update.version)?;

    Ok(())
}
