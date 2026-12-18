// Tauri hands every command its arguments by value, used or not.
#![allow(clippy::needless_pass_by_value)]

use std::path::{Path, PathBuf};
use std::sync::{MutexGuard, PoisonError};

use station_core::{Engine, Project, ProjectState, Runtime, Station, DEFAULT_PHP, PHP_VERSIONS};
use tauri::{AppHandle, State};

use crate::App;

/// Errors reach the interface as text, ready to show.
type Answer<T> = Result<T, String>;

fn station(app: &App) -> MutexGuard<'_, Station> {
    app.station.lock().unwrap_or_else(PoisonError::into_inner)
}

#[tauri::command]
pub fn php_versions() -> Vec<&'static str> {
    PHP_VERSIONS.to_vec()
}

#[tauri::command]
pub fn projects(app: State<'_, App>) -> Vec<ProjectState> {
    station(&app).projects()
}

#[tauri::command]
pub fn add_project(app: State<'_, App>, path: PathBuf) -> Answer<Project> {
    station(&app).add(&path).map_err(|error| error.to_string())
}

/// Downloads the runtime if needed, creates the project from `orbel/php` with that PHP version, then adds it.
#[tauri::command(async)]
pub fn create_project(app: State<'_, App>, folder: PathBuf, name: String, php: String) -> Answer<Project> {
    let create = || {
        let runtime = Runtime::new(&app.runtimes, &php);
        runtime.install()?;
        runtime.composer_run(&folder, &["create-project", "orbel/php", &name])?;

        let mut station = station(&app);
        let project = station.add(&folder.join(&name))?;
        station.set_php(&project.name, &php)?;

        station.project(&project.name)
    };

    create().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn remove_project(app: State<'_, App>, name: &str) -> Answer<()> {
    station(&app).remove(name).map_err(|error| error.to_string())
}

/// Downloads the runtime and installs the dependencies if needed, then starts the server.
/// Capsule needs the dependencies too: its Dockerfile lives in `vendor/orbel/capsule`.
#[tauri::command(async)]
pub fn start_project(app: State<'_, App>, name: String) -> Answer<()> {
    let start = || {
        let project = station(&app).project(&name)?;
        let runtime = Runtime::new(&app.runtimes, &project.php);

        if project.engine == Engine::Native || !project.has_dependencies() {
            runtime.install()?;
        }

        if !project.has_dependencies() {
            runtime.composer_run(Path::new(&project.path), &["install"])?;
        }

        station(&app).start(&name)
    };

    start().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn set_php(app: State<'_, App>, name: &str, php: &str) -> Answer<()> {
    station(&app).set_php(name, php).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn set_engine(app: State<'_, App>, name: &str, engine: Engine) -> Answer<()> {
    station(&app)
        .set_engine(name, engine)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn stop_project(app: State<'_, App>, name: &str) {
    station(&app).stop(name);
}

#[tauri::command]
pub fn logs(app: State<'_, App>, name: &str) -> Vec<String> {
    station(&app).logs(name)
}

#[tauri::command]
pub fn domains_enabled(app: State<'_, App>) -> bool {
    station(&app).domains_enabled()
}

/// Turns on the `.test` domains: the system asks once for the administrator password.
#[tauri::command(async)]
pub fn enable_domains(app: State<'_, App>) -> Answer<()> {
    let enable = || {
        let runtime = Runtime::new(&app.runtimes, DEFAULT_PHP);
        runtime.install()?;

        station(&app).enable_domains(&runtime.frankenphp())
    };

    enable().map_err(|error| error.to_string())
}

/// Restarts the app on the version the updater installed; the exit stops every server first.
#[tauri::command]
pub fn restart(handle: AppHandle) {
    handle.restart();
}

pub fn stop_all(app: &App) {
    station(app).stop_all();
}
