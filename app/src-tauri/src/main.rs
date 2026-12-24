//! The desktop app: a window and a tray icon over `station-core`. It holds no logic of its own beyond
//! turning errors into text.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod menu;
mod runtimes;
mod settings;
mod tray;
mod updates;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use station_core::{Home, Station};
use tauri::{Manager, RunEvent, WindowEvent};

/// What every command can reach: the runtimes folder for slow work, the station behind a lock for quick work,
/// and, by PHP version, the cancel flag of each download in progress and the lock that one install holds.
pub struct App {
    runtimes: PathBuf,
    station: Mutex<Station>,
    downloads: Mutex<HashMap<String, Arc<AtomicBool>>>,
    installs: Mutex<HashMap<String, Arc<Mutex<()>>>>,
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
        runtimes: home.runtimes(),
        station: Mutex::new(Station::open(&home)?),
        downloads: Mutex::default(),
        installs: Mutex::default(),
    };

    tauri::Builder::default()
        // First, as the plugin asks: a second launch ends here, and brings back the window of the first one.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| tray::show(app)))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .manage(app)
        .manage(updates::Updates::default())
        .setup(|app| {
            menu::build(app.handle())?;
            tray::build(app.handle())?;
            updates::watch(app.handle().clone());

            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the main window keeps the servers running: the tray icon brings it back or quits.
            if let (WindowEvent::CloseRequested { api, .. }, "main") = (event, window.label()) {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::languages,
            commands::projects,
            commands::add_project,
            commands::create_project,
            commands::remove_project,
            commands::set_version,
            commands::set_engine,
            commands::start_project,
            commands::stop_project,
            commands::logs,
            commands::save_logs,
            commands::open_in_editor,
            commands::open_terminal,
            commands::domains_enabled,
            commands::enable_domains,
            commands::settings,
            commands::set_settings,
            commands::update,
            commands::check_updates,
            commands::restart,
            runtimes::runtimes,
            runtimes::tools,
            runtimes::install_runtime,
            runtimes::cancel_install,
            runtimes::remove_runtime,
            settings::open_settings,
        ])
        .build(tauri::generate_context!())?
        .run(|handle, event| match event {
            RunEvent::Exit => commands::stop_all(&handle.state::<App>()),
            // A click on the Dock icon, or a second launch.
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => tray::reopen(handle),
            _ => {}
        });

    Ok(())
}
