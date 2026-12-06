use kyo_core::app::{AppState, Snapshot};
use std::sync::{Arc, Mutex};
use tauri::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, MenuItemKind, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager};

pub const TRAY_ID: &str = "main";

pub fn init(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let show = MenuItem::with_id(app, "show", "Show Dashboard", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let status = MenuItem::with_id(app, "tray_status", "Discord: …", false, None::<&str>)?;
    let toggle = CheckMenuItem::with_id(
        app,
        "tray_toggle",
        "Rich Presence",
        true,
        true,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(app, "quit", "Exit", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(
        app,
        &[&show, &status, &toggle, &separator, &settings, &quit],
    )?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .tooltip("Kyo Presence");
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.on_menu_event(on_menu).build(app)?;

    Ok(menu)
}

fn on_menu(app: &AppHandle, event: MenuEvent) {
    match event.id().as_ref() {
        "show" => show_dashboard(app),
        "settings" => {
            show_dashboard(app);
            let _ = app.emit("navigate", "settings");
        }
        "tray_toggle" => {
            if let Some(state) = app.try_state::<Arc<AppState>>() {
                state.toggle_presence();
            }
        }
        "quit" => app.exit(0),
        _ => {}
    }
}

pub fn show_dashboard(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

pub fn sync(menu: &Mutex<Option<Menu<tauri::Wry>>>, snapshot: &Snapshot) {
    // Do not hold the menu lock while calling menu methods: those block
    // until the main thread runs them, which can deadlock a tray click.
    let (status, toggle) = {
        let menu_lock = menu.lock().unwrap();
        let Some(menu) = menu_lock.as_ref() else {
            return;
        };
        (menu.get("tray_status"), menu.get("tray_toggle"))
    };

    if let Some(MenuItemKind::MenuItem(item)) = status {
        let _ = item.set_text(format!("Discord: {}", snapshot.discord.label()));
    }
    if let Some(MenuItemKind::Check(item)) = toggle {
        let _ = item.set_checked(snapshot.config.rich_presence_enabled);
    }
}
