#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod format;
mod gui;
mod render;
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
            eprintln!("Ошибка: {msg}");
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
            println!("Системный курсор Windows успешно восстановлен.");
            Ok(())
        }
        other => Err(format!(
            "Неизвестная команда '{other}'. Запустите `cursor-rs --help` для справки."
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
        "Курсор применён (стиль: {:?}, размер: {}x{}, формат: .{ext}).",
        cfg.style, cfg.size, cfg.size
    );

    if persist {
        println!(
            "Режим --persist: курсор останется активным после выхода.\n\
             Чтобы вернуть стандартный курсор, выполните: cursor-rs restore"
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
        "Сгенерирован файл курсора: {} ({}x{}, .{ext})",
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
            s if s.starts_with('-') => return Err(format!("Неизвестный флаг '{s}'")),
            s => {
                if file_path.is_none() {
                    file_path = Some(PathBuf::from(s));
                } else {
                    return Err(format!("Лишний аргумент '{s}'"));
                }
            }
        }
    }

    let path = file_path.ok_or("Укажите путь к файлу .cur или .ani: cursor-rs apply <файл>")?;
    winapi::apply_cursor_file(&path, all_roles)?;
    println!("Применён курсор из файла: {}", path.display());

    if persist {
        println!("Чтобы вернуть стандартный курсор, выполните: cursor-rs restore");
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
        .map_err(|e| format!("Не удалось записать файл '{}': {e}", path.display()))
}

fn wait_and_restore() -> Result<(), String> {
    winapi::install_ctrlc_restore_handler();
    print!("Нажмите Enter (или Ctrl+C), чтобы вернуть стандартный курсор Windows... ");
    let _ = io::stdout().flush();

    let mut line = String::new();
    let _ = io::stdin().read_line(&mut line);

    winapi::restore_system_cursors()?;
    println!("Стандартный курсор восстановлен.");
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
                let val = args.get(i).ok_or("Ожидалось значение после --style")?;
                cfg.style = CursorStyle::parse(val)?;
            }
            "--color" | "-c" => {
                i += 1;
                let val = args.get(i).ok_or("Ожидалось значение после --color")?;
                cfg.color = Rgb::from_hex(val)?;
            }
            "--size" => {
                i += 1;
                let val = args.get(i).ok_or("Ожидалось значение после --size")?;
                let size: u32 = val
                    .parse()
                    .map_err(|_| format!("Неверный размер '{val}'"))?;
                if !(16..=128).contains(&size) {
                    return Err("Размер должен быть от 16 до 128 пикселей".into());
                }
                cfg.size = size;
            }
            "--animated" | "-a" => cfg.animated = true,
            "--frames" => {
                i += 1;
                let val = args.get(i).ok_or("Ожидалось значение после --frames")?;
                let frames: usize = val
                    .parse()
                    .map_err(|_| format!("Неверное число кадров '{val}'"))?;
                if !(2..=120).contains(&frames) {
                    return Err("Количество кадров должно быть от 2 до 120".into());
                }
                cfg.frames = frames;
                cfg.animated = true;
            }
            "--jiffies" => {
                i += 1;
                let val = args.get(i).ok_or("Ожидалось значение после --jiffies")?;
                let jiffies: u32 = val
                    .parse()
                    .map_err(|_| format!("Неверное значение jiffies '{val}'"))?;
                if !(1..=60).contains(&jiffies) {
                    return Err("jiffies должно быть от 1 до 60 (1 jiffy = 1/60 сек)".into());
                }
                cfg.jiffies = jiffies;
            }
            "--out" | "-o" => {
                i += 1;
                let val = args.get(i).ok_or("Ожидался путь после --out")?;
                output = Some(PathBuf::from(val));
            }
            "--persist" => persist = true,
            "--all" => all_roles = true,
            other => return Err(format!("Неизвестный аргумент '{other}'")),
        }
        i += 1;
    }

    Ok((cfg, persist, all_roles, output))
}

fn print_help() {
    println!(
        "\
cursor-rs — процедурный генератор (.cur / .ani) и замена системного курсора Windows

КОМАНДЫ:
  set [ОПЦИИ]           Сгенерировать и сразу применить курсор (по Enter/Ctrl+C вернёт исходный)
  generate [ОПЦИИ]      Сохранить сгенерированный курсор в файл .cur или .ani
  apply <ФАЙЛ> [ФЛАГИ]  Применить существующий .cur или .ani файл через WinAPI
  restore               Мгновенно вернуть стандартный системный курсор Windows

ОПЦИИ ГЕНЕРАЦИИ:
  -s, --style <СТИЛЬ>   modern | neon | crosshair | ring (по умолчанию: modern)
  -c, --color <#RRGGBB> Акцентный цвет в HEX (по умолчанию: #00E5FF)
      --size <PX>       Размер курсора от 16 до 128 (по умолчанию: 48)
  -a, --animated        Создать анимированный .ani курсор
      --frames <N>      Число кадров анимации (2..120, по умолчанию: 24)
      --jiffies <N>     Длительность кадра в 1/60 сек (по умолчанию: 3)
  -o, --out <ПУТЬ>      Путь сохранения для команды generate

ФЛАГИ ПРИМЕНЕНИЯ (set / apply):
      --persist         Не восстанавливать курсор при выходе из программы
      --all             Заменить все стандартные роли курсора (а не только обычную стрелку)

ПРИМЕРЫ:
  cursor-rs set --style neon --color #FF2E93 --animated
  cursor-rs generate --style ring --color #00FF88 --animated --out ring.ani
  cursor-rs apply ring.ani --persist
  cursor-rs restore"
    );
}
