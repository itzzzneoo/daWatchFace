<p align="center">
  <img src="assets/branding/banner.png" alt="daWatchFace banner" width="720">
</p>

<h1 align="center">daWatchFace</h1>

<p align="center">
  <b>A visual watch face builder for Da Fit / MoYoung smartwatches.</b><br>
  Written in Rust with <code>eframe</code>/<code>egui</code>.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011%20%7C%20Linux-0078D6" alt="Platform: Windows 10 | 11 | Linux">
  <img src="https://img.shields.io/badge/Rust-1.96%2B-orange?logo=rust" alt="Rust 1.96+">
  <img src="https://img.shields.io/badge/license-GPLv3-blue" alt="License: GPLv3">
</p>

<p align="center">
  <a href="#-screenshots">Screenshots</a> •
  <a href="#-features">Features</a> •
  <a href="#-getting-the-app">Download</a> •
  <a href="#-building-from-source">Build</a> •
  <a href="#-command-line-tool">CLI</a> •
  <a href="#-contributing">Contributing</a>
</p>

---

> [WARNING]
> **Identify your watch's face format and resolution before using this app.** Uploading the wrong format or wrong resolution can make your watch bootloop. Some watches have a fallback and recover after a few minutes, but **some don't**. Use this software at your own risk. I am not responsible for any damage to your watch.

## 📸 Screenshots

<table align="center">
  <tr>
    <td align="center" colspan="2"><img src="assets/screenshots/screenshot1.png" alt="daWatchFace screenshot 1" width="260"></td>
    <td align="center" colspan="2"><img src="assets/screenshots/screenshot2.png" alt="daWatchFace screenshot 2" width="260"></td>
    <td align="center" colspan="2"><img src="assets/screenshots/screenshot3.png" alt="daWatchFace screenshot 3" width="260"></td>
  </tr>
  <tr>
    <td align="center" colspan="2"><img src="assets/screenshots/screenshot4.png" alt="daWatchFace screenshot 4" width="260"></td>
    <td align="center" colspan="2"><img src="assets/screenshots/screenshot5.png" alt="daWatchFace screenshot 5" width="260"></td>
    <td align="center" colspan="2"><img src="assets/screenshots/screenshot6.png" alt="daWatchFace screenshot 6" width="260"></td>
  </tr>
  <tr>
    <td align="center" colspan="3"><img src="assets/screenshots/screenshot7.png" alt="daWatchFace screenshot 7" width="260"></td>
    <td align="center" colspan="3"><img src="assets/screenshots/screenshot8.png" alt="daWatchFace screenshot 8" width="260"></td>
  </tr>
</table>

## Features

| Feature                                              | Status         |
| ---------------------------------------------------- |:--------------:|
| Digital time element                                 | ✅ Supported    |
| Custom background images                             | ✅ Supported    |
| Custom fonts for elements                            | ✅ Supported    |
| Preview image rendering                              | ✅ Supported    |
| `.bin` watch face export                             | ✅ Supported    |
| Project saving                                       | ✅ Supported    |
| Identifying watch face format used by your watch     | ✅ Supported    |
| Other elements (date, steps, weather, battery, etc.) | 🗓️ Planned     |
| Uploading to the watch                               | 🔜 Coming soon |

### Watch face formats

| Da Fit / MoYoung format | ID     | Status        |
| ----------------------- |:------:|:-------------:|
| v2 New Format           | `0x23` | ✅ Supported   |
| Type A                  | `0x04` | 🗓️ Planned    |
| Type B                  | `0x84` | 🗓️ Planned    |
| Type C                  | `0x81` | 🗓️ Planned    |
| Other formats*          |        | ❌ Unsupported |

> *Some Da Fit watches (mainly SiFli chip watches) do not use the generic Da Fit/MoYoung formats, instead they use a custom format. Watches that use custom formats are not supported by this app.

### Identifying watch face format

The **Watch format** tab identifies the watch face format used by a watch. Enter the watch's store values from [daWatch](https://github.com/itzzzneoo/daWatch) in About -> watch info (`tpls`, `fv`, `api_ver`, `func_ver` and `max_size`) then click **Download 5 faces & check**. The app downloads five random watch faces to a temp folder, cross-checks their headers and canvas sizes, and reports the detected format and whether daWatchFace supports it. In a future BLE update (which will also introduce uploading the watch faces directly to the watch), you will not have to use the mobile daWatch app to get the watch's store values.

### Resolutions

| Resolution               | Status      |
| ------------------------ |:-----------:|
| 240 × 296                | ✅ Supported |
| Other common resolutions | 🗓️ Planned  |

## Platforms

| Platform                    | Status          |
| --------------------------- |:---------------:|
| Windows 10 / 11 (x86_64)    | ✅ Supported     |
| Linux (x86_64, glibc 2.28+) | ✅ Supported     |
| macOS                       | ❌ Not supported |
| Android                     | 🗓️ Planned      |

The Linux binaries require glibc 2.28 or newer. This covers current Debian/Ubuntu, Fedora/RHEL/Rocky and Arch releases.

### Uploading watch faces

daWatchFace doesn't support uploading to the watch yet. **[daWatch](https://github.com/itzzzneoo/daWatch)** (my Da Fit mod and daWatchFace's sibling project) supports uploading .bin watch faces to the watch. It currently only supports watches with JieLi chips, so until it gets support for more watches or daWatchFace gets support for uploading to the watch, you can use a third-party utility such as [wrist-canvas](https://github.com/vs182/wrist-canvas).

## 📦 Getting the app

### Windows

1. Download `daWatchFace.exe` from the **Releases** page.
2. Run it. It's portable and self-contained, so there's nothing to install.

The executable is unsigned, so Windows SmartScreen may show a warning when you run it.

Projects and settings are stored in `%APPDATA%\daWatchFace`.

### Linux

1. Download `daWatchFace` from the **Releases** page.
2. Make it executable if needed (`chmod +x daWatchFace`) and run it from a desktop session with X11 or Wayland.

Projects and settings are stored in `$XDG_DATA_HOME/daWatchFace`.

## Building from source

### Requirements

- Windows 10 or 11, or Linux (x86_64)
- A stable Rust toolchain, **1.96 or newer** (edition 2024)
- On Linux: a C compiler and development headers for Wayland/X11 and OpenGL/EGL. System OpenSSL is not required.

<details>
<summary><b>Linux build dependencies</b></summary>

<br>

On Fedora:

```sh
sudo dnf install gcc gcc-c++ make pkgconf-pkg-config wayland-devel libxkbcommon-devel libX11-devel libXcursor-devel libXrandr-devel libXi-devel mesa-libGL-devel mesa-libEGL-devel
```

On Debian/Ubuntu:

```sh
sudo apt install build-essential pkg-config libwayland-dev libxkbcommon-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev libegl1-mesa-dev
```

</details>

### Build and run

From the `daWatchFace` folder on Windows (PowerShell):

```powershell
cargo test --workspace
cargo build --release -p dawatchface-app
.\target\release\daWatchFace.exe
```

On Linux:

```sh
cargo test --workspace
cargo build --release -p dawatchface-app
./target/release/daWatchFace
```

<details>
<summary><b>Linker errors with the GNU toolchain?</b></summary>

<br>

If you use `stable-x86_64-pc-windows-gnu` and a system MinGW/MSYS2 `dlltool.exe` or linker gets picked up, put Cargo and the toolchain's `self-contained` linker directory first on `PATH`:

```powershell
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained;$env:Path"
```

</details>

### Full checks and release builds

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p dawatchface-app
cargo build --release -p dawatchface-cli
```

| Output                               | Description                                |
| ------------------------------------ | ------------------------------------------ |
| `target\release\daWatchFace.exe`     | Windows GUI app (`dawatchface-app` crate)  |
| `target\release\dawatchface-cli.exe` | Windows CLI tool (`dawatchface-cli` crate) |
| `target/release/daWatchFace`         | Linux GUI app (`dawatchface-app` crate)    |
| `target/release/dawatchface-cli`     | Linux CLI tool (`dawatchface-cli` crate)   |

## 💻 Command-line tool

```text
daWatchFace CLI 1.1.0

USAGE:
  dawatchface-cli <command> [options]
```

| Command                         | Description                                               |
| ------------------------------- | --------------------------------------------------------- |
| `inspect <pack.bin> [--json]`   | Parse and summarise a pack                                |
| `validate <pack.bin> [--json]`  | Run the strict old-v3 validator (exits with 1 if invalid) |
| `render <pack.bin> -o face.png` | Render a pack to an image                                 |
| `build-black-time -o out.bin`   | Build the golden `black_time` fixture                     |
| `decode-bg <image> -o bg.png`   | Process a background image                                |
| `face <project-id>`             | Render or export a saved project                          |
| `corpus <dir>`                  | Parse and validate every `.bin` under a folder            |
| `ble info \| scan \| upload`    | Bluetooth upload status                                   |

Bluetooth upload is disabled in this build: `ble info` reports it as unsupported, and `ble scan` / `ble upload` exit with an explanation.

<details>
<summary><b>All options for <code>render</code>, <code>decode-bg</code> and <code>face</code></b></summary>

<br>

```text
render <pack.bin> -o face.png [--thumb t.png] [--time HH:MM]

decode-bg <image> -o bg.png [--blur N] [--darken F] [--colours N]
          [--dither|--no-dither] [--stretch] [--focal X,Y] [--auto-fit]

face <project-id> [--data-dir DIR] [--time HH:MM] [-o face.png]
     [--bin out.bin] [--thumb t.png]
```

</details>

## 🗂️ Project structure

```text
daWatchFace/
├── assets/
│   ├── branding/        Branding assets
│   ├── fonts/           Fonts
│   └── screenshots/     Screenshots
├── crates/
│   ├── core/            dawatchface-core: face pipeline, encoder, validator, store (no GUI/BLE)
│   ├── ble/             dawatchface-ble: capability gate for Bluetooth upload
│   ├── cli/             dawatchface-cli: command-line tool
│   └── app/             dawatchface-app: desktop GUI (binary: daWatchFace)
├── Cargo.toml
├── Cargo.lock
├── README.md
├── THIRD-PARTY-NOTICES.md
└── LICENSE
```

**Key dependencies** (pinned in `Cargo.lock`): `eframe`/`egui` 0.38.1 (wgpu backend), `image` 0.25.10, `ab_glyph` 0.2.33, `rfd` 0.18.0, `ureq` 3.6.1 (`native-tls`/SChannel on Windows, `rustls`/`aws-lc-rs` with `webpki-roots` on Linux; no system OpenSSL), `serde`/`serde_json`, `sha2`, `uuid`, `chrono` and `directories`.

## 🤝 Contributing

Forks and merge requests are welcome, as long as you follow the GPLv3 license. If you find a bug, please open an issue.

If this project helped you, please leave a star.

### Become a tester

Do you have a watch that uses an unsupported face format? Becoming a tester will help me add support for it. Open an issue or contact me on Discord (**@itzzzneoo**).

Testers use experimental software, which may not work correctly and **can brick your watch**. I am not responsible for anything that may happen.

## 📄 License

daWatchFace is licensed under the [GNU General Public License v3.0](LICENSE). See [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) for third-party components. I am not affiliated with Mo Young Limited.
