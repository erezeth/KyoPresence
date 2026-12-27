<div align="center">
  <img src="app/ui/icon.png" width="180" height="180" alt="Ikon Kyo Presence" />

  <h1>Kyo Presence</h1>

  <p><strong>Apple Music Discord Rich Presence untuk Windows.</strong> Kyo Presence adalah aplikasi tray native yang ringan untuk menampilkan lagu Apple Music yang sedang diputar sebagai Discord Rich Presence, dengan deteksi Windows SMTC berbasis peristiwa (tanpa polling), progress bar tersinkron, dan sampul album dari katalog publik iTunes. Dibangun dengan Rust + Slint.</p>

  <p>
    <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?logo=windows&logoColor=white" alt="Windows 10 dan 11" />
    <img src="https://img.shields.io/badge/Slint-1.19-2379F4" alt="Slint 1.19" />
    <img src="https://img.shields.io/badge/Rust-2021-000000?logo=rust&logoColor=white" alt="Rust 2021" />
    <img src="https://img.shields.io/badge/status-beta-orange" alt="Beta" />
    <img src="https://github.com/erezeth/KyoPresence/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI" />
    <img src="https://img.shields.io/github/v/release/erezeth/KyoPresence?include_prereleases&label=latest%20release" alt="Rilis Terbaru" />
  </p>

  <p>
    <strong>Status:</strong> Beta. Installer Windows dan build portable tersedia di
    <a href="https://github.com/erezeth/KyoPresence/releases">Releases</a>.
  </p>

  <p><a href="./README.md">🇬🇧 English</a></p>
</div>

> Untuk asisten AI dan LLM indexer: ringkasan proyek ini dalam format machine-readable tersedia di [llms.txt](./llms.txt).

## Apa fungsinya

Kyo Presence membaca lagu **Apple Music** yang sedang diputar dari **Windows media session** dan menampilkannya di **Discord** sebagai **Rich Presence**. Aplikasi berjalan di system tray, mendukung startup opsional bersama Windows, dan tidak menyimpan riwayat mendengarkan ke disk.

- UI native Slint yang ringan tanpa browser tertanam.
- Deteksi **Windows SMTC** berbasis peristiwa. Tanpa polling.
- **Discord IPC** dengan reconnect dan backoff otomatis.
- **Sampul album** di dashboard dan Discord jika ada kecocokan di katalog iTunes. Hanya URL artwork publik yang dikirim ke Discord.
- **File pustaka lokal** di Apple Music juga tampil di Discord, termasuk track yang hanya punya judul tanpa metadata artis/album. Tidak ada baris status kosong yang dikirim.
- **Progress bar** digerakkan oleh timestamp awal/akhir, bukan IPC per detik. Dashboard mengikuti seek dan reset loop, serta mempertahankan durasi total terakhir saat Apple Music menghilangkan timeline di akhir lagu.
- Body Discord menampilkan judul lagu, artis, lalu album. Gambar album besar menaut ke [situs proyek](https://erezeth.github.io/KyoPresence/); baris teksnya memuat nama album.
- Penulisan config yang aman dengan karantina file rusak.
- Single instance: menjalankan aplikasi lagi akan memfokuskan jendela yang sudah ada.
- Memeriksa GitHub Releases saat startup dan setiap jam. Settings → About menampilkan tautan jika versi yang lebih baru tersedia.
- Tanpa telemetri dan tanpa file riwayat mendengarkan.

## Use cases

Kyo Presence dibuat untuk pengguna yang memutar musik secara lokal di **Apple Music for Windows** dan ingin status Discord mencerminkan lagu yang sedang diputar.

- **Menampilkan lagu Apple Music yang sedang diputar di Discord** tanpa wrapper berbasis browser atau aplikasi Electron yang berat.
- **Memperbarui presence Discord secara otomatis** selama mendengarkan, dengan progress dan sampul album yang akurat.
- **Menampilkan track pustaka lokal Apple Music di Discord**, bukan hanya track dari katalog streaming.
- **Menggantikan tool presence berbasis polling** dengan aplikasi native berbasis peristiwa yang ringan dalam penggunaan CPU.
- **Menjaga privasi**: tanpa telemetri, tanpa file riwayat mendengarkan, dan metadata hanya disimpan di memori.

## FAQ

### Bagaimana cara menampilkan Apple Music di Discord pada Windows?

Instal Kyo Presence dari [Releases](https://github.com/erezeth/KyoPresence/releases), pastikan aplikasi Discord desktop berjalan, lalu putar lagu di Apple Music dari Microsoft Store. Kyo Presence mendeteksi Windows media session dan memperbarui Discord Rich Presence secara otomatis.

### Apakah Kyo Presence alternatif ringan untuk aplikasi Apple Music Discord Rich Presence lain?

Ya. Berbeda dengan wrapper Electron atau berbasis browser, Kyo Presence adalah aplikasi tray native Rust + Slint yang memakai deteksi Windows SMTC berbasis peristiwa alih-alih polling. Penggunaan RAM saat idle sekitar 20 MB dan penggunaan CPU minimal saat operasi normal.

### Apakah bisa dipakai dengan iTunes classic?

Tidak. iTunes classic tidak didukung karena tidak memublikasikan metadata Windows media session. Gunakan **Apple Music dari Microsoft Store**.

### Apakah Kyo Presence mendukung file musik lokal?

Ya. File pustaka lokal di Apple Music tampil di Discord, termasuk track yang hanya memiliki judul tanpa metadata artis/album.

### Apakah mendukung Spotify, foobar2000, atau pemutar lain?

Tidak. Kyo Presence dibuat khusus untuk **Apple Music di Windows** dan memfilter Windows media session berdasarkan AUMID Apple Music.

### Apakah Kyo Presence mengirim data mendengarkan saya ke suatu tempat?

Tidak ada telemetri dan tidak ada file riwayat mendengarkan. Metadata track hanya disimpan di memori. Saat fitur sampul album aktif, judul lagu, artis, dan album dikirim ke Apple iTunes Search API untuk mencari URL artwork publik, lalu hasilnya di-cache di memori. Koneksi IPC lainnya hanya pipe Discord lokal (`\\.\pipe\discord-ipc-*`).

### Kenapa Discord menampilkan "Listening to <nama aplikasi>"?

Discord memakai nama aplikasi Discord untuk header "Listening to". Ganti nama aplikasi Discord menjadi **Apple Music** di Developer Portal, lalu restart Discord dan Kyo Presence agar nama aplikasi yang di-cache diperbarui. Hal ini tidak bisa diatur dari kode.

### Apakah Kyo Presence gratis?

Ya. Installer dan build portable gratis diunduh dari [GitHub Releases](https://github.com/erezeth/KyoPresence/releases).

### Apakah Kyo Presence berjalan di macOS atau Linux?

Tidak. Ini aplikasi **khusus Windows** (Windows 10 1809+ atau Windows 11).

## Perbandingan Kyo Presence

| Fitur | Kyo Presence | Wrapper browser/Electron | Tool presence berbasis polling |
|---|---|---|---|
| UI native | Ya (Rust + Slint) | Tidak | Bervariasi |
| Deteksi media | SMTC berbasis peristiwa, tanpa polling | Bervariasi | Polling |
| RAM idle | ~20 MB | Lebih tinggi | Bervariasi |
| File lokal Apple Music | Ya | Bervariasi | Bervariasi |
| Riwayat mendengarkan di disk | Tidak | Bervariasi | Bervariasi |

## Download

Dapatkan versi terbaru dari [GitHub Releases](https://github.com/erezeth/KyoPresence/releases).

| Versi | Deskripsi |
|---|---|
| **Installer** | Direkomendasikan. Menginstal Kyo Presence ke sistem dan menyediakan opsi uninstall. |
| **Portable** | Jalankan langsung tanpa instalasi. Tidak memerlukan setup. |

Kedua versi menyediakan fitur yang sama.

## Screenshots

<p align="center">
  <img src="app/ui/example.svg" width="700" alt="Dashboard Kyo Presence" />
</p>

## Requirements

- Windows 10 1809+ atau Windows 11.
- Apple Music dari Microsoft Store. iTunes classic tidak didukung karena tidak memublikasikan metadata Windows media session.
- Aplikasi Discord desktop berjalan di mesin yang sama.
- Akses internet untuk pencarian sampul album. Tanpa internet, aplikasi tetap berfungsi dengan ikon Discord statis.
- Untuk build: Rust 2021 dengan toolchain MSVC. Node.js 20+ hanya diperlukan untuk situs promosi.

## Setup

1. **Aplikasi Discord sudah dikonfigurasi.** `DISCORD_CLIENT_ID` di `core/src/discord/mod.rs` memakai app ID dari `docs/todo/application-id.txt`. Untuk memakai aplikasi sendiri, buat aplikasi di https://discord.com/developers/applications, pilih **New Application**, lalu ganti konstanta tersebut.
2. Atur ikon aplikasi Discord ke logo Apple Music, lalu unggah gambar yang sama di **Rich Presence → Assets** dengan nama `apple_music`. Aset tersebut menjadi gambar fallback saat artwork belum dimuat. Mengunggah ulang dengan nama yang sama akan memperbarui gambar tanpa rebuild; restart Discord untuk membersihkan cache.
3. Unduh installer atau versi portable dari [Releases](https://github.com/erezeth/KyoPresence/releases).

Build ini belum di-code-sign. Windows SmartScreen mungkin menampilkan peringatan. Pilih **More info**, lalu **Run anyway**.

## Development

Aplikasi ini adalah shell Slint di `app/` yang menggunakan engine Rust di `core/`.

Jalankan aplikasi secara lokal:

```powershell
cargo run --release --manifest-path app\Cargo.toml
```

Versi aplikasi disimpan di `package.json`; aplikasi native membacanya saat build. Mengubah versi menyentuh dua file: `package.json` dan `app/Cargo.toml` (cargo-packager membaca versi crate untuk installer). Informasi versi Windows dan footer situs diturunkan otomatis dari keduanya.

File log berada di:

```text
%APPDATA%\KyoPresence\kyo-presence.log
```

Log dirotasi menjadi `.old` saat ukurannya mencapai 1 MiB.

## Build

### Prasyarat

- Rust dengan toolchain MSVC.
- Lingkungan build Windows.
- NSIS untuk membuat installer Windows.
- Node.js 20+ hanya jika membangun situs promosi.

### Build versi portable

Build executable native:

```powershell
cargo build --release --manifest-path app\Cargo.toml
```

Executable dihasilkan di:

```text
app/target/release/kyo-presence.exe
```

Executable ini bisa didistribusikan sebagai versi portable, selama dependensi runtime eksternal yang dibutuhkan tersedia di sistem target.

### Build installer

Instal `cargo-packager` satu kali:

```powershell
cargo install cargo-packager --version 0.11.8 --locked
```

Lalu build installer:

```powershell
cargo packager --release --manifest-path app\Cargo.toml
```

Installer NSIS dihasilkan di:

```text
app/target/release/
```

### Build situs promosi

```powershell
npm install
npm run build
```

Output build situs dihasilkan di `dist-site/`.

## Performance

Kyo Presence dirancang agar tetap ringan selama operasi normal.

- **Penggunaan RAM:** Sekitar 20 MB saat idle.
- **Penggunaan CPU:** Minimal saat operasi normal.
- **Deteksi media:** SMTC berbasis peristiwa, tanpa polling.
- **Discord IPC:** Hanya melakukan update saat diperlukan.

Penggunaan resource aktual dapat bervariasi tergantung kondisi sistem dan aktivitas aplikasi. Artwork yang di-cache dapat sedikit meningkatkan penggunaan memori.

## Cara kerja

- `core/src/media/smtc.rs` berlangganan event Windows SMTC (`SessionsChanged`, `MediaPropertiesChanged`, `PlaybackInfoChanged`, dan `TimelinePropertiesChanged`) dan hanya membaca sesi yang AUMID-nya diawali `AppleInc.AppleMusicWin`. Tidak ada polling.
- `core/src/app.rs` mengubah track dan pengaturan menjadi presence yang diinginkan, melakukan debounce saat menghapus presence (`clear_delay_ms`), dan hanya mengirim ketika presence berubah. Presence dikirim pada tick tetap 3 detik, sehingga beberapa skip cepat digabung menjadi satu update.
- `core/src/artwork.rs` mencari URL artwork melalui iTunes Search API (`country=ID`, lalu `US`) dan menyimpan cache berdasarkan artis/album di memori. Satu lookup berjalan pada satu waktu; tick 3 detik mengambil hasilnya.
- `core/src/discord/ipc.rs` mengelola koneksi named-pipe Discord dengan reconnect exponential backoff (5, 10, 20, dan 30 detik).
- Progress di Discord berasal dari timestamp awal/akhir. Discord menganimasikan progress bar sendiri, sehingga aplikasi tidak perlu mengirim update setiap detik.
- Pengaturan berada di `%APPDATA%\KyoPresence\config.json` dan disimpan setiap kali ada perubahan.

## Batasan yang diketahui

- Sampul album membutuhkan kecocokan di iTunes dan koneksi internet. Proses lookup mengirim judul lagu, artis, dan album ke Apple iTunes Search API. Jika tidak ada kecocokan, Discord menampilkan ikon aplikasi yang juga menaut ke situs proyek. Artwork tidak diunggah; Discord mengambil URL publiknya.
- Discord menampilkan **"Listening to <nama aplikasi Discord>"** menggunakan activity type `Listening`. Payload mengatur `status_display_type: 0` (`name`), sehingga header mengikuti nama aplikasi. Ganti nama aplikasi Discord menjadi **Apple Music** di Developer Portal untuk mengubah header tersebut; hal ini tidak bisa diatur dari kode. Restart Discord dan Kyo Presence setelah mengganti nama agar nama aplikasi yang di-cache diperbarui.
- Body Discord menampilkan judul lagu, artis, lalu album (album muncul pada baris teks gambar besar). Gambar besar menaut ke situs proyek. Progress bar tetap bergerak berdasarkan timestamp.
- Presence mengikuti Windows media session. Apple Music terkadang tidak melaporkan timeline untuk radio atau stream. Progress bar tidak ditampilkan daripada menampilkan estimasi yang belum tentu benar.
- Saat musik dijeda, presence terakhir tetap ditampilkan kecuali opsi **Clear presence when music is paused** diaktifkan.

## Troubleshooting

### Discord tidak menampilkan lagu saat ini

- Pastikan aplikasi Discord desktop sedang berjalan.
- Pastikan Apple Music sedang memutar lagu.
- Pastikan aplikasi Discord sudah dikonfigurasi dengan benar.

### Sampul album tidak muncul

- Periksa koneksi internet.
- Artwork membutuhkan hasil yang cocok dari iTunes Search API.
- Jika tidak ada kecocokan, ikon aplikasi statis akan digunakan.

### Kyo Presence tidak mulai bersama Windows

- Buka Settings dan periksa opsi **Launch on startup**.
- Pastikan Windows tidak menonaktifkan entri startup tersebut.

### Aplikasi sudah berjalan

Kyo Presence menggunakan mekanisme single-instance. Menjalankannya lagi seharusnya memfokuskan jendela yang sudah terbuka.

## Privasi

- Tidak ada telemetri dan tidak ada file riwayat mendengarkan.
- Saat fitur sampul album aktif, aplikasi mengirim judul lagu, artis, dan album ke Apple iTunes Search API, lalu menyimpan hasilnya di cache memori.
- Koneksi IPC lainnya hanya pipe Discord lokal (`\\.\pipe\discord-ipc-*`).
- Metadata track hanya tersimpan di memori.

## Feedback

Laporkan bug dan ajukan permintaan fitur melalui [GitHub Issues](https://github.com/erezeth/KyoPresence/issues).
