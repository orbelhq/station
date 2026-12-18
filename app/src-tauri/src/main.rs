//! The desktop app: a window over `station-core`. It holds no logic of its own beyond turning errors into text.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use std::sync::Mutex;

use station_core::{Home, Runtime, Station};
use tauri::{Manager, RunEvent};

/// What every command can reach: the runtime for slow work, the station behind a lock for quick work.
pub struct App {
    runtime: Runtime,
    station: Mutex<Station>,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Orbel Station could not start: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let home = Home::user().ok_or("the system names no home folder")?;
    let app = App {
        runtime: Runtime::new(home.runtimes()),
        station: Mutex::new(Station::open(&home)?),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(app)
        .invoke_handler(tauri::generate_handler![
            commands::projects,
            commands::add_project,
            commands::create_project,
            commands::remove_project,
            commands::start_project,
            commands::stop_project,
            commands::logs,
        ])
        .build(tauri::generate_context!())?
        .run(|handle, event| {
            if let RunEvent::Exit = event {
                commands::stop_all(&handle.state::<App>());
            }
        });

    Ok(())
}
