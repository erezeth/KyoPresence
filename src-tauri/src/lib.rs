mod commands;
mod tray;

use kyo_core::app::{AppState, Autostart, Snapshot, StateSink};
use kyo_core::{config, discord, media};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_dashboard(app);
        }))
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::set_config,
            commands::hide_to_tray,
            commands::quit
        ])
        .setup(|app| {
            set_up(app.handle())?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let state = window.app_handle().state::<Arc<AppState>>();
                if state.minimize_to_tray() {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running Kyo Presence");
}

fn set_up(handle: &tauri::AppHandle) -> tauri::Result<()> {
    let (config, config_warning) = config::Config::load(&config::config_dir());

    let (presence_tx, presence_rx) = tokio::sync::mpsc::unbounded_channel();
    let (status_tx, mut status_rx) = tokio::sync::mpsc::unbounded_channel();
    let retry = Arc::new(AtomicBool::new(config.discord_auto_reconnect));

    let tray_menu = Arc::new(Mutex::new(Some(tray::init(handle)?)));

    let sink_handle = handle.clone();
    let sink_menu = tray_menu.clone();
    let on_state: StateSink = Arc::new(move |snapshot: Snapshot| {
        if let Err(err) = sink_handle.emit("state", &snapshot) {
            log::warn!("could not emit state: {err}");
        }
        tray::sync(&sink_menu, &snapshot);
    });

    let autostart_handle = handle.clone();
    let set_autostart: Autostart = Arc::new(move |enabled| {
        use tauri_plugin_autostart::ManagerExt;
        let manager = autostart_handle.autolaunch();
        let result = if enabled {
            manager.enable()
        } else {
            manager.disable()
        };
        if let Err(err) = result {
            log::warn!("could not update Windows autostart: {err}");
        }
    });

    let state = Arc::new(AppState::new(
        handle.package_info().version.to_string(),
        config.clone(),
        config_warning,
        presence_tx,
        retry.clone(),
        on_state,
        set_autostart,
    ));
    handle.manage(state.clone());

    // Update check on its own thread: the GitHub request blocks, so it must
    // stay off the async runtime. One check at startup, then hourly.
    let update_state = state.clone();
    let _ = std::thread::Builder::new()
        .name("update-check".into())
        .spawn(move || loop {
            update_state.check_update();
            std::thread::sleep(std::time::Duration::from_secs(3600));
        });

    discord::ipc::spawn(presence_rx, retry, status_tx);
    let status_state = state.clone();
    tauri::async_runtime::spawn(async move {
        while let Some(status) = status_rx.recv().await {
            status_state.set_discord(status);
        }
    });

    let (media_tx, mut media_rx) = tokio::sync::mpsc::unbounded_channel();
    media::spawn(media_tx);
    let media_state = state.clone();
    tauri::async_runtime::spawn(async move {
        while let Some(event) = media_rx.recv().await {
            media_state.on_media(event);
        }
    });

    // Fixed 3s presence tick: rapid skips collapse into one update, and Discord
    // never sees more than one SET_ACTIVITY every 3 seconds.
    let tick_state = state.clone();
    tauri::async_runtime::spawn(async move {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(3));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tick.tick().await;
            tick_state.sync_presence();
        }
    });

    if config.start_minimized {
        if let Some(window) = handle.get_webview_window("main") {
            let _ = window.hide();
        }
    }

    // No emit here: during setup the event loop is not running yet, and an
    // emit blocks until it does. The webview calls get_state on mount; the
    // ticker sends the first presence. Emitting now would freeze startup.
    state.sync_presence();
    Ok(())
}
