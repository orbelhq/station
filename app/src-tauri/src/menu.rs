use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::AppHandle;

/// Adds Settings… to the menu of the app, where macOS puts it. The other systems have no menu: the sidebar and the tray
/// icon open the settings there. The handler of the tray icon runs the item, since it gets the events of every menu.
pub fn build(app: &AppHandle) -> tauri::Result<()> {
    if !cfg!(target_os = "macos") {
        return Ok(());
    }

    let menu = Menu::default(app)?;
    let settings = MenuItem::with_id(app, "settings", "Settings…", true, Some("Cmd+,"))?;

    if let Some(app_menu) = menu.items()?.first().and_then(|item| item.as_submenu()) {
        // After "About Orbel Station" and its separator.
        app_menu.insert_items(&[&settings, &PredefinedMenuItem::separator(app)?], 2)?;
    }

    app.set_menu(menu).map(drop)
}
