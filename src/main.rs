#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod format;
mod gui;
mod render;
mod theme;
mod winapi;

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use format::{encode_ani, encode_cur};
use render::{CursorStyle, Rgb, render_animation, render_frame};

struct GenConfig {
    style: CursorStyle,
    color: Rgb,
    size: u32,
    animated: bool,
    frames: usize,
    jiffies: u32,
}

impl Default for GenConfig {
    fn default() -> Self {
        Self {
            style: CursorStyle::Modern,
            color: Rgb::from_hex("#00E5FF").unwrap(),
            size: 48,
            animated: false,
            frames: 24,
            jiffies: 3, // ~20 FPS (3/60 sec per frame)
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("Error: {msg}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        return gui::run_gui();
    };

    match cmd {
        "gui" => gui::run_gui(),
        "-h" | "--help" | "help" => {
            print_help();
            Ok(())
        }
        "set" => cmd_set(&args[1..]),
        "generate" | "gen" => cmd_generate(&args[1..]),
        "apply" => cmd_apply(&args[1..]),
        "restore" => {
            winapi::restore_system_cursors()?;
            println!("Default Windows system cursor restored.");
            Ok(())
        }
        other => Err(format!(
            "Unknown command '{other}'. Run `cursor-rs --help` for usage."
        )),
    }
}

fn cmd_set(args: &[String]) -> Result<(), String> {
    let (cfg, persist, all_roles, _) = parse_gen_options(args)?;

    let ext = if cfg.animated { "ani" } else { "cur" };
    let temp_path = env::temp_dir().join(format!("cursor_rs_active.{ext}"));
    write_generated_cursor(&cfg, &temp_path)?;

    winapi::apply_cursor_file(&temp_path, all_roles)?;
    println!(
        "Cursor applied (style: {:?}, size: {}x{}, format: .{ext}).",
        cfg.style, cfg.size, cfg.size
    );

    if persist {
        println!(
            "Persist mode: cursor will remain active after exit.\n\
             Run `cursor-rs restore` anytime to revert to the default Windows cursor."
        );
    } else {
        wait_and_restore()?;
        let _ = fs::remove_file(&temp_path);
    }

    Ok(())
}

fn cmd_generate(args: &[String]) -> Result<(), String> {
    let (cfg, _, _, output) = parse_gen_options(args)?;
    let ext = if cfg.animated { "ani" } else { "cur" };
    let path = output.unwrap_or_else(|| PathBuf::from(format!("cursor.{ext}")));

    write_generated_cursor(&cfg, &path)?;
    println!(
        "Generated cursor file: {} ({}x{}, .{ext})",
        path.display(),
        cfg.size,
        cfg.size
    );
    Ok(())
}

fn cmd_apply(args: &[String]) -> Result<(), String> {
    let mut file_path: Option<PathBuf> = None;
    let mut persist = false;
    let mut all_roles = false;

    for arg in args {
        match arg.as_str() {
            "--persist" => persist = true,
            "--all" => all_roles = true,
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            s if s.starts_with('-') => return Err(format!("Unknown flag '{s}'")),
            s => {
                if file_path.is_none() {
                    file_path = Some(PathBuf::from(s));
                } else {
                    return Err(format!("Unexpected argument '{s}'"));
                }
            }
        }
    }

    let path = file_path.ok_or("Specify a .cur or .ani file: cursor-rs apply <file>")?;
    winapi::apply_cursor_file(&path, all_roles)?;
    println!("Applied cursor from file: {}", path.display());

    if persist {
        println!("Run `cursor-rs restore` anytime to revert to the default Windows cursor.");
    } else {
        wait_and_restore()?;
    }

    Ok(())
}

fn write_generated_cursor(cfg: &GenConfig, path: &Path) -> Result<(), String> {
    let bytes = if cfg.animated {
        let frames = render_animation(cfg.style, cfg.size, cfg.color, cfg.frames);
        encode_ani(&frames, cfg.jiffies)
    } else {
        let frame = render_frame(cfg.style, cfg.size, cfg.color, 0.0);
        encode_cur(&frame)
    };

    fs::write(path, bytes)
        .map_err(|e| format!("Failed to write file '{}': {e}", path.display()))
}

fn wait_and_restore() -> Result<(), String> {
    winapi::install_ctrlc_restore_handler();
    print!("Press Enter (or Ctrl+C) to restore the default Windows cursor... ");
    let _ = io::stdout().flush();

    let mut line = String::new();
    let _ = io::stdin().read_line(&mut line);

    winapi::restore_system_cursors()?;
    println!("Default system cursor restored.");
    Ok(())
}

fn parse_gen_options(args: &[String]) -> Result<(GenConfig, bool, bool, Option<PathBuf>), String> {
    let mut cfg = GenConfig::default();
    let mut persist = false;
    let mut all_roles = false;
    let mut output: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--style" | "-s" => {
                i += 1;
                let val = args.get(i).ok_or("Expected a value after --style")?;
                cfg.style = CursorStyle::parse(val)?;
            }
            "--color" | "-c" => {
                i += 1;
                let val = args.get(i).ok_or("Expected a value after --color")?;
                cfg.color = Rgb::from_hex(val)?;
            }
            "--size" => {
                i += 1;
                let val = args.get(i).ok_or("Expected a value after --size")?;
                let size: u32 = val
                    .parse()
                    .map_err(|_| format!("Invalid size '{val}'"))?;
                if !(16..=128).contains(&size) {
                    return Err("Size must be between 16 and 128 pixels".into());
                }
                cfg.size = size;
            }
            "--animated" | "-a" => cfg.animated = true,
            "--frames" => {
                i += 1;
                let val = args.get(i).ok_or("Expected a value after --frames")?;
                let frames: usize = val
                    .parse()
                    .map_err(|_| format!("Invalid frame count '{val}'"))?;
                if !(2..=120).contains(&frames) {
                    return Err("Frame count must be between 2 and 120".into());
                }
                cfg.frames = frames;
                cfg.animated = true;
            }
            "--jiffies" => {
                i += 1;
                let val = args.get(i).ok_or("Expected a value after --jiffies")?;
                let jiffies: u32 = val
                    .parse()
                    .map_err(|_| format!("Invalid jiffies value '{val}'"))?;
                if !(1..=60).contains(&jiffies) {
                    return Err("jiffies must be between 1 and 60 (1 jiffy = 1/60 sec)".into());
                }
                cfg.jiffies = jiffies;
            }
            "--out" | "-o" => {
                i += 1;
                let val = args.get(i).ok_or("Expected a path after --out")?;
                output = Some(PathBuf::from(val));
            }
            "--persist" => persist = true,
            "--all" => all_roles = true,
            other => return Err(format!("Unknown argument '{other}'")),
        }
        i += 1;
    }

    Ok((cfg, persist, all_roles, output))
}

fn print_help() {
    println!(
        "\
cursor-rs — procedural Windows cursor (.cur / .ani) generator and system cursor applier

COMMANDS:
  gui                   Launch the Cursor Studio GUI (default when run with no arguments)
  set [OPTIONS]         Generate and apply a cursor (restores on Enter/Ctrl+C unless --persist)
  generate [OPTIONS]    Save a generated cursor to a .cur or .ani file
  apply <FILE> [FLAGS]  Apply an existing .cur or .ani file via WinAPI
  restore               Immediately restore the default Windows system cursor

GENERATION OPTIONS:
  -s, --style <STYLE>   fluent | modern | neon | katana | crosshair | ring | diamond | orb (default: modern)
  -c, --color <#RRGGBB> Accent color in HEX (default: #00E5FF)
      --size <PX>       Cursor size from 16 to 128 (default: 48)
  -a, --animated        Generate an animated .ani cursor
      --frames <N>      Animation frame count (2..120, default: 24)
      --jiffies <N>     Frame duration in 1/60s ticks (default: 3)
  -o, --out <PATH>      Output file path for `generate`

APPLY FLAGS (set / apply):
      --persist         Keep the cursor active after exiting
      --all             Replace all standard cursor roles (not only the normal pointer)

EXAMPLES:
  cursor-rs set --style neon --color #FF2E93 --animated
  cursor-rs generate --style ring --color #00FF88 --animated --out ring.ani
  cursor-rs apply ring.ani --persist
  cursor-rs restore"
    );
}
