<div align="center">

# Hoshi Reader Linux（非官方）

[English](README.md) | **简体中文**

![Platform](https://img.shields.io/badge/platform-Linux%20(x86__64)-lightgrey)
![Release](https://img.shields.io/github/v/release/back2era/Hoshi-Reader-Linux)
![License](https://img.shields.io/github/license/back2era/Hoshi-Reader-Linux)

</div>

> 本项目是 [Manhhao](https://github.com/Manhhao) 开发的 [Hoshi-Reader-Desktop](https://github.com/Manhhao/Hoshi-Reader-Desktop) 的**非官方 Linux 移植版**（基于 [Hoshi-Reader-Desktop-CN](https://github.com/back2era/Hoshi-Reader-Desktop-CN)）。
> 最初仅用于个人阅读与学习，核心功劳归原作者 Manhhao 所有。Linux 版相关问题请直接在本仓库反馈，不要提交到上游仓库。

## 实机截图

<p align="center">
  <img src="docs/screenshots/linux-reader.png" width="96%" alt="竖排阅读与查词弹窗（墨水灰纸主题）">
</p>
<p align="center">
  <img src="docs/screenshots/linux-bookmark.png" width="96%" alt="浮层书签效果">
</p>
<p align="center">
  <img src="docs/screenshots/linux-bookshelf.png" width="48%" alt="书架（墨水灰纸主题）">
  <img src="docs/screenshots/linux-dictionary.png" width="48%" alt="词典搜索（Gruvbox 深色主题）">
</p>

## 下载安装

前往 [Releases](https://github.com/back2era/Hoshi-Reader-Linux/releases/latest) 页面下载对应安装包：

| 发行版 | 安装包 | 安装 / 运行方式 |
|---|---|---|
| Debian 13+ / Ubuntu 24.04+ / Linux Mint 22+ / Pop!_OS 24.04+ | **`.deb`** | `sudo apt install ./Hoshi.Reader_*.deb` |
| Arch / Fedora 40+ / openSUSE Tumbleweed / 其他发行版 | **`.AppImage`** | `chmod +x Hoshi.Reader_*.AppImage && ./Hoshi.Reader_*.AppImage` |

- 仅支持 **`x86_64`**，且要求 **`glibc >= 2.39`**（在 Ubuntu 24.04 上构建，Ubuntu 22.04 / Debian 12 等较旧系统无法运行预编译包）。
- 若运行 `.AppImage` 提示缺少 FUSE，请安装 `libfuse2` / `fuse2`，或加 `--appimage-extract-and-run` 运行。
- **推荐的可选运行库**：
  - 日文字体（强烈推荐）：`fonts-noto-cjk`（Debian/Ubuntu）/ `noto-fonts-cjk`（Arch）
  - 剪贴板监控：`wl-clipboard`（Wayland）或 `xclip` / `xsel`（X11）
  - Anki 句子音频裁剪：`ffmpeg`
  - 系统钥匙串保存 Google OAuth 凭证：`libsecret-tools` / `libsecret`（未安装时会自动回退到权限 `0600` 的 `$XDG_DATA_HOME/hoshi-reader/auth.json`）

## 相比上游的主要差异

- **中英双语界面**：默认 **English**，可在 **设置 → 外观 → 语言 / Language** 中实时切换 `简体中文`、`English` 或 `跟随系统`（包含查词弹窗的活用变形提示）。
- **7 套内置阅读配色**（附带全界面配套主题）：`墨水灰纸 (E-Ink Gray)`、`暗牛皮纸 (Warm Dim)`、`Solarized 浅色`、`Gruvbox 浅色`、`Everforest 浅色`、`Catppuccin 拿铁`、`Gruvbox 深色`。
- **继承自 CN 分支的实用功能**：
  - 右侧**本书注释（Book Notes）**分栏（选中文本 → 右键 →「添加到本书注释」）
  - 系统 `.epub` 文件关联与单实例打开（`Exec=hoshi-reader %F`）
  - 在 **设置 → 同步** 中直接填写 **Google OAuth 凭证**，无需重新编译
- **Linux / WebKitGTK 适配与修复**：
  - 竖排日文强制启用 OpenType `vert` / `vrt2` 标点特性
  - 同步阅读器 `iframe` 的 `color-scheme`，修复深色 GTK 主题下护眼/浅色模式变深灰底黑字的问题
  - 在 Linux/Wayland 下创建窗口前应用 `.window-state.json` 中保存的尺寸/最大化/全屏状态，并在关窗时显式保存书签
  - 忽略翻页/滚动时 WebKitGTK 派发的伪 `mousemove` 事件，并取消待触发的悬停查词，避免误弹窗
- 使用独立应用标识 `hoshi-reader`（数据目录 `~/.local/share/hoshi-reader/`），不会与使用 `de.manhhao.hoshi` 的其他 Linux 移植版发生覆盖冲突。

## 已知限制

- 目前仅支持 **`x86_64` 且 `glibc >= 2.39`**（暂未提供 ARM64 构建）。
- **有声书自动语音转写**暂不支持 Linux（手动导入已有的 `SRT` / `TXT` 字幕进行对齐可正常使用）。
- **内置自动更新**已禁用，请前往 [Releases](https://github.com/back2era/Hoshi-Reader-Linux/releases) 手动下载更新。
- **日文输入法自动切换**在 Linux 上为空操作。
- **NVIDIA + Wayland**：如遇白屏，可使用以下环境变量启动：
  ```sh
  WEBKIT_DISABLE_DMABUF_RENDERER=1 hoshi-reader
  ```

## 从源码编译

### Debian / Ubuntu

```sh
sudo apt update && sudo apt install -y \
  pkg-config cmake patchelf \
  libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev \
  libjavascriptcoregtk-4.1-dev libayatana-appindicator3-dev \
  librsvg2-dev libssl-dev libdbus-1-dev
```

*(提示：在 Ubuntu 24.04 上需要安装 `gcc-14 g++-14` 并加上 `CC=gcc-14 CXX=g++-14`，以满足 `hoshidicts` 的 C++23 编译要求。)*

### Arch Linux

```sh
sudo pacman -S --needed \
  base-devel cmake pkgconf patchelf \
  webkit2gtk-4.1 gtk3 libsoup3 libayatana-appindicator librsvg \
  openssl dbus nodejs pnpm rust
```

### 构建与运行

```sh
git clone https://github.com/back2era/Hoshi-Reader-Linux.git
cd Hoshi-Reader-Linux
pnpm install
pnpm check
pnpm tauri dev                      # 开发模式运行
pnpm tauri build --bundles deb      # 打包 .deb（或使用 --no-bundle 仅编译二进制）
```

## 开源协议与致谢

- 与上游一致，采用 **GPL-3.0** 协议开源，详见 [LICENSE](LICENSE)。
- 感谢原作者 [Manhhao/Hoshi-Reader-Desktop](https://github.com/Manhhao/Hoshi-Reader-Desktop) 提供主体程序与 `hoshidicts` 词典引擎。
- 如果你是 Arch 用户并需要离线 `sherpa-onnx` 有声书自动转写功能，也可以参考 [YashaNoos/Hoshi-Reader-for-Linux-unofficial-](https://github.com/YashaNoos/Hoshi-Reader-for-Linux-unofficial-)。
