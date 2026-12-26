<div align="center">

# Hoshi Reader Linux

![Language](https://img.shields.io/github/languages/top/back2era/Hoshi-Reader-Linux)
![Platform](https://img.shields.io/badge/platform-Linux%20(x86__64)-lightgrey)
![License](https://img.shields.io/github/license/back2era/Hoshi-Reader-Linux)

Standalone Linux port of [Hoshi-Reader-Desktop-CN](https://github.com/back2era/Hoshi-Reader-Desktop-CN) (upstream [Hoshi-Reader-Desktop](https://github.com/Manhhao/Hoshi-Reader-Desktop)), built with **Tauri 2**, **Svelte 5**, **Rust**, **WebKitGTK 4.1**, and **hoshidicts-rs (C++23)**. Supports live **简体中文 / English** switching.

<p align="center">
    <img src=".github/screenshots/home.png" width="49%" alt="home">
    <img src=".github/screenshots/reader.png" width="49%" alt="reader">
    <img src=".github/screenshots/shelf.png" width="49%" alt="shelf">
    <img src=".github/screenshots/statistics.png" width="49%" alt="statistics">
    <img src=".github/screenshots/gallery.png" width="49%" alt="gallery">
    <img src=".github/screenshots/dictionary.png" width="49%" alt="dictionary">
</p>

</div>

## Features / 功能特性

- Vertical (縦書き) and horizontal (横書き) EPUB reading via WebKitGTK 4.1
- Pop-up dictionary supporting Yomitan term, frequency, pitch, and kanji dictionaries (via `hoshidicts-rs`)
- **Live Bilingual UI (简体中文 / English / System)** — switch anytime in **Settings → Appearance → 语言 / Language** (also applies live to the popup dictionary and deinflection labels)
- **Per-book Glossary Notes panel** — select text while reading, right-click → *Add to Book Notes / 添加到本书注释*
- **7 Built-in Community Reading Themes** — one-click swatch presets with matching full-UI themes (replaces the removed Midnight Starlight theme):
  - `E-Ink Gray / 墨水灰纸` (`#dad7d0` / `#2f2e2c`)
  - `Warm Dim / 暗牛皮纸` (`#d8ccb8` / `#352e24`)
  - `Solarized Light / Solarized 浅色` (`#eee8d5` / `#586e75`)
  - `Gruvbox Light / Gruvbox 浅色` (`#f2e5bc` / `#3c3836`)
  - `Everforest Light / Everforest 浅色` (`#f4f0ed` / `#5c6a72`)
  - `Catppuccin Latte / Catppuccin 拿铁` (`#eff1f5` / `#4c4f69`)
  - `Gruvbox Dark / Gruvbox 深色` (`#32302f` / `#d5c4a1`)
- **OS `.epub` file association & single-instance** — open `.epub` files directly from Nautilus/Dolphin/CLI (`Exec=hoshi-reader %F`, D-Bus single-instance)
- **In-app Google OAuth credentials** — configure Google Drive sync Client ID & Secret directly in **Settings → Syncing** (no rebuild required)
- Audio support for local (`local_audio` SQLite database) and remote sources
- Sasayaki (audiobooks synced with SRT/TXT alignment)
- Reading statistics, daily goals, streaks, and heatmaps
- AnkiConnect mining (including Lapis handlebars)
- Discord Rich Presence
- Linux-native integrations:
  - Font weight discovery via `fontconfig` (`fc-list` / `fc-query`)
  - Clipboard monitoring via `wl-paste` (Wayland) / `xclip` / `xsel` (X11)
  - Optional audio decoding via `ffmpeg` for silence detection
  - Credential storage via `secret-tool` (libsecret / Secret Service) with `0600` file fallback (`$XDG_DATA_HOME/hoshi-reader/auth.json`)
  - Native desktop titlebar and window decorations (`tauri.linux.conf.json`)
  - Default CJK fonts (`Noto Serif CJK JP`, `Noto Sans CJK JP`, `Noto Serif JP`, `Noto Sans JP`, `Droid Sans Fallback`)
  - WebKitGTK & Wayland fixes:
    - OpenType `vert` / `vrt2` features enabled for proper vertical Japanese punctuation rendering
    - Synced reader `iframe` `color-scheme` and default text color so Sepia/Light themes render accurately on dark GTK themes
    - Saved window size, maximized, and fullscreen state applied before window creation on Linux (skips unsupported `POSITION` on Wayland) + bookmark flush on close
    - Ignores synthetic `mousemove` events and cancels pending hover-scan timers during page turns and scrolling to prevent accidental lookup popups

## Linux Notes / Linux 平台说明

- **Automatic speech transcription** (macOS Apple Speech / Windows Nakuru) is not yet available on Linux; manual subtitle/text alignment (`SRT`/`TXT`) works natively.
- **Auto-updater** is disabled on Linux so upstream macOS/Windows releases are not offered.
- **Japanese IME auto-switching** is currently a safe no-op on Linux.
- **NVIDIA + Wayland:** If WebKitGTK displays a blank window, launch with:
  ```sh
  WEBKIT_DISABLE_DMABUF_RENDERER=1 hoshi-reader
  ```

## Build & Run / 构建与运行

### 1. System Dependencies (Debian / Ubuntu)

```sh
sudo apt update && sudo apt install -y \
  pkg-config cmake patchelf \
  libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev \
  libjavascriptcoregtk-4.1-dev libayatana-appindicator3-dev \
  librsvg2-dev libssl-dev libdbus-1-dev
```

Optional runtime tools:
```sh
sudo apt install -y wl-clipboard xclip ffmpeg libsecret-tools fonts-noto-cjk
```

### 2. Development

```sh
pnpm install
pnpm check
pnpm tauri dev
```

### 3. Production Build (`.deb` / `.AppImage`)

```sh
pnpm tauri build --bundles deb
```

## Attribution & License

- Based on [back2era/Hoshi-Reader-Desktop-CN](https://github.com/back2era/Hoshi-Reader-Desktop-CN) and upstream [Manhhao/Hoshi-Reader-Desktop](https://github.com/Manhhao/Hoshi-Reader-Desktop).
- Distributed under the GNU General Public License v3.0. See [LICENSE](LICENSE).
