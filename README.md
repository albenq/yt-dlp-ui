# YT-DLP UI

A cross-platform desktop GUI for [yt-dlp](https://github.com/yt-dlp/yt-dlp), built with Tauri v2 + Svelte + Rust.

![screenshot](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-blue)
![build](https://img.shields.io/badge/build-Tauri%20v2-green)

## ✨ Features

- **Simple Mode** — Paste URL, pick a preset, download. No parameters to remember.
- **Advanced Mode** — Visual parameter builder with tabs (General / Video / Audio / Subtitles / Network / Post-Processing). Save as presets.
- **Download Queue** — Real-time progress, speed, ETA, cancel/resume.
- **Portable** — All settings saved to `portable-config.json` alongside the executable. Copy the folder and your config moves with you.
- **Auto Tool Download** — First-launch wizard automatically downloads yt-dlp and ffmpeg.
- **Theme Support** — Dark and Light themes.
- **i18n** — English and Chinese (zh-CN) interface.

## 🧱 Tech Stack

| Layer | Technology | Version |
|-------|-----------|---------|
| Desktop Framework | [Tauri v2](https://v2.tauri.app/) | 2.x |
| Frontend | [Svelte](https://svelte.dev/) 5 + [Vite](https://vite.dev/) 8 | — |
| Backend | [Rust](https://www.rust-lang.org/) | 2021 edition |
| Styling | CSS Custom Properties (dark/light themes) | — |
| Download Engine | [yt-dlp](https://github.com/yt-dlp/yt-dlp) | latest |
| Media Processing | [FFmpeg](https://ffmpeg.org/) (optional) | latest |

## 📦 Prerequisites

Before building, you need:

| Dependency | Version | Download |
|-----------|---------|----------|
| **Rust** | 1.77+ | [https://rustup.rs](https://rustup.rs) |
| **Node.js** | 20+ | [https://nodejs.org](https://nodejs.org) |
| **MSVC Build Tools** (Windows only) | — | [Visual Studio 2017+](https://visualstudio.microsoft.com/vs/community/) with "Desktop development with C++" workload |
| **WebView2** (Windows only) | — | Pre-installed on Windows 10+ / [Evergreen Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) |

### Windows-specific Setup

After installing Rust with `rustup-init.exe`, ensure `%USERPROFILE%\.cargo\bin` is in your PATH.
For MSVC, install Visual Studio Community 2017+ and select the "Desktop development with C++" workload.

## 🔧 Build from Source

```bash
# 1. Clone the repository
git clone https://github.com/albenq/yt-dlp-ui.git
cd yt-dlp-ui

# 2. Install frontend dependencies
npm install

# 3. Build frontend
npm run build

# 4. Build the desktop application
npx tauri build
```

The compiled binary will be at:

| Platform | Path |
|----------|------|
| **Windows** | `src-tauri/target/release/app.exe` |
| **Windows Installer** | `src-tauri/target/release/bundle/nsis/yt-dlp-ui_0.1.0_x64-setup.exe` |
| **Windows MSI** | `src-tauri/target/release/bundle/msi/yt-dlp-ui_0.1.0_x64_en-US.msi` |

### Development Mode

```bash
npm run dev        # Start Vite dev server
npx tauri dev      # Launch app with hot reload
```

## 🚀 First Run

1. Launch the application.
2. If yt-dlp and ffmpeg are not detected, a setup wizard will appear.
3. Click **Auto Download** to download yt-dlp and ffmpeg automatically.
4. Paste a video URL, select a preset, and click download.

All settings are saved to `portable-config.json` in the application directory.

## 🗂️ Project Structure

```
yt-dlp-ui/
├── src/                    # Frontend (Svelte)
│   ├── App.svelte          # Main layout + setup wizard
│   ├── app.css             # Global styles + themes
│   └── lib/
│       ├── tauri.js        # IPC bridge
│       ├── i18n.js         # Translations (zh-CN, en)
│       ├── SimpleMode.svelte
│       ├── AdvancedMode.svelte
│       ├── DownloadQueue.svelte
│       └── Settings.svelte
├── src-tauri/              # Backend (Rust)
│   ├── src/
│   │   ├── lib.rs          # App entry + IPC commands
│   │   ├── config.rs       # Config read/write (JSON)
│   │   ├── discover.rs     # Tool detection
│   │   ├── download.rs     # Download manager + progress
│   │   └── auto_download.rs# Tool auto-download
│   ├── Cargo.toml
│   └── tauri.conf.json
├── package.json
└── vite.config.js
```

## 📋 Open Source Components

This project bundles or depends on the following open source projects:

| Component | License | Repository |
|-----------|---------|------------|
| [Tauri](https://v2.tauri.app/) | Apache-2.0 / MIT | [https://github.com/tauri-apps/tauri](https://github.com/tauri-apps/tauri) |
| [Svelte](https://svelte.dev/) | MIT | [https://github.com/sveltejs/svelte](https://github.com/sveltejs/svelte) |
| [Vite](https://vite.dev/) | MIT | [https://github.com/vitejs/vite](https://github.com/vitejs/vite) |
| [Rust](https://www.rust-lang.org/) | Apache-2.0 / MIT | [https://github.com/rust-lang/rust](https://github.com/rust-lang/rust) |
| [yt-dlp](https://github.com/yt-dlp/yt-dlp) | Unlicense | [https://github.com/yt-dlp/yt-dlp](https://github.com/yt-dlp/yt-dlp) |
| [FFmpeg](https://ffmpeg.org/) | LGPL / GPL | [https://github.com/FFmpeg/FFmpeg](https://github.com/FFmpeg/FFmpeg) |
| [FFmpeg Builds](https://github.com/BtbN/FFmpeg-Builds) | GPL | [https://github.com/BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds) |
| [serde](https://serde.rs/) | Apache-2.0 / MIT | [https://github.com/serde-rs/serde](https://github.com/serde-rs/serde) |
| [tokio](https://tokio.rs/) | MIT | [https://github.com/tokio-rs/tokio](https://github.com/tokio-rs/tokio) |
| [ureq](https://github.com/algesten/ureq) | Apache-2.0 / MIT | [https://github.com/algesten/ureq](https://github.com/algesten/ureq) |
| [zip](https://github.com/zip-rs/zip) | MIT | [https://github.com/zip-rs/zip](https://github.com/zip-rs/zip) |

## 📄 License

This project is licensed under the MIT License.
