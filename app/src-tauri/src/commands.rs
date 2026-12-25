// Tauri hands every command its arguments by value, used or not.
#![allow(clippy::needless_pass_by_value)]

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use station_core::{
    Engine, Error, Language, LogLine, Project, ProjectState, Runtime, Settings, Station, LANGUAGES, PHP,
};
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

/// What the New project sheet asks for; `version` is one of the app, for a language that it installs.
#[derive(Deserialize)]
pub struct NewProject {
    folder: PathBuf,
    name: String,
    language: String,
    version: String,
}

/// Prepares what the language needs, creates the project from its skeleton, then adds it, starts it and waits until it
/// answers or stops. A `create-progress` event names each step as it begins.
#[tauri::command(async)]
pub fn create_project(handle: AppHandle, project: NewProject) -> Answer<()> {
    create(&handle, &project).map_err(text)
}

fn create(handle: &AppHandle, new: &NewProject) -> station_core::Result<()> {
    let app = handle.state::<App>();
    let step = |step| {
        let _ = handle.emit("create-progress", Step { name: &new.name, step });
    };
    let language = Language::named(&new.language).ok_or_else(|| Error::UnknownLanguage(new.language.clone()))?;

    step("runtime");
    runtimes::install(handle, language, &new.version)?;
    step("files");
    station_core::create_project(&app.runtimes, language, &new.version, &new.folder, &new.name)?;
    step("start");

    let project = station(&app).add(&new.folder.join(&new.name))?;

    if language.has_runtime() {
        station(&app).set_version(&project.name, &new.version)?;
    }

    station(&app).start(&project.name)?;

    // The first start builds the project in some languages. The lock is free between two looks.
    while station(&app).is_starting(&project.name)? {
        std::thread::sleep(Duration::from_millis(200));
    }

    Ok(())
}

#[tauri::command(async)]
pub fn remove_project(app: State<'_, App>, name: &str) -> Answer<()> {
    station(&app).remove(name).map_err(text)
}

/// Prepares what the language needs and installs the dependencies if they are missing, then starts the server.
#[tauri::command(async)]
pub fn start_project(handle: AppHandle, name: String) -> Answer<()> {
    let app = handle.state::<App>();
    let start = || {
        let project = station(&app).project(&name)?;
        let lacks_dependencies = project.lacks_dependencies();

        if project.engine == Engine::Native || lacks_dependencies {
            runtimes::install(&handle, project.language(), &project.version)?;
        }

        if lacks_dependencies {
            station_core::install_dependencies(&app.runtimes, &project)?;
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
        runtimes::install(&handle, &PHP, PHP.default_version)?;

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
