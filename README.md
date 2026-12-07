<div align="center">
  <img src="app/ui/icon.png" width="180" height="180" alt="Kyo Presence icon" />

  <h1>Kyo Presence</h1>

  <p>Apple Music playback as Discord Rich Presence for Windows. Tray app, no polling, synced progress bar, artwork from the public iTunes catalog. Rust + Slint.</p>

  <p>
    <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?logo=windows&logoColor=white" alt="Windows 10 and 11" />
    <img src="https://img.shields.io/badge/Slint-1.19-2379F4" alt="Slint 1.19" />
    <img src="https://img.shields.io/badge/Rust-2021-000000?logo=rust&logoColor=white" alt="Rust 2021" />
    <img src="https://img.shields.io/badge/status-beta-orange" alt="Beta" />
    <img src="https://github.com/erezeth/KyoPresence/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI" />
  </p>

  <p>
    <strong>Status:</strong> beta. Windows installers are published in
    <a href="https://github.com/erezeth/KyoPresence/releases">Releases</a>.
  </p>
</div>

## What it does

Kyo Presence reads the current Apple Music track from the Windows media session and shows it on Discord. It runs in the tray, starts with Windows if you want, and keeps listening history off disk. The only network call is the optional iTunes artwork lookup.

- Lightweight native Slint UI, no embedded browser. Memory stays around 20 MB at idle; cached album art adds a little while music plays.
- Event-driven Windows SMTC detection. No polling.
- Discord IPC with automatic reconnect and backoff.
- Album artwork on the dashboard and in Discord when the iTunes catalog has a match. Only the public artwork URL is sent to Discord.
- Progress bar driven by start/end timestamps, not per-second IPC. The dashboard follows seeks and loop resets, and keeps the last total duration when Apple Music drops the timeline at the end of a track.
- The Discord body shows the track title, artist, then album. The large album image links to the [project site](https://erezeth.github.io/KyoPresence/); its text line carries the album.
- Safe config writes with corrupt-file quarantine.
- Single instance: launching the app again focuses the existing window.
- Checks GitHub Releases on startup and hourly; Settings → About shows a link when a newer version ships.

## Requirements

- Windows 10 1809+ or Windows 11
- Apple Music from the Microsoft Store. iTunes classic is not supported because it does not publish SMTC.
- Discord desktop app running on the same machine.
- Internet access for album artwork lookup. Without it, the app still works with the static Discord icon.
- To build: Rust 2021 with the MSVC toolchain. Node 20+ is only needed for the promotional site.

## Setup

1. **Discord application is already configured.** `DISCORD_CLIENT_ID` in `core/src/discord/mod.rs` uses the app ID from `docs/todo/application-id.txt`. To use your own app, create one at https://discord.com/developers/applications, choose *New Application*, and replace that constant.
2. Set the Discord application icon to the Apple Music logo. Discord uses that icon when artwork is not loaded.

## Develop

The app is the Slint shell in `app/`, using the Rust engine in `core/`:

```powershell
cargo run --release --manifest-path app\Cargo.toml
```

The app version lives in `package.json`; the native app reads it at build time, so bumping the version only touches one place. Its log is `%APPDATA%\KyoPresence\kyo-presence.log` (rotated to `.old` at 1 MiB).

## Build an installer

Install `cargo-packager` once, then build:

```powershell
cargo install cargo-packager --version 0.11.8 --locked
cargo packager --release --manifest-path app\Cargo.toml
# -> app/target/release/kyo-presence_<version>_x64-setup.exe
```

## How it works

- `core/src/media/smtc.rs` subscribes to Windows SMTC events (`SessionsChanged`, `MediaPropertiesChanged`, `PlaybackInfoChanged`, `TimelinePropertiesChanged`) and only reads sessions whose AUMID starts with `AppleInc.AppleMusicWin`. No polling.
- `core/src/app.rs` turns a track and your settings into the desired presence, debounces clears (`clear_delay_ms`), and only sends when the presence changes. Presence is pushed on a fixed 3s tick, so fast skips collapse into one update.
- `core/src/artwork.rs` looks up the artwork URL from the iTunes Search API (`country=ID`, then `US`) and caches by artist/album in memory. One lookup runs at a time; the 3s tick picks up the result.
- `core/src/discord/ipc.rs` owns the Discord named-pipe connection with exponential backoff reconnect (5, 10, 20, 30 seconds).
- Progress in Discord comes from start/end timestamps, so Discord animates the bar itself and the app sends nothing per second.
- Settings live in `%APPDATA%\KyoPresence\config.json` and save on every change.

## Known limits

- **Album artwork needs an iTunes match and internet.** The lookup sends the track title, artist, and album to Apple's iTunes Search API. If there is no match, Discord shows the application icon, which also links to the project site. Artwork is never uploaded; Discord fetches the public URL.
- Discord shows **"Listening to <Discord application name>"** using activity type `Listening`. The payload sets `status_display_type: 0` (name), so the header follows the app name. Rename the Discord application to **Apple Music** in the Developer Portal for that header; this cannot be set from code. Restart Discord and Kyo Presence after renaming so the cached app name refreshes. The body shows the track title, artist, then album (the album rides the large image text line). The large image links to the project site. The progress bar stays animated from timestamps.
- Presence mirrors the **Windows media session**. Apple Music occasionally reports no timeline for radio or streams. The progress bar is omitted rather than guessed.
- Pausing keeps the last presence unless *Clear presence when music is paused* is on.

## Privacy

No telemetry and no history file. When album artwork is enabled, the app sends the track title, artist, and album to Apple's iTunes Search API and caches the result in memory. The only other IPC is the local Discord pipe (`\\.\pipe\discord-ipc-*`). Track metadata exists in memory only.
