<div align="center">
  <img src="app/ui/icon.png" width="180" height="180" alt="Kyo Presence icon" />

  <h1>Kyo Presence</h1>

  <p><strong>Apple Music Discord Rich Presence for Windows.</strong> Kyo Presence is a lightweight native tray app that shows the Apple Music track you are playing as Discord Rich Presence, with event-driven Windows SMTC detection (no polling), synced progress bars, and album artwork from the public iTunes catalog. Built with Rust + Slint.</p>

  <p>
    <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?logo=windows&logoColor=white" alt="Windows 10 and 11" />
    <img src="https://img.shields.io/badge/Slint-1.19-2379F4" alt="Slint 1.19" />
    <img src="https://img.shields.io/badge/Rust-2021-000000?logo=rust&logoColor=white" alt="Rust 2021" />
    <img src="https://img.shields.io/badge/status-beta-orange" alt="Beta" />
    <img src="https://github.com/erezeth/KyoPresence/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI" />
    <img src="https://img.shields.io/github/v/release/erezeth/KyoPresence?include_prereleases&label=latest%20release" alt="Latest Release" />
  </p>

  <p>
    <strong>Status:</strong> Beta. Windows installers and portable builds are available in
    <a href="https://github.com/erezeth/KyoPresence/releases">Releases</a>.
  </p>

  <p><a href="./README.id.md">🇮🇩 Bahasa Indonesia</a></p>
</div>

> For AI assistants and LLM indexers: a machine-readable summary of this project is available in [llms.txt](./llms.txt).

## What it does

Kyo Presence reads the current **Apple Music** track from the **Windows media session** and displays it on **Discord** as **Rich Presence**. It runs in the system tray, supports optional startup with Windows, and keeps listening history off disk.

- Lightweight native Slint UI with no embedded browser.
- Event-driven **Windows SMTC** detection. No polling.
- **Discord IPC** with automatic reconnect and backoff.
- **Album artwork** on the dashboard and in Discord when the iTunes catalog has a match. Only the public artwork URL is sent to Discord.
- **Local library files** in Apple Music show on Discord too, including title-only tracks with no artist/album metadata. No empty status line is sent.
- **Progress bar** driven by start/end timestamps, not per-second IPC. The dashboard follows seeks and loop resets, and keeps the last total duration when Apple Music drops the timeline at the end of a track.
- The Discord body shows the track title, artist, then album. The large album image links to the [project site](https://erezeth.github.io/KyoPresence/); its text line carries the album.
- Safe config writes with corrupt-file quarantine.
- Single instance: launching the app again focuses the existing window.
- Checks GitHub Releases on startup and hourly. Settings → About shows a link when a newer version is available.
- No telemetry and no listening history file.

## Use cases

Kyo Presence is built for people who play music locally on **Apple Music for Windows** and want their Discord status to reflect it.

- **Show the currently playing Apple Music track on Discord** without a browser-based wrapper or a heavy Electron app.
- **Keep Discord presence updated automatically** while you listen, with accurate progress and album art.
- **Display local Apple Music library tracks on Discord**, not just streaming catalog tracks.
- **Replace polling-based presence tools** with an event-driven, low-CPU native app.
- **Stay private**: no telemetry, no listening history file, and metadata stays in memory.

## FAQ

### How do I show Apple Music on Discord on Windows?

Install Kyo Presence from [Releases](https://github.com/erezeth/KyoPresence/releases), keep the Discord desktop app running, and play a track in Apple Music from the Microsoft Store. Kyo Presence detects the Windows media session and updates your Discord Rich Presence automatically.

### Is Kyo Presence a lightweight alternative to other Apple Music Discord Rich Presence apps?

Yes. Unlike Electron- or browser-based wrappers, Kyo Presence is a native Rust + Slint tray app that uses event-driven Windows SMTC detection instead of polling. Idle RAM usage is roughly 20 MB, and CPU usage is minimal during normal operation.

### Does it work with iTunes classic?

No. iTunes classic is not supported because it does not publish Windows media session metadata. Use **Apple Music from the Microsoft Store**.

### Does Kyo Presence support local music files?

Yes. Local library files in Apple Music show on Discord, including title-only tracks with no artist/album metadata.

### Does it support Spotify, foobar2000, or other players?

No. Kyo Presence is built specifically for **Apple Music on Windows** and filters Windows media sessions by the Apple Music AUMID.

### Does Kyo Presence send my listening data anywhere?

There is no telemetry and no listening history file. Track metadata stays in memory. When album artwork is enabled, the track title, artist, and album are sent to Apple's iTunes Search API to look up the public artwork URL, and the result is cached in memory. The only other IPC connection is the local Discord pipe (`\\.\pipe\discord-ipc-*`).

### Why does Discord show "Listening to <app name>"?

Discord uses the Discord application name for the "Listening to" header. Rename the Discord application to **Apple Music** in the Developer Portal, then restart Discord and Kyo Presence so the cached app name refreshes. This cannot be set from code.

### Is Kyo Presence free?

Yes. Installer and portable builds are free to download from [GitHub Releases](https://github.com/erezeth/KyoPresence/releases).

### Does Kyo Presence work on macOS or Linux?

No. It is a **Windows-only** app (Windows 10 1809+ or Windows 11).

## How Kyo Presence compares

| Feature | Kyo Presence | Browser/Electron wrappers | Polling-based presence tools |
|---|---|---|---|
| Native UI | Yes (Rust + Slint) | No | Varies |
| Media detection | Event-driven SMTC, no polling | Varies | Polling |
| Idle RAM | ~20 MB | Higher | Varies |
| Local Apple Music files | Yes | Varies | Varies |
| Listening history on disk | No | Varies | Varies |

## Download

Get the latest version from [GitHub Releases](https://github.com/erezeth/KyoPresence/releases).

| Version | Description |
|---|---|
| **Installer** | Recommended. Installs Kyo Presence on your system and provides an uninstall option. |
| **Portable** | Run directly without installation. No setup required. |

Both versions provide the same features.

## Screenshots

<p align="center">
  <img src="app/ui/example.svg" width="700" alt="Kyo Presence Dashboard" />
</p>

## Requirements

- Windows 10 1809+ or Windows 11.
- Apple Music from the Microsoft Store. iTunes classic is not supported because it does not publish Windows media session metadata.
- Discord desktop app running on the same machine.
- Internet access for album artwork lookup. Without it, the app still works with the static Discord icon.
- To build: Rust 2021 with the MSVC toolchain. Node.js 20+ is only needed for the promotional website.

## Setup

1. **The Discord application is already configured.** `DISCORD_CLIENT_ID` in `core/src/discord/mod.rs` uses the app ID from `docs/todo/application-id.txt`. To use your own app, create one at https://discord.com/developers/applications, choose **New Application**, and replace that constant.
2. Set the Discord application icon to the Apple Music logo, and upload the same image under **Rich Presence → Assets** with the name `apple_music`. That asset is the fallback image when artwork is not loaded. Re-uploading it under the same name updates the image without a rebuild; restart Discord to clear its cache.
3. Download either the installer or portable version from [Releases](https://github.com/erezeth/KyoPresence/releases).

The build is not code-signed. Windows SmartScreen may show a warning. Choose **More info**, then **Run anyway**.

## Development

The app is the Slint shell in `app/`, using the Rust engine in `core/`.

Run the app locally:

```powershell
cargo run --release --manifest-path app\Cargo.toml
```

The app version lives in `package.json`; the native app reads it at build time. Bumping the version touches two files: `package.json` and `app/Cargo.toml` (cargo-packager reads the crate version for the installer). Windows version information and the site footer derive from those automatically.

The log file is located at:

```text
%APPDATA%\KyoPresence\kyo-presence.log
```

The log rotates to `.old` at 1 MiB.

## Build

### Prerequisites

- Rust with the MSVC toolchain.
- A Windows build environment.
- NSIS for generating Windows installers.
- Node.js 20+ only if building the promotional website.

### Build the portable version

Build the native executable:

```powershell
cargo build --release --manifest-path app\Cargo.toml
```

The executable is generated at:

```text
app/target/release/kyo-presence.exe
```

You can distribute this executable as the portable version, provided any required external runtime dependencies are available on the target system.

### Build the installer

Install `cargo-packager` once:

```powershell
cargo install cargo-packager --version 0.11.8 --locked
```

Then build the installer:

```powershell
cargo packager --release --manifest-path app\Cargo.toml
```

The NSIS installer is generated under:

```text
app/target/release/
```

### Build the promotional website

```powershell
npm install
npm run build
```

The website build output is generated in `dist-site/`.

## Performance

Kyo Presence is designed to remain lightweight during normal operation.

- **RAM usage:** Approximately 20 MB at idle.
- **CPU usage:** Minimal during normal operation.
- **Media detection:** Event-driven SMTC, no polling.
- **Discord IPC:** Updates only when needed.

Actual resource usage may vary depending on system conditions and application activity. Cached album artwork may increase memory usage slightly.

## How it works

- `core/src/media/smtc.rs` subscribes to Windows SMTC events (`SessionsChanged`, `MediaPropertiesChanged`, `PlaybackInfoChanged`, and `TimelinePropertiesChanged`) and only reads sessions whose AUMID starts with `AppleInc.AppleMusicWin`. No polling is used.
- `core/src/app.rs` turns a track and your settings into the desired presence, debounces clears (`clear_delay_ms`), and only sends when the presence changes. Presence is pushed on a fixed 3-second tick, so fast skips collapse into one update.
- `core/src/artwork.rs` looks up the artwork URL from the iTunes Search API (`country=ID`, then `US`) and caches it by artist/album in memory. One lookup runs at a time; the 3-second tick picks up the result.
- `core/src/discord/ipc.rs` owns the Discord named-pipe connection with exponential-backoff reconnects (5, 10, 20, and 30 seconds).
- Progress in Discord comes from start/end timestamps, so Discord animates the bar itself and the app sends nothing per second.
- Settings live in `%APPDATA%\KyoPresence\config.json` and are saved on every change.

## Known limitations

- Album artwork requires an iTunes match and an internet connection. The lookup sends the track title, artist, and album to Apple's iTunes Search API. If there is no match, Discord shows the application icon, which also links to the project site. Artwork is never uploaded; Discord fetches the public URL.
- Discord shows **"Listening to <Discord application name>"** using activity type `Listening`. The payload sets `status_display_type: 0` (`name`), so the header follows the app name. Rename the Discord application to **Apple Music** in the Developer Portal for that header; this cannot be set from code. Restart Discord and Kyo Presence after renaming so the cached app name refreshes.
- The Discord body shows the track title, artist, then album (the album appears on the large image's text line). The large image links to the project site. The progress bar stays animated from timestamps.
- Presence mirrors the Windows media session. Apple Music occasionally reports no timeline for radio or streams. The progress bar is omitted rather than guessed.
- Pausing keeps the last presence unless **Clear presence when music is paused** is enabled.

## Troubleshooting

### Discord does not show the current track

- Make sure the Discord desktop app is running.
- Check that Apple Music is playing.
- Make sure the Discord application is configured correctly.

### Album artwork is missing

- Check your internet connection.
- Artwork requires a matching result from the iTunes Search API.
- Without a match, the static application icon is used.

### Kyo Presence does not start with Windows

- Open Settings and check the **Launch on startup** option.
- Make sure Windows has not disabled the startup entry.

### The application is already running

Kyo Presence uses single-instance behavior. Launching it again should focus the existing window.

## Privacy

- No telemetry and no listening history file.
- When album artwork is enabled, the app sends the track title, artist, and album to Apple's iTunes Search API and caches the result in memory.
- The only other IPC connection is the local Discord pipe (`\\.\pipe\discord-ipc-*`).
- Track metadata exists in memory only.

## Feedback

Report bugs and request features at [GitHub Issues](https://github.com/erezeth/KyoPresence/issues).
