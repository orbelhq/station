// Tauri hands every command its arguments by value, used or not.
#![allow(clippy::needless_pass_by_value)]

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::Serialize;
use station_core::{Engine, Language, LogLine, Project, ProjectState, Runtime, Settings, Station, LANGUAGES, PHP};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::updates::{self, Ready};
use crate::{runtimes, App};

/// Errors reach the interface as text, ready to show.
pub type Answer<T> = Result<T, String>;

/// Where the creation of a project is, for the steps of the New project sheet.
#[derive(Clone, Serialize)]
struct Step<'a> {
    name: &'a str,
    step: &'a str,
}

/// The commands that call this run on another thread (`async`): the lock waits for the administrator password when a
/// domain changes, and the window must stay alive meanwhile.
pub fn station(app: &App) -> MutexGuard<'_, Station> {
    lock(&app.station)
}

/// The value of a lock, even once a command that held it panicked.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn text(error: station_core::Error) -> String {
    error.to_string()
}

#[tauri::command]
pub fn languages() -> &'static [Language] {
    LANGUAGES
}

#[tauri::command(async)]
pub fn projects(app: State<'_, App>) -> Vec<ProjectState> {
    station(&app).projects()
}

#[tauri::command(async)]
pub fn add_project(app: State<'_, App>, path: PathBuf) -> Answer<Project> {
    station(&app).add(&path).map_err(text)
}

/// Downloads the runtime if needed, creates a PHP project from `orbel/php` with that version, installs its
/// dependencies, then adds and starts it. A `create-progress` event names each step as it begins.
/// Other languages create their projects here once their skeleton is published.
#[tauri::command(async)]
pub fn create_project(handle: AppHandle, folder: PathBuf, name: String, version: String) -> Answer<Project> {
    let app = handle.state::<App>();
    let step = |step| {
        let _ = handle.emit("create-progress", Step { name: &name, step });
    };
    let create = || {
        let runtime = Runtime::new(&app.runtimes, &version);
        step("runtime");
        runtimes::install(&handle, &runtime, &version)?;
        step("files");
        runtime.create_project(&folder, &name)?;
        step("start");

        let mut station = station(&app);
        let project = station.add(&folder.join(&name))?;
        station.set_version(&project.name, &version)?;
        station.start(&project.name)?;

        station.project(&project.name)
    };

    create().map_err(text)
}

#[tauri::command(async)]
pub fn remove_project(app: State<'_, App>, name: &str) -> Answer<()> {
    station(&app).remove(name).map_err(text)
}

/// Downloads the runtime and installs the dependencies if needed, then starts the server.
/// Capsule needs the dependencies too: its Dockerfile lives in `vendor/orbel/capsule`.
#[tauri::command(async)]
pub fn start_project(handle: AppHandle, name: String) -> Answer<()> {
    let app = handle.state::<App>();
    let start = || {
        let project = station(&app).project(&name)?;
        let runtime = Runtime::new(&app.runtimes, &project.version);

        if project.engine == Engine::Native || !project.has_dependencies() {
            runtimes::install(&handle, &runtime, &project.version)?;
        }

        if !project.has_dependencies() {
            runtime.composer_run(&project.path, &["install"])?;
        }

        station(&app).start(&name)
    };

    start().map_err(text)
}

#[tauri::command(async)]
pub fn set_version(app: State<'_, App>, name: &str, version: &str) -> Answer<()> {
    station(&app).set_version(name, version).map_err(text)
}

#[tauri::command(async)]
pub fn set_engine(app: State<'_, App>, name: &str, engine: Engine) -> Answer<()> {
    station(&app).set_engine(name, engine).map_err(text)
}

#[tauri::command(async)]
pub fn stop_project(app: State<'_, App>, name: &str) {
    station(&app).stop(name);
}

#[tauri::command(async)]
pub fn logs(app: State<'_, App>, name: &str) -> Vec<LogLine> {
    station(&app).logs(name)
}

/// Writes the logs, as the window formats them, to the file the person chose.
#[tauri::command(async)]
pub fn save_logs(path: PathBuf, text: &str) -> Answer<()> {
    std::fs::write(path, text).map_err(|error| error.to_string())
}

#[tauri::command(async)]
pub fn open_in_editor(app: State<'_, App>, name: &str) -> Answer<()> {
    let project = station(&app).project(name).map_err(text)?;

    station_core::open_in_editor(&project.path).map_err(text)
}

#[tauri::command(async)]
pub fn open_terminal(app: State<'_, App>, name: &str) -> Answer<()> {
    let project = station(&app).project(name).map_err(text)?;

    station_core::open_terminal(&project.path).map_err(text)
}

#[tauri::command(async)]
pub fn domains_enabled(app: State<'_, App>) -> bool {
    station(&app).domains_enabled()
}

/// Turns on the `.test` domains: the system asks once for the administrator password.
#[tauri::command(async)]
pub fn enable_domains(handle: AppHandle) -> Answer<()> {
    let app = handle.state::<App>();
    let enable = || {
        let runtime = Runtime::new(&app.runtimes, PHP.default_version);
        runtimes::install(&handle, &runtime, PHP.default_version)?;

        station(&app).enable_domains(&runtime.frankenphp())
    };

    enable().map_err(text)
}

#[tauri::command(async)]
pub fn settings(app: State<'_, App>) -> Settings {
    station(&app).settings().clone()
}

/// Saves the settings, shows or hides the menu bar icon to match, and tells every window with a `settings-changed`
/// event.
#[tauri::command(async)]
pub fn set_settings(handle: AppHandle, settings: Settings) -> Answer<()> {
    station(&handle.state::<App>())
        .set_settings(settings.clone())
        .map_err(text)?;

    if let Some(tray) = handle.tray_by_id("main") {
        let _ = tray.set_visible(settings.menu_bar);
    }

    let _ = handle.emit("settings-changed", settings);

    Ok(())
}

/// The newer version that a restart applies, for a window that opens after its `update-ready` event.
#[tauri::command(async)]
pub fn update(handle: AppHandle) -> Option<Ready> {
    updates::ready(&handle)
}

/// Looks for a newer version now, and downloads it.
#[tauri::command]
pub async fn check_updates(handle: AppHandle) -> Answer<Option<Ready>> {
    updates::look(&handle).await.map_err(|error| error.to_string())
}

/// Stops every server, then restarts the app on the newer version.
#[tauri::command]
pub async fn restart(handle: AppHandle) -> Answer<()> {
    stop_all(&handle.state::<App>());
    updates::install(&handle).await.map_err(|error| error.to_string())?;
    handle.request_restart();

    Ok(())
}

pub fn stop_all(app: &App) {
    station(app).stop_all();
}
