# cursor-rs (Cursor Studio)

[![CI](https://github.com/Arbuzyakaby/cursor-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/Arbuzyakaby/cursor-rs/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows-0078D6?logo=windows)](https://www.microsoft.com/windows)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

A procedural Windows cursor (`.cur` / `.ani`) generator and system cursor applier written in pure **Rust**, featuring the **Cursor Studio** GUI and a full CLI.

No bundled image assets — every pixel, glow, anti-aliased edge, animation frame, and binary `.cur`/`.ani` header is synthesized from scratch in Rust and applied directly via WinAPI.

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
| **Modern** | High-contrast pointer with dark fill, crisp accent border, and soft drop shadow | Arrow tip |
| **Neon** | Cyberpunk notched arrow with pulsing outer halo (ideal for `.ani`) | Arrow tip |
| **Crosshair** | Precision tactical crosshair with center dot and high-visibility outline | Center (`size/2`) |
| **Ring** | Minimalist glowing ring with center pinpoint and orbiting highlight | Center (`size/2`) |

---

## Features

- **One-Click GUI (`eframe` / `egui`)**:
  - Real-time animated preview with dark/light background toggle.
  - Instant presets (`Cyber Cyan`, `Neon Pink`, `Lime Crosshair`, `Golden Ring`).
  - Full color picker + quick color swatches, size slider (`16..128 px`), `.ani` animation toggle, and frame delay control.
  - **Apply Cursor**, **Restore Default**, **Save to File**, and **Load Custom `.cur`/`.ani`** buttons using native Windows file dialogs.
- **Pure-Rust Binary Encoders**:
  - `.cur` — 32-bit BGRA DIB with alpha channel and 1-bit AND mask.
  - `.ani` — RIFF `ACON` container with `anih` header and `LIST`/`fram` icon chunks.
- **Direct WinAPI Integration (`windows-sys`)**:
  - `LoadCursorFromFileW` + `SetSystemCursor` (supports replacing just the normal pointer or all 13 standard cursor roles).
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
# Generate and temporarily apply an animated cursor (press Enter or Ctrl+C to restore)
cargo run --release -- set --style neon --color "#FF2E93" --animated

# Export an animated .ani cursor to disk
cargo run --release -- generate --style ring --color "#00FF88" --animated --out ring.ani

# Permanently apply any existing .cur or .ani file to all cursor roles
cargo run --release -- apply ring.ani --persist --all

# Immediately restore the default Windows system cursor
cargo run --release -- restore
```

---

## Project Structure

```text
src/
├── main.rs    # Entry point (launches GUI by default, or runs CLI subcommands)
├── gui.rs     # Cursor Studio interactive GUI built with eframe/egui
├── render.rs  # Procedural 2D SDF renderer with 4x4 supersampling and animation
├── format.rs  # Pure-Rust .cur (DIB) and .ani (RIFF ACON) binary encoders
└── winapi.rs  # WinAPI wrapper for applying/restoring cursors and native file dialogs
```

---

## Testing

```powershell
cargo test
```

Unit and integration tests verify `.cur` / `.ani` binary structure, unclipped glow bounds with exact hotspot alignment, and live WinAPI loading via `LoadCursorFromFileW`.

## License

[MIT](LICENSE)
