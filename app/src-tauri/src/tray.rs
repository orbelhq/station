use tauri::image::Image;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager};

use crate::{commands, settings, App};

/// A monochrome mark: macOS tints it to match the menu bar.
const ICON: &[u8] = include_bytes!("../icons/tray.png");

/// The menu bar icon: show the window or the settings, stop every project, or quit.
pub fn build(app: &AppHandle) -> tauri::Result<()> {
    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "show", "Open Orbel Station", true, None::<&str>)?,
            &MenuItem::with_id(app, "settings", "Settings…", true, None::<&str>)?,
            &MenuItem::with_id(app, "stop-all", "Stop all projects", true, None::<&str>)?,
            &MenuItem::with_id(app, "quit", "Quit Orbel Station", true, None::<&str>)?,
        ],
    )?;

    let tray = TrayIconBuilder::with_id("main")
        .icon_templated(Image::from_bytes(ICON)?)
        .tooltip("Orbel Station")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => show(app),
            "settings" => open_settings(app.clone()),
            "stop-all" => stop_all(app.clone()),
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;

    tray.set_visible(commands::station(&app.state::<App>()).settings().menu_bar)
}

/// Stops the projects on another thread: a server takes a moment to stop, and the menu runs on the one of the window.
fn stop_all(app: AppHandle) {
    std::thread::spawn(move || commands::stop_all(&app.state::<App>()));
}

/// Opens the settings from another thread: on Windows, a window created on the one of the menu blocks the app.
fn open_settings(app: AppHandle) {
    std::thread::spawn(move || settings::open_settings(app));
}

/// Brings the main window forward, wherever it was.
pub fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Brings the main window back once it was closed; one that shows stays where it is, behind the settings or not.
#[cfg(target_os = "macos")]
pub fn reopen(app: &AppHandle) {
    let hidden = |window: tauri::WebviewWindow| !window.is_visible().unwrap_or(false);

    if app.get_webview_window("main").is_some_and(hidden) {
        show(app);
    }
}
