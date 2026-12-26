<div align="center">

# Hoshi Reader Linux (unofficial)

**English** | [简体中文](README.zh-CN.md)

![Platform](https://img.shields.io/badge/platform-Linux%20(x86__64)-lightgrey)
![Release](https://img.shields.io/github/v/release/back2era/Hoshi-Reader-Linux)
![License](https://img.shields.io/github/license/back2era/Hoshi-Reader-Linux)

</div>

> **Unofficial Linux port** of [Hoshi-Reader-Desktop](https://github.com/Manhhao/Hoshi-Reader-Desktop) by [Manhhao](https://github.com/Manhhao) (via [Hoshi-Reader-Desktop-CN](https://github.com/back2era/Hoshi-Reader-Desktop-CN)).
> Originally put together for personal reading and learning. All core credit goes to Manhhao — please report Linux-specific issues here, not upstream.

## Screenshots

<p align="center">
  <img src="docs/screenshots/linux-reader.png" width="96%" alt="Vertical Japanese reader with pop-up dictionary (E-Ink Gray theme)">
</p>
<p align="center">
  <img src="docs/screenshots/linux-bookmark.png" width="96%" alt="Floating overlay bookmark">
</p>
<p align="center">
  <img src="docs/screenshots/linux-bookshelf.png" width="48%" alt="Bookshelf (E-Ink Gray theme)">
  <img src="docs/screenshots/linux-dictionary.png" width="48%" alt="Dictionary search (Gruvbox Dark theme)">
</p>

## Download

Get the latest prebuilt packages from the [Releases](https://github.com/back2era/Hoshi-Reader-Linux/releases/latest) page:

| Distro | Package | Install |
|---|---|---|
| Debian 13+ / Ubuntu 24.04+ / Linux Mint 22+ / Pop!_OS 24.04+ | **`.deb`** | `sudo apt install ./Hoshi.Reader_*.deb` |
| Arch / Fedora 40+ / openSUSE Tumbleweed / other distros | **`.AppImage`** | `chmod +x Hoshi.Reader_*.AppImage && ./Hoshi.Reader_*.AppImage` |

- Requires **`x86_64`** and **`glibc >= 2.39`** (built on Ubuntu 24.04; older distros like Ubuntu 22.04 and Debian 12 won't run the prebuilt binaries).
- If `.AppImage` complains about missing FUSE, install `libfuse2` / `fuse2` or run with `--appimage-extract-and-run`.
- **Optional runtime packages:**
  - Japanese fonts (strongly recommended): `fonts-noto-cjk` (Debian/Ubuntu) / `noto-fonts-cjk` (Arch)
  - Clipboard monitor: `wl-clipboard` (Wayland) or `xclip` / `xsel` (X11)
  - Anki sentence audio clipping: `ffmpeg`
  - Keyring storage for Google Drive tokens: `libsecret-tools` / `libsecret` (falls back to a `0600` file in `$XDG_DATA_HOME/hoshi-reader/auth.json`)

## What's different from upstream

- **Bilingual UI:** Defaults to **English**, switchable live to **Simplified Chinese** or **System** in **Settings → Appearance → Language / 语言** (includes dictionary deinflection labels).
- **7 built-in reading palettes** with matching full-UI themes: `E-Ink Gray`, `Warm Dim`, `Solarized Light`, `Gruvbox Light`, `Everforest Light`, `Catppuccin Latte`, and `Gruvbox Dark`.
- **Extra features from the CN fork:**
  - Per-book **Book Notes** side panel (select text → right-click → *Add to Book Notes*)
  - OS `.epub` file association & single-instance launching (`Exec=hoshi-reader %F`)
  - In-app **Google OAuth credentials** setup under **Settings → Syncing** (no rebuild needed)
- **Linux & WebKitGTK fixes:**
  - OpenType `vert` / `vrt2` features enabled for vertical Japanese punctuation
  - Synced reader `iframe` `color-scheme` so Sepia/Light themes render properly on dark GTK themes
  - Saved window size / maximized / fullscreen state applied before window creation on Linux/Wayland, plus bookmark flush on close
  - Suppressed accidental hover-lookup popups triggered by synthetic `mousemove` events during page turns and scrolling
- Separate app identifier (`hoshi-reader`, data stored in `~/.local/share/hoshi-reader/`), so it won't conflict with other Linux builds using `de.manhhao.hoshi`.

## Known limitations

- **`x86_64` and `glibc >= 2.39` only** (no ARM64 builds yet).
- **No automatic speech transcription** for Sasayaki audiobooks on Linux yet. Importing existing `SRT` / `TXT` subtitles for alignment works.
- **No in-app auto-updater** (download new versions from [Releases](https://github.com/back2era/Hoshi-Reader-Linux/releases)).
- **Japanese IME auto-switching** is a no-op on Linux.
- **NVIDIA + Wayland:** If WebKitGTK opens a blank window, launch with:
  ```sh
  WEBKIT_DISABLE_DMABUF_RENDERER=1 hoshi-reader
  ```

## Build from source

### Debian / Ubuntu

```sh
sudo apt update && sudo apt install -y \
  pkg-config cmake patchelf \
  libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev \
  libjavascriptcoregtk-4.1-dev libayatana-appindicator3-dev \
  librsvg2-dev libssl-dev libdbus-1-dev
```

*(Note: on Ubuntu 24.04, install `gcc-14 g++-14` and build with `CC=gcc-14 CXX=g++-14` for C++23 `hoshidicts` support.)*

### Arch Linux

```sh
sudo pacman -S --needed \
  base-devel cmake pkgconf patchelf \
  webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg \
  openssl dbus nodejs pnpm rust
```

### Build & run

```sh
git clone https://github.com/back2era/Hoshi-Reader-Linux.git
cd Hoshi-Reader-Linux
pnpm install
pnpm check
pnpm tauri dev                      # development
pnpm tauri build --bundles deb      # build .deb (or --no-bundle for just the binary)
```

## License & Credits

- Distributed under **GPL-3.0**, same as upstream. See [LICENSE](LICENSE).
- Full credit to [Manhhao/Hoshi-Reader-Desktop](https://github.com/Manhhao/Hoshi-Reader-Desktop) for the original app and `hoshidicts`.
- If you're looking for an Arch-focused port with offline `sherpa-onnx` audiobook transcription, also check out [YashaNoos/Hoshi-Reader-for-Linux-unofficial-](https://github.com/YashaNoos/Hoshi-Reader-for-Linux-unofficial-).
