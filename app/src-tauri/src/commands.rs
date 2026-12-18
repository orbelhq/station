// Tauri hands every command its arguments by value, used or not.
#![allow(clippy::needless_pass_by_value)]

use std::path::{Path, PathBuf};
use std::sync::{MutexGuard, PoisonError};

use station_core::{Project, ProjectState, Station};
use tauri::State;

use crate::App;

/// Errors reach the interface as text, ready to show.
type Answer<T> = Result<T, String>;

fn station(app: &App) -> MutexGuard<'_, Station> {
    app.station.lock().unwrap_or_else(PoisonError::into_inner)
}

#[tauri::command]
pub fn projects(app: State<'_, App>) -> Vec<ProjectState> {
    station(&app).projects()
}

#[tauri::command]
pub fn add_project(app: State<'_, App>, path: PathBuf) -> Answer<Project> {
    station(&app).add(&path).map_err(|error| error.to_string())
}

/// Downloads the runtime if needed, creates the project from `orbel/php`, then adds it.
#[tauri::command(async)]
pub fn create_project(app: State<'_, App>, folder: PathBuf, name: String) -> Answer<Project> {
    let create = || {
        app.runtime.install()?;
        app.runtime
            .composer_run(&folder, &["create-project", "orbel/php", &name])?;

        station(&app).add(&folder.join(&name))
    };

    create().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn remove_project(app: State<'_, App>, name: &str) -> Answer<()> {
    station(&app).remove(name).map_err(|error| error.to_string())
}

/// Downloads the runtime and installs the dependencies if needed, then starts the server.
#[tauri::command(async)]
pub fn start_project(app: State<'_, App>, name: String) -> Answer<()> {
    let start = || {
        let project = station(&app).project(&name)?;
        app.runtime.install()?;

        if !project.has_dependencies() {
            app.runtime.composer_run(Path::new(&project.path), &["install"])?;
        }

        station(&app).start(&name)
    };

    start().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn stop_project(app: State<'_, App>, name: &str) {
    station(&app).stop(name);
}

#[tauri::command]
pub fn logs(app: State<'_, App>, name: &str) -> Vec<String> {
    station(&app).logs(name)
}

pub fn stop_all(app: &App) {
    station(app).stop_all();
}
