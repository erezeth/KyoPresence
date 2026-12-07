#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

slint::include_modules!();
mod single;

use base64::Engine as _;
use kyo_core::app::{AppState, Autostart, Snapshot, StateSink};
use kyo_core::discord::DiscordState;
use kyo_core::media::{self, now_ms, MediaState, Track};
use kyo_core::{config, discord};
use std::cell::RefCell;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

thread_local! {
    static ART_CACHE: RefCell<Option<(String, slint::Image)>> = const { RefCell::new(None) };
}

fn art_image(data_url: &str) -> Option<slint::Image> {
    ART_CACHE.with(|cache| {
        {
            let cache = cache.borrow();
            if let Some((key, image)) = cache.as_ref() {
                if key == data_url {
                    return Some(image.clone());
                }
            }
        }
        let (_, encoded) = data_url.split_once(',')?;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .ok()?;
        let image = slint::Image::load_from_data(&bytes, None).ok()?;
        *cache.borrow_mut() = Some((data_url.to_string(), image.clone()));
        Some(image)
    })
}

fn init_logging() {
    let dir = config::config_dir();
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("kyo-presence.log");
    if std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0) > 1_048_576 {
        let _ = std::fs::rename(&path, dir.join("kyo-presence.log.old"));
    }
    if let Ok(file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = simplelog::WriteLogger::init(
            simplelog::LevelFilter::Info,
            simplelog::Config::default(),
            file,
        );
    }
}

fn version() -> String {
    include_str!("../../package.json")
        .parse::<serde_json::Value>()
        .ok()
        .and_then(|json| json.get("version")?.as_str().map(str::to_owned))
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string())
}

fn format_time(ms: u64) -> String {
    let seconds = ms / 1000;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn elapsed(track: &Track) -> u64 {
    let extra = if track.playing {
        now_ms().saturating_sub(track.position_at)
    } else {
        0
    };
    let value = track.position_ms.saturating_add(extra);
    track
        .duration_ms
        .map_or(value, |duration| value.min(duration))
}

fn media_label(media: MediaState, has_track: bool) -> &'static str {
    match media {
        MediaState::NoAppleMusic => "Not running",
        MediaState::Idle => "Running \u{b7} idle",
        MediaState::Paused => "Paused",
        MediaState::Playing if has_track => "Playing",
        MediaState::Playing => "Running \u{b7} idle",
    }
}

fn media_tone(media: MediaState) -> &'static str {
    match media {
        MediaState::Playing => "ok",
        MediaState::Idle | MediaState::Paused => "warn",
        MediaState::NoAppleMusic => "off",
    }
}

fn discord_tone(state: &DiscordState) -> &'static str {
    match state {
        DiscordState::Connected => "ok",
        DiscordState::Disabled | DiscordState::NotConfigured => "off",
        DiscordState::Connecting | DiscordState::Error(_) => "warn",
    }
}

fn apply_snapshot(ui: &AppWindow, snapshot: &Snapshot) {
    let has_track = snapshot.track.is_some();
    let track = snapshot.track.as_ref();
    let position = track.map(elapsed).unwrap_or(0);
    let duration = track.and_then(|track| track.duration_ms).unwrap_or(0);
    let config = &snapshot.config;
    let progress = if duration > 0 {
        position as f32 / duration as f32
    } else {
        0.0
    };
    let step = if config.show_progress && duration > 0 {
        1000.0 / duration as f32
    } else {
        0.0
    };

    ui.set_has_track(has_track);
    let cover = if config.show_album_art {
        track
            .and_then(|track| track.art.as_deref())
            .and_then(art_image)
    } else {
        None
    };
    match cover {
        Some(image) => {
            ui.set_cover(image);
            ui.set_has_art(true);
        }
        None => ui.set_has_art(false),
    }
    ui.set_playing(track.map(|track| track.playing).unwrap_or(false));
    ui.set_progress(progress);
    ui.set_progress_step(step);
    ui.set_track_title(track.map(|track| track.title.as_str()).unwrap_or("").into());
    ui.set_track_artist(
        track
            .and_then(|track| track.artist.as_deref())
            .unwrap_or("Unknown artist")
            .into(),
    );
    ui.set_track_album(
        track
            .and_then(|track| track.album.as_deref())
            .unwrap_or("")
            .into(),
    );
    ui.set_position_text(format_time(position).into());
    ui.set_duration_text(
        if duration > 0 {
            format_time(duration)
        } else {
            "--:--".to_string()
        }
        .into(),
    );
    ui.set_media_label(media_label(snapshot.media, has_track).into());
    ui.set_media_tone(media_tone(snapshot.media).into());
    ui.set_discord_label(snapshot.discord.label().into());
    ui.set_discord_tone(discord_tone(&snapshot.discord).into());
    ui.set_rich_presence(config.rich_presence_enabled);
    ui.set_version(snapshot.version.as_str().into());
    ui.set_discord_app(
        if matches!(&snapshot.discord, DiscordState::NotConfigured) {
            "ID not set"
        } else {
            "Configured"
        }
        .into(),
    );

    ui.set_cfg_auto_detect(config.auto_detect);
    ui.set_cfg_start_with_windows(config.start_with_windows);
    ui.set_cfg_start_minimized(config.start_minimized);
    ui.set_cfg_minimize_to_tray(config.minimize_to_tray);
    ui.set_cfg_discord_enabled(config.discord_enabled);
    ui.set_cfg_show_artist(config.show_artist);
    ui.set_cfg_show_album(config.show_album);
    ui.set_cfg_show_progress(config.show_progress);
    ui.set_cfg_show_album_art(config.show_album_art);
    ui.set_cfg_auto_reconnect(config.discord_auto_reconnect);
    ui.set_cfg_clear_on_pause(config.clear_on_pause);
    ui.set_cfg_clear_on_stop(config.clear_on_stop);
    ui.set_cfg_clear_delay(config.clear_delay_ms as i32);

    match &snapshot.update {
        Some(update) => {
            ui.set_has_update(true);
            ui.set_latest_version(update.latest_version.as_str().into());
            ui.set_update_url(update.url.as_str().into());
        }
        None => {
            ui.set_has_update(false);
            ui.set_latest_version("".into());
            ui.set_update_url("".into());
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    init_logging();
    let _instance = match single::acquire("KyoPresence") {
        Some(guard) => guard,
        None => {
            single::focus_existing();
            return Ok(());
        }
    };

    let ui = AppWindow::new()?;
    let tray = Tray::new()?;

    let (config, config_warning) = config::Config::load(&config::config_dir());
    let (presence_tx, presence_rx) = tokio::sync::mpsc::unbounded_channel();
    let (status_tx, mut status_rx) = tokio::sync::mpsc::unbounded_channel();
    let retry = Arc::new(AtomicBool::new(config.discord_auto_reconnect));

    let weak = ui.as_weak();
    let tray_weak = tray.as_weak();
    let on_state: StateSink = Arc::new(move |snapshot: Snapshot| {
        let weak = weak.clone();
        let tray_weak = tray_weak.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(ui) = weak.upgrade() {
                apply_snapshot(&ui, &snapshot);
            }
            if let Some(tray) = tray_weak.upgrade() {
                tray.set_rich_presence(snapshot.config.rich_presence_enabled);
            }
        });
    });

    let set_autostart: Autostart = Arc::new(|enabled| {
        let exe = match std::env::current_exe() {
            Ok(exe) => exe.to_string_lossy().into_owned(),
            Err(err) => {
                log::warn!("could not resolve executable for autostart: {err}");
                return;
            }
        };
        let auto = auto_launch::AutoLaunchBuilder::new()
            .set_app_name("Kyo Presence")
            .set_app_path(&exe)
            .set_windows_enable_mode(auto_launch::WindowsEnableMode::CurrentUser)
            .set_args(&["--minimized"])
            .build();
        match auto {
            Ok(auto) => {
                let result = if enabled {
                    auto.enable()
                } else {
                    auto.disable()
                };
                if let Err(err) = result {
                    log::warn!("could not update Windows autostart: {err}");
                }
            }
            Err(err) => log::warn!("could not build autostart entry: {err}"),
        }
    });

    let sync_autostart = set_autostart.clone();
    let state = Arc::new(AppState::new(
        version(),
        config.clone(),
        config_warning,
        presence_tx,
        retry.clone(),
        on_state,
        set_autostart,
    ));
    sync_autostart(config.start_with_windows);

    apply_snapshot(&ui, &state.snapshot());

    ui.on_toggle_rich_presence({
        let state = state.clone();
        move || {
            let mut config = state.snapshot().config;
            config.rich_presence_enabled = !config.rich_presence_enabled;
            if let Err(err) = state.update_config(config) {
                log::warn!("{err}");
            }
        }
    });
    ui.on_minimize_to_tray({
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                let _ = ui.hide();
            }
        }
    });
    ui.on_open_settings(|| {});
    ui.on_set_bool({
        let state = state.clone();
        move |field: slint::SharedString, value: bool| {
            let mut config = state.snapshot().config;
            let target = match field.as_str() {
                "auto_detect" => &mut config.auto_detect,
                "start_with_windows" => &mut config.start_with_windows,
                "start_minimized" => &mut config.start_minimized,
                "minimize_to_tray" => &mut config.minimize_to_tray,
                "discord_enabled" => &mut config.discord_enabled,
                "show_artist" => &mut config.show_artist,
                "show_album" => &mut config.show_album,
                "show_progress" => &mut config.show_progress,
                "show_album_art" => &mut config.show_album_art,
                "discord_auto_reconnect" => &mut config.discord_auto_reconnect,
                "clear_on_pause" => &mut config.clear_on_pause,
                "clear_on_stop" => &mut config.clear_on_stop,
                "rich_presence_enabled" => &mut config.rich_presence_enabled,
                _ => return,
            };
            *target = value;
            if let Err(err) = state.update_config(config) {
                log::warn!("{err}");
            }
        }
    });
    ui.on_set_delay({
        let state = state.clone();
        move |ms: i32| {
            let mut config = state.snapshot().config;
            config.clear_delay_ms = ms.max(0) as u64;
            if let Err(err) = state.update_config(config) {
                log::warn!("{err}");
            }
        }
    });
    ui.on_open_url(|url: slint::SharedString| {
        let url = url.as_str();
        if url.starts_with("https://") {
            let _ = std::process::Command::new("rundll32")
                .args(["url.dll,FileProtocolHandler", url])
                .spawn();
        }
    });

    let weak = ui.as_weak();
    tray.on_show_window({
        let weak = weak.clone();
        move || {
            if let Some(ui) = weak.upgrade() {
                let _ = ui.show();
                ui.window().set_minimized(false);
                ui.set_view(0);
            }
        }
    });
    tray.on_open_settings({
        let weak = weak.clone();
        move || {
            if let Some(ui) = weak.upgrade() {
                let _ = ui.show();
                ui.set_view(1);
            }
        }
    });
    tray.on_toggle_presence({
        let state = state.clone();
        move || state.toggle_presence()
    });
    tray.on_quit(|| {
        let _ = slint::quit_event_loop();
    });

    ui.window().on_close_requested({
        let state = state.clone();
        move || {
            if state.snapshot().config.minimize_to_tray {
                slint::CloseRequestResponse::HideWindow
            } else {
                let _ = slint::quit_event_loop();
                slint::CloseRequestResponse::KeepWindowShown
            }
        }
    });

    discord::ipc::spawn(presence_rx, retry.clone(), status_tx);
    let status_state = state.clone();
    std::thread::Builder::new()
        .name("discord-status".into())
        .spawn(move || {
            while let Some(status) = status_rx.blocking_recv() {
                status_state.set_discord(status);
            }
        })
        .expect("failed to spawn discord-status thread");

    let (media_tx, mut media_rx) = tokio::sync::mpsc::unbounded_channel();
    media::spawn(media_tx);
    let media_state = state.clone();
    std::thread::Builder::new()
        .name("media-events".into())
        .spawn(move || {
            while let Some(event) = media_rx.blocking_recv() {
                media_state.on_media(event);
            }
        })
        .expect("failed to spawn media-events thread");

    let tick_state = state.clone();
    std::thread::Builder::new()
        .name("presence-tick".into())
        .spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(3));
            tick_state.sync_presence();
        })
        .expect("failed to spawn presence-tick thread");

    let update_state = state.clone();
    std::thread::Builder::new()
        .name("update-check".into())
        .spawn(move || loop {
            update_state.check_update();
            std::thread::sleep(std::time::Duration::from_secs(3600));
        })
        .expect("failed to spawn update-check thread");

    if !config.start_minimized {
        ui.show()?;
    }

    state.sync_presence();
    slint::run_event_loop()?;
    drop(tray);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(duration: Option<u64>, playing: bool) -> Track {
        Track {
            id: "id".into(),
            app_id: "AppleInc.AppleMusicWin_test!App".into(),
            title: "Song".into(),
            artist: None,
            album: None,
            art: None,
            duration_ms: duration,
            position_ms: 1_000,
            playing,
            position_at: now_ms(),
        }
    }

    #[test]
    fn formats_time_as_minutes_and_seconds() {
        assert_eq!(format_time(0), "0:00");
        assert_eq!(format_time(65_000), "1:05");
        assert_eq!(format_time(3_600_000), "60:00");
    }

    #[test]
    fn elapsed_clamps_a_playing_track_to_its_duration() {
        assert_eq!(elapsed(&track(Some(500), true)), 500);
        assert_eq!(elapsed(&track(None, false)), 1_000);
    }
}
