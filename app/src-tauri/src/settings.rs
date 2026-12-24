// Tauri hands every command its arguments by value, used or not.
#![allow(clippy::needless_pass_by_value)]

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

/// Opens the Settings window, or brings it forward when it is open already. On Windows, a window created on the main
/// thread blocks the app, so the command runs on another one (`async`).
#[tauri::command(async)]
pub fn open_settings(handle: AppHandle) -> Result<(), String> {
    if let Some(window) = handle.get_webview_window("settings") {
        return window.set_focus().map_err(|error| error.to_string());
    }

    let builder = WebviewWindowBuilder::new(&handle, "settings", WebviewUrl::App("index.html#settings".into()))
        .title("Settings")
        .inner_size(640.0, 380.0)
        .resizable(false)
        .minimizable(false)
        .maximizable(false);

    #[cfg(target_os = "macos")]
    let builder = builder
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true)
        .traffic_light_position(tauri::LogicalPosition::new(20.0, 24.0));

    builder.build().map(drop).map_err(|error| error.to_string())
}
