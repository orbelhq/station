// Tauri hands every command its arguments by value, used or not.
#![allow(clippy::needless_pass_by_value)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, PoisonError};

use serde::Serialize;
use station_core::{Progress, Runtime, RuntimeState, ToolState};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::commands::{station, text, Answer};
use crate::App;

/// How far the download of a PHP version is, sent as a `runtime-progress` event.
#[derive(Clone, Serialize)]
struct Download<'a> {
    version: &'a str,
    received: u64,
    total: Option<u64>,
}

#[tauri::command]
pub fn runtimes(app: State<'_, App>) -> Vec<RuntimeState> {
    station(&app).runtimes()
}

#[tauri::command]
pub fn tools() -> Vec<ToolState> {
    station_core::tools()
}

#[tauri::command(async)]
pub fn install_runtime(handle: AppHandle, version: String) -> Answer<()> {
    let runtime = Runtime::new(&handle.state::<App>().runtimes, &version);

    install(&handle, &runtime, &version).map_err(text)
}

/// Stops the download of a PHP version; the install then fails as cancelled.
#[tauri::command]
pub fn cancel_install(app: State<'_, App>, version: &str) {
    if let Some(cancel) = app
        .downloads
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(version)
    {
        cancel.store(true, Ordering::Relaxed);
    }
}

#[tauri::command]
pub fn remove_runtime(app: State<'_, App>, version: &str) -> Answer<()> {
    station(&app).remove_runtime(version).map_err(text)
}

/// Installs a runtime, reporting its download as `runtime-progress` events and letting `cancel_install` stop it.
pub fn install(handle: &AppHandle, runtime: &Runtime, version: &str) -> station_core::Result<()> {
    let app = handle.state::<App>();
    let cancel = Arc::new(AtomicBool::new(false));
    let downloads = || app.downloads.lock().unwrap_or_else(PoisonError::into_inner);
    downloads().insert(version.to_owned(), Arc::clone(&cancel));
    let on_bytes = |received, total| {
        let _ = handle.emit(
            "runtime-progress",
            Download {
                version,
                received,
                total,
            },
        );
    };

    let installed = runtime.install_with(&Progress {
        on_bytes: &on_bytes,
        cancel: &cancel,
    });
    downloads().remove(version);

    installed
}
