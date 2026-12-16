# cursor-rs (Cursor Studio — Win11 Fluent Edition)

[![CI](https://github.com/Arbuzyakaby/cursor-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/Arbuzyakaby/cursor-rs/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows-0078D6?logo=windows)](https://www.microsoft.com/windows)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

A procedural Windows cursor (`.cur` / `.ani`) generator and system cursor applier written in pure **Rust**, featuring the **Cursor Studio** Windows 11 Fluent Design GUI and a full CLI.

No bundled image assets — every pixel, gradient, glow, anti-aliased edge, animation frame, and binary `.cur`/`.ani` header is synthesized from scratch in Rust and applied directly via WinAPI.

---

<p align="center">
  <img src="assets/gui-screenshot.png" alt="Cursor Studio GUI" width="540" />
</p>

## Built-in Styles

<p align="center">
  <img src="assets/styles-showcase.png" alt="Cursor Styles Showcase" width="720" />
</p>

| Style | Description | Hotspot |
| --- | --- | --- |
| **Win11 Fluent** | Soft-bevel Windows 11 glass pointer with glossy specular sheen and frosted rim | Arrow tip |
| **Modern** | High-contrast pointer with obsidian fill, crisp accent border, and soft drop shadow | Arrow tip |
| **Neon** | Cyberpunk notched arrowhead with pulsing outer halo and energy wave | Arrow tip |
| **Katana** | Ultra-sharp split-blade sci-fi chevron with glowing energy spine and tail shard | Arrow tip |
| **Crosshair** | Precision tactical crosshair with center dot and high-visibility contrast outline | Center (`size/2`) |
| **Ring** | Minimalist glowing ring with center pinpoint and orbiting light arc | Center (`size/2`) |
| **Diamond** | Hollow diamond reticle with glowing cardinal tips and center pinpoint | Center (`size/2`) |
| **Plasma Orb** | Glowing plasma core with dual counter-rotating orbital energy arcs | Center (`size/2`) |

---

## Features

- **Windows 11 Fluent Design GUI (`eframe` / `egui` + DWM)**:
  - Native Windows 11 DWM titlebar dark/light mode sync (`DWMWA_USE_IMMERSIVE_DARK_MODE`, `DWMWA_CAPTION_COLOR`, rounded corners) and system **Segoe UI Variable / Segoe UI** typography.
  - **Dark & Light Mica-inspired themes** with optional **Sync Accent** to match the UI accent to your cursor color.
  - **NavigationView sidebar** with 4 dedicated sections: **Studio**, **Presets**, **Cursor Roles**, and **Export & CLI**.
  - **Interactive Live Preview Stage**:
    - Hover over the canvas for a **1:1 live actual-size cursor test** right under your mouse.
    - 4 preview backgrounds: **Win11 Bloom**, **Dark**, **Light**, and transparency **Checkerboard Grid**.
    - **Hotspot Overlay** crosshair, zoom (`1× / 2× / 3×`), animation playback scrubber (`Play/Pause` + FPS), and live file size estimation.
  - **Advanced Procedural Effects**:
    - **Dual-Tone Gradient** (Primary + Secondary colors, swap button, HEX input, and 10 curated swatches).
    - **4 Animation Modes**: `Pulse`, `RGB Chroma` (rainbow hue cycling), `Energy Wave`, and `Orbit / Spin`.
    - Fine-tuned sliders for **Size (`16..128 px`)**, **Glow Intensity**, **Border Width**, **Shadow Depth**, **Rotation / Tilt** (hotspot-preserving), **Frame Count**, and **Frame Delay**.
  - **Preset Gallery & Randomizer**:
    - 12 curated built-in presets (*Win11 Bloom*, *Cyber Cyan*, *RGB Prism*, *Void Katana*, *Neon Rose*, *Crimson Blade*, *Matrix Sight*, *Solar Orbit*, *Frost Diamond*, *Plasma Core*, *Stealth Matte*, *Emerald Glass*) with live rendered thumbnails.
    - Save your own custom presets and generate instant ideas with **Surprise Me**.
  - **Per-Role System Cursor Manager**:
    - Individually toggle any of the **13 Windows cursor roles** (`OCR_NORMAL`, `OCR_HAND`, `OCR_IBEAM`, `OCR_WAIT`, `OCR_APPSTARTING`, resize arrows, etc.) with quick presets (*Normal Only*, *Pointer + Hand*, *All 13 Roles*).
  - **Export, `.inf` Installer & CLI Generator**:
    - Export `.cur` / `.ani` files, generate a **Windows `.inf` cursor scheme installer pack**, load & apply external `.cur`/`.ani` files, and copy the ready-to-run `cursor-rs` CLI command.
  - **Keyboard Shortcuts**: `Ctrl+Enter` (Apply), `Ctrl+R` (Restore Default), `Ctrl+S` (Save), `Space` (Play/Pause animation).
- **Pure-Rust Binary Encoders**:
  - `.cur` — 32-bit BGRA DIB with alpha channel and 1-bit AND mask.
  - `.ani` — RIFF `ACON` container with `anih` header and `LIST`/`fram` icon chunks.
- **Direct WinAPI Integration (`windows-sys`)**:
  - `LoadCursorFromFileW` + `SetSystemCursor` for instant application to selected cursor roles.
  - `SystemParametersInfoW(SPI_SETCURSORS)` for instant, safe restoration of the default Windows cursor scheme.
  - Console `Ctrl+C` handler in CLI preview mode to automatically restore the system cursor on exit.
- **Zero Runtime Overhead** — once applied, Windows DWM renders the cursor natively; you can close the app immediately.

---

## Quick Start

### Requirements
- Windows 10 / 11
- [Rust toolchain](https://rustup.rs/) (`cargo`)

### Build & Launch GUI

```powershell
git clone https://github.com/Arbuzyakaby/cursor-rs.git
cd cursor-rs
cargo run --release
```

The release executable is built at `target\release\cursor-rs.exe` and opens directly into the GUI without a console window.

---

## CLI Usage

Passing arguments runs `cursor-rs` in command-line mode:

```powershell
# Generate and temporarily apply an animated Win11 Fluent cursor (press Enter or Ctrl+C to restore)
cargo run --release -- set --style fluent --color "#60CDFF" --animated

# Export an animated Katana .ani cursor to disk
cargo run --release -- generate --style katana --color "#A855F7" --animated --out katana.ani

# Permanently apply any existing .cur or .ani file to all cursor roles
cargo run --release -- apply katana.ani --persist --all

# Immediately restore the default Windows system cursor
cargo run --release -- restore
```

---

## Project Structure

```text
src/
├── main.rs    # Entry point (launches GUI by default, or runs CLI subcommands)
├── gui.rs     # Cursor Studio Win11 Fluent GUI built with eframe/egui
├── theme.rs   # Windows 11 Fluent palette, Segoe UI font loader, and custom widgets
├── render.rs  # Procedural 2D SDF renderer with 4x4 supersampling, gradients & animations
├── format.rs  # Pure-Rust .cur (DIB) and .ani (RIFF ACON) binary encoders
└── winapi.rs  # WinAPI wrapper for cursor roles, DWM titlebar theming, and native dialogs
```

---

## Testing

```powershell
cargo test
```

Unit and integration tests verify `.cur` / `.ani` binary structure, all 8 cursor styles, gradients and rainbow animation frames, unclipped glow bounds with exact hotspot alignment, and live WinAPI loading via `LoadCursorFromFileW`.

## License

[MIT](LICENSE)
