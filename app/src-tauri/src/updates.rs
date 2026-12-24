use std::time::Duration;

use serde::Serialize;
use tauri::async_runtime::{block_on, Mutex};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

/// The time between two looks for a newer version.
const PERIOD: Duration = Duration::from_secs(4 * 60 * 60);

/// A newer version that a restart applies, with what changed in it, in Markdown.
#[derive(Clone, Serialize)]
pub struct Ready {
    version: String,
    notes: String,
}

struct Pending {
    ready: Ready,
    /// On Windows, the installer closes the app as soon as it runs, so it waits for the person to restart.
    installer: Option<(Update, Vec<u8>)>,
}

/// The newer version found, if any. Its lock is held during a look, so two of them never download at once.
#[derive(Default)]
pub struct Updates(Mutex<Option<Pending>>);

/// Looks for a newer version at startup, then every four hours.
pub fn watch(app: AppHandle) {
    std::thread::spawn(move || loop {
        if let Err(error) = block_on(look(&app)) {
            eprintln!("Update check failed: {error}");
        }

        std::thread::sleep(PERIOD);
    });
}

/// Downloads a newer version and, outside Windows, installs it: it takes effect at the next start. Every window
/// learns about it with an `update-ready` event.
pub async fn look(app: &AppHandle) -> Result<Option<Ready>, Error> {
    let updates = app.state::<Updates>();
    let mut pending = updates.0.lock().await;
    let known = pending.as_ref().map(|found| found.ready.clone());

    let Some(update) = app.updater()?.check().await? else {
        return Ok(known);
    };

    if known.as_ref().is_some_and(|ready| ready.version == update.version) {
        return Ok(known);
    }

    let bytes = update.download(|_, _| {}, || {}).await?;
    let ready = Ready {
        version: update.version.clone(),
        notes: update.body.clone().unwrap_or_default(),
    };
    let installer = if cfg!(windows) {
        Some((update, bytes))
    } else {
        update.install(bytes)?;
        None
    };

    *pending = Some(Pending {
        ready: ready.clone(),
        installer,
    });
    let _ = app.emit("update-ready", &ready);

    Ok(Some(ready))
}

/// The version that a restart applies; none while a look is in progress, which ends with its own event.
pub fn ready(app: &AppHandle) -> Option<Ready> {
    let updates = app.state::<Updates>();
    let pending = updates.0.try_lock().ok()?;

    pending.as_ref().map(|found| found.ready.clone())
}

/// Runs the installer that waits, on Windows: it closes the app and opens the new version.
pub async fn install(app: &AppHandle) -> Result<(), Error> {
    let updates = app.state::<Updates>();
    let pending = updates.0.lock().await;

    match pending.as_ref().and_then(|found| found.installer.as_ref()) {
        Some((update, bytes)) => update.install(bytes),
        None => Ok(()),
    }
}
