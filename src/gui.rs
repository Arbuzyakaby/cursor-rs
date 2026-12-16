//! Windows 11 Fluent Design GUI for Cursor Studio (`eframe`/`egui`).

use std::collections::HashSet;
use std::env;
use std::fs;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use eframe::egui::{
    self, Align, Align2, Color32, ColorImage, CornerRadius, FontId, Key, Layout, Margin,
    Modifiers, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions,
    Ui, Vec2, pos2, vec2,
};

use crate::format::{encode_ani, encode_cur};
use crate::render::{
    AnimMode, CursorStyle, RenderParams, Rgb, hotspot_for, render_animation_with_params,
    render_frame_with_params,
};
use crate::theme::{
    self, FluentPalette, fluent_accent_button, fluent_badge, fluent_card, fluent_nav_item,
    fluent_pill_button, fluent_secondary_button, fluent_toggle, section_title,
};
use crate::winapi::{self, CursorRole};

const WINDOW_TITLE: &str = "Cursor Studio";

const COLOR_SWATCHES: &[(&str, [f32; 3])] = &[
    ("Win11 Blue", [0.38, 0.80, 1.0]),
    ("Cyber Cyan", [0.0, 0.90, 1.0]),
    ("Neon Rose", [1.0, 0.18, 0.58]),
    ("Electric Violet", [0.66, 0.33, 0.97]),
    ("Matrix Lime", [0.0, 0.95, 0.53]),
    ("Solar Gold", [1.0, 0.78, 0.15]),
    ("Sunset Coral", [1.0, 0.42, 0.28]),
    ("Crimson", [0.96, 0.22, 0.28]),
    ("Ice Mint", [0.45, 1.0, 0.86]),
    ("Pure White", [1.0, 1.0, 1.0]),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NavTab {
    Studio,
    Presets,
    Roles,
    Export,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PreviewBg {
    Dark,
    Light,
    Checkerboard,
    Win11Bloom,
}

impl PreviewBg {
    fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
            Self::Checkerboard => "Grid",
            Self::Win11Bloom => "Bloom",
        }
    }
}

#[derive(Clone)]
struct CursorPreset {
    name: String,
    tag: &'static str,
    params: RenderParams,
    size: u32,
    animated: bool,
    jiffies: u32,
}

fn builtin_presets() -> Vec<CursorPreset> {
    vec![
        CursorPreset {
            name: "Win11 Bloom".into(),
            tag: "Fluent",
            params: RenderParams {
                style: CursorStyle::Fluent,
                primary: Rgb::new(0.38, 0.80, 1.0),
                secondary: Rgb::new(0.54, 0.36, 0.96),
                use_gradient: true,
                glow: 1.0,
                border_scale: 1.0,
                shadow: 1.0,
                rotation_deg: 0.0,
                anim_mode: AnimMode::Wave,
            },
            size: 48,
            animated: true,
            jiffies: 3,
        },
        CursorPreset {
            name: "Cyber Cyan".into(),
            tag: "Neon",
            params: RenderParams {
                style: CursorStyle::Neon,
                primary: Rgb::new(0.0, 0.90, 1.0),
                secondary: Rgb::new(0.0, 0.55, 1.0),
                use_gradient: true,
                glow: 1.05,
                border_scale: 1.0,
                shadow: 1.0,
                rotation_deg: 0.0,
                anim_mode: AnimMode::Pulse,
            },
            size: 48,
            animated: true,
            jiffies: 3,
        },
        CursorPreset {
            name: "RGB Prism".into(),
            tag: "Chroma",
            params: RenderParams {
                style: CursorStyle::Fluent,
                primary: Rgb::new(0.0, 0.90, 1.0),
                secondary: Rgb::new(1.0, 0.20, 0.70),
                use_gradient: false,
                glow: 1.1,
                border_scale: 1.0,
                shadow: 0.9,
                rotation_deg: 0.0,
                anim_mode: AnimMode::Rainbow,
            },
            size: 48,
            animated: true,
            jiffies: 2,
        },
        CursorPreset {
            name: "Void Katana".into(),
            tag: "Sci-Fi",
            params: RenderParams {
                style: CursorStyle::Katana,
                primary: Rgb::new(0.68, 0.35, 1.0),
                secondary: Rgb::new(0.0, 0.92, 1.0),
                use_gradient: true,
                glow: 1.15,
                border_scale: 1.0,
                shadow: 1.0,
                rotation_deg: 0.0,
                anim_mode: AnimMode::Wave,
            },
            size: 48,
            animated: true,
            jiffies: 3,
        },
        CursorPreset {
            name: "Neon Rose".into(),
            tag: "Synthwave",
            params: RenderParams {
                style: CursorStyle::Neon,
                primary: Rgb::new(1.0, 0.18, 0.58),
                secondary: Rgb::new(0.66, 0.33, 0.97),
                use_gradient: true,
                glow: 1.1,
                border_scale: 1.0,
                shadow: 1.0,
                rotation_deg: 0.0,
                anim_mode: AnimMode::Pulse,
            },
            size: 48,
            animated: true,
            jiffies: 3,
        },
        CursorPreset {
            name: "Crimson Blade".into(),
            tag: "Gaming",
            params: RenderParams {
                style: CursorStyle::Katana,
                primary: Rgb::new(1.0, 0.20, 0.28),
                secondary: Rgb::new(1.0, 0.58, 0.12),
                use_gradient: true,
                glow: 1.1,
                border_scale: 1.1,
                shadow: 1.0,
                rotation_deg: 0.0,
                anim_mode: AnimMode::Pulse,
            },
            size: 48,
            animated: true,
            jiffies: 3,
        },
        CursorPreset {
            name: "Matrix Sight".into(),
            tag: "Precision",
            params: RenderParams {
                style: CursorStyle::Crosshair,
                primary: Rgb::new(0.0, 0.96, 0.52),
                secondary: Rgb::new(0.45, 1.0, 0.85),
                use_gradient: false,
                glow: 1.0,
                border_scale: 1.0,
                shadow: 1.0,
                rotation_deg: 0.0,
                anim_mode: AnimMode::Pulse,
            },
            size: 48,
            animated: true,
            jiffies: 3,
        },
        CursorPreset {
            name: "Solar Orbit".into(),
            tag: "Minimal",
            params: RenderParams {
                style: CursorStyle::Ring,
                primary: Rgb::new(1.0, 0.78, 0.15),
                secondary: Rgb::new(1.0, 0.42, 0.20),
                use_gradient: true,
                glow: 1.1,
                border_scale: 1.0,
                shadow: 1.0,
                rotation_deg: 0.0,
                anim_mode: AnimMode::Pulse,
            },
            size: 48,
            animated: true,
            jiffies: 2,
        },
        CursorPreset {
            name: "Frost Diamond".into(),
            tag: "Reticle",
            params: RenderParams {
                style: CursorStyle::Diamond,
                primary: Rgb::new(0.42, 0.86, 1.0),
                secondary: Rgb::new(0.90, 0.96, 1.0),
                use_gradient: true,
                glow: 1.0,
                border_scale: 1.0,
                shadow: 1.0,
                rotation_deg: 0.0,
                anim_mode: AnimMode::Spin,
            },
            size: 48,
            animated: true,
            jiffies: 2,
        },
        CursorPreset {
            name: "Plasma Core".into(),
            tag: "Energy",
            params: RenderParams {
                style: CursorStyle::Orb,
                primary: Rgb::new(0.95, 0.25, 0.85),
                secondary: Rgb::new(0.15, 0.85, 1.0),
                use_gradient: true,
                glow: 1.15,
                border_scale: 1.0,
                shadow: 1.0,
                rotation_deg: 0.0,
                anim_mode: AnimMode::Pulse,
            },
            size: 48,
            animated: true,
            jiffies: 2,
        },
        CursorPreset {
            name: "Stealth Matte".into(),
            tag: "Clean",
            params: RenderParams {
                style: CursorStyle::Modern,
                primary: Rgb::new(0.92, 0.94, 0.98),
                secondary: Rgb::new(0.65, 0.72, 0.82),
                use_gradient: true,
                glow: 0.0,
                border_scale: 1.0,
                shadow: 1.0,
                rotation_deg: 0.0,
                anim_mode: AnimMode::Pulse,
            },
            size: 48,
            animated: false,
            jiffies: 3,
        },
        CursorPreset {
            name: "Emerald Glass".into(),
            tag: "Fluent",
            params: RenderParams {
                style: CursorStyle::Fluent,
                primary: Rgb::new(0.08, 0.84, 0.56),
                secondary: Rgb::new(0.05, 0.58, 0.72),
                use_gradient: true,
                glow: 0.9,
                border_scale: 1.0,
                shadow: 1.0,
                rotation_deg: 0.0,
                anim_mode: AnimMode::Wave,
            },
            size: 48,
            animated: false,
            jiffies: 3,
        },
    ]
}

struct CursorApp {
    // Navigation & Appearance
    active_tab: NavTab,
    dark_mode: bool,
    sync_accent_with_cursor: bool,
    dwm_theme_applied: Option<bool>,

    // Cursor Design Parameters
    style: CursorStyle,
    primary_color: [f32; 3],
    secondary_color: [f32; 3],
    use_gradient: bool,
    glow: f32,
    border_scale: f32,
    shadow: f32,
    rotation_deg: f32,
    anim_mode: AnimMode,
    size: u32,
    animated: bool,
    frames: usize,
    jiffies: u32,
    hex_input: String,

    // Target Roles & Behavior
    selected_roles: HashSet<CursorRole>,
    restore_on_exit: bool,

    // Preview State
    preview_bg: PreviewBg,
    preview_zoom: f32,
    show_hotspot: bool,
    anim_playing: bool,
    scrub_frame: usize,
    preview_dirty: bool,
    preview_textures: Vec<TextureHandle>,
    anim_elapsed: f64,
    last_time: Option<f64>,

    // Cached Thumbnails (Style Gallery & Presets)
    style_thumbs: Vec<(CursorStyle, TextureHandle)>,
    presets: Vec<CursorPreset>,
    preset_thumbs: Vec<TextureHandle>,
    new_preset_name: String,

    // RNG state for Randomize
    rng_state: u64,

    // Status Toast
    status_text: String,
    status_is_error: bool,
}

impl Default for CursorApp {
    fn default() -> Self {
        let mut roles = HashSet::new();
        roles.insert(CursorRole::Normal);

        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x5EED_CAFE_1234);

        Self {
            active_tab: NavTab::Studio,
            dark_mode: true,
            sync_accent_with_cursor: true,
            dwm_theme_applied: None,

            style: CursorStyle::Fluent,
            primary_color: [0.38, 0.80, 1.0],
            secondary_color: [0.54, 0.36, 0.96],
            use_gradient: true,
            glow: 1.0,
            border_scale: 1.0,
            shadow: 1.0,
            rotation_deg: 0.0,
            anim_mode: AnimMode::Wave,
            size: 48,
            animated: true,
            frames: 24,
            jiffies: 3,
            hex_input: "#61CCFF".into(),

            selected_roles: roles,
            restore_on_exit: false,

            preview_bg: PreviewBg::Win11Bloom,
            preview_zoom: 2.5,
            show_hotspot: false,
            anim_playing: true,
            scrub_frame: 0,
            preview_dirty: true,
            preview_textures: Vec::new(),
            anim_elapsed: 0.0,
            last_time: None,

            style_thumbs: Vec::new(),
            presets: builtin_presets(),
            preset_thumbs: Vec::new(),
            new_preset_name: "My Custom Cursor".into(),

            rng_state: seed | 1,
            status_text: "Ready — design your cursor and press Apply (Ctrl+Enter).".into(),
            status_is_error: false,
        }
    }
}

impl CursorApp {
    fn render_params(&self) -> RenderParams {
        RenderParams {
            style: self.style,
            primary: Rgb::new(
                self.primary_color[0],
                self.primary_color[1],
                self.primary_color[2],
            ),
            secondary: Rgb::new(
                self.secondary_color[0],
                self.secondary_color[1],
                self.secondary_color[2],
            ),
            use_gradient: self.use_gradient,
            glow: self.glow,
            border_scale: self.border_scale,
            shadow: self.shadow,
            rotation_deg: self.rotation_deg,
            anim_mode: self.anim_mode,
        }
    }

    fn sync_hex_from_primary(&mut self) {
        self.hex_input = Rgb::new(
            self.primary_color[0],
            self.primary_color[1],
            self.primary_color[2],
        )
        .to_hex();
    }

    fn set_ok(&mut self, msg: impl Into<String>) {
        self.status_text = msg.into();
        self.status_is_error = false;
    }

    fn set_err(&mut self, msg: impl Into<String>) {
        self.status_text = msg.into();
        self.status_is_error = true;
    }

    fn next_rand_u64(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.rng_state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng_state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn next_rand_f32(&mut self) -> f32 {
        ((self.next_rand_u64() >> 40) as f32) / ((1u32 << 24) as f32)
    }

    fn randomize(&mut self) {
        let styles = CursorStyle::ALL;
        self.style = styles[(self.next_rand_u64() as usize) % styles.len()];

        let idx1 = (self.next_rand_u64() as usize) % COLOR_SWATCHES.len();
        let idx2 = (idx1 + 1 + ((self.next_rand_u64() as usize) % (COLOR_SWATCHES.len() - 1)))
            % COLOR_SWATCHES.len();
        self.primary_color = COLOR_SWATCHES[idx1].1;
        self.secondary_color = COLOR_SWATCHES[idx2].1;
        self.use_gradient = (self.next_rand_u64() % 3) != 0;
        self.glow = 0.7 + self.next_rand_f32() * 0.75;
        self.border_scale = 0.85 + self.next_rand_f32() * 0.45;
        self.shadow = 0.8 + self.next_rand_f32() * 0.2;
        self.rotation_deg = 0.0;
        let modes = AnimMode::ALL;
        self.anim_mode = modes[(self.next_rand_u64() as usize) % modes.len()];
        self.animated = true;
        self.sync_hex_from_primary();
        self.preview_dirty = true;
        self.set_ok(format!(
            "Generated random {} style!",
            self.style.display_name()
        ));
    }

    fn load_preset(&mut self, preset: &CursorPreset) {
        self.style = preset.params.style;
        self.primary_color = [
            preset.params.primary.r,
            preset.params.primary.g,
            preset.params.primary.b,
        ];
        self.secondary_color = [
            preset.params.secondary.r,
            preset.params.secondary.g,
            preset.params.secondary.b,
        ];
        self.use_gradient = preset.params.use_gradient;
        self.glow = preset.params.glow;
        self.border_scale = preset.params.border_scale;
        self.shadow = preset.params.shadow;
        self.rotation_deg = preset.params.rotation_deg;
        self.anim_mode = preset.params.anim_mode;
        self.size = preset.size;
        self.animated = preset.animated;
        self.jiffies = preset.jiffies;
        self.sync_hex_from_primary();
        self.preview_dirty = true;
        self.set_ok(format!("Loaded preset \"{}\".", preset.name));
    }

    fn save_current_as_preset(&mut self, ctx: &egui::Context) {
        let name = self.new_preset_name.trim();
        let final_name = if name.is_empty() {
            format!("Custom {}", self.presets.len() + 1)
        } else {
            name.to_owned()
        };

        let preset = CursorPreset {
            name: final_name.clone(),
            tag: "Custom",
            params: self.render_params(),
            size: self.size,
            animated: self.animated,
            jiffies: self.jiffies,
        };
        let thumb = build_thumb_texture(
            ctx,
            &format!("preset_thumb_{}", self.presets.len()),
            &preset.params,
            48,
        );
        self.presets.insert(0, preset);
        self.preset_thumbs.insert(0, thumb);
        self.set_ok(format!("Saved custom preset \"{final_name}\"."));
    }

    fn ensure_static_thumbnails(&mut self, ctx: &egui::Context) {
        if self.style_thumbs.is_empty() {
            let accent = Rgb::new(0.38, 0.80, 1.0);
            let sec = Rgb::new(0.58, 0.36, 0.96);
            self.style_thumbs = CursorStyle::ALL
                .iter()
                .map(|&st| {
                    let mut p = RenderParams::simple(st, accent);
                    p.secondary = sec;
                    p.use_gradient = true;
                    let tex =
                        build_thumb_texture(ctx, &format!("style_thumb_{}", st.cli_name()), &p, 44);
                    (st, tex)
                })
                .collect();
        }

        if self.preset_thumbs.len() != self.presets.len() {
            self.preset_thumbs = self
                .presets
                .iter()
                .enumerate()
                .map(|(i, pr)| {
                    build_thumb_texture(ctx, &format!("preset_thumb_{i}"), &pr.params, 48)
                })
                .collect();
        }
    }

    fn rebuild_preview(&mut self, ctx: &egui::Context) {
        let preview_size = 64;
        let params = self.render_params();
        let frames = if self.animated {
            render_animation_with_params(&params, preview_size, self.frames.clamp(4, 36))
        } else {
            vec![render_frame_with_params(&params, preview_size, 0.0)]
        };

        self.preview_textures = frames
            .into_iter()
            .enumerate()
            .map(|(idx, frame)| {
                let image = ColorImage::from_rgba_unmultiplied(
                    [frame.width as usize, frame.height as usize],
                    &frame.rgba,
                );
                ctx.load_texture(
                    format!("cursor_preview_{idx}"),
                    image,
                    TextureOptions::LINEAR,
                )
            })
            .collect();
        if !self.preview_textures.is_empty() {
            self.scrub_frame = self.scrub_frame.min(self.preview_textures.len() - 1);
        }
        self.preview_dirty = false;
    }

    fn encode_current_cursor(&self) -> Vec<u8> {
        let params = self.render_params();
        if self.animated {
            let frames = render_animation_with_params(&params, self.size, self.frames);
            encode_ani(&frames, self.jiffies)
        } else {
            let frame = render_frame_with_params(&params, self.size, 0.0);
            encode_cur(&frame)
        }
    }

    fn estimated_file_kb(&self) -> f32 {
        let w = self.size;
        let and_row = w.div_ceil(32) * 4;
        let cur_size = 22 + 40 + w * w * 4 + and_row * w;
        let total = if self.animated {
            68 + (cur_size + 8) * (self.frames as u32)
        } else {
            cur_size
        };
        total as f32 / 1024.0
    }

    fn active_roles_vec(&self) -> Vec<CursorRole> {
        CursorRole::ALL
            .iter()
            .copied()
            .filter(|r| self.selected_roles.contains(r))
            .collect()
    }

    fn apply_current(&mut self) {
        let roles = self.active_roles_vec();
        if roles.is_empty() {
            self.set_err("Select at least one cursor role in the Cursor Roles tab.");
            return;
        }

        let ext = if self.animated { "ani" } else { "cur" };
        let temp_path = env::temp_dir().join(format!("cursor_rs_studio_active.{ext}"));
        let bytes = self.encode_current_cursor();
        if let Err(e) = fs::write(&temp_path, bytes) {
            self.set_err(format!("Failed to write temporary cursor file: {e}"));
            return;
        }

        match winapi::apply_cursor_to_roles(&temp_path, &roles) {
            Ok(()) => self.set_ok(format!(
                "Applied {} ({}×{}, .{ext}) to {} role{}.",
                self.style.display_name(),
                self.size,
                self.size,
                roles.len(),
                if roles.len() == 1 { "" } else { "s" }
            )),
            Err(e) => self.set_err(e),
        }
    }

    fn restore_default(&mut self) {
        match winapi::restore_system_cursors() {
            Ok(()) => self.set_ok("Restored default Windows system cursors."),
            Err(e) => self.set_err(e),
        }
    }

    fn save_to_file(&mut self) {
        let ext = if self.animated { "ani" } else { "cur" };
        let default_name = format!("cursor_{}.{ext}", self.style.cli_name());
        let Some(path) = winapi::pick_save_cursor_path(self.animated, &default_name) else {
            return;
        };
        let bytes = self.encode_current_cursor();
        match fs::write(&path, bytes) {
            Ok(()) => self.set_ok(format!("Saved cursor to {}", path.display())),
            Err(e) => self.set_err(format!("Failed to save file: {e}")),
        }
    }

    fn export_windows_inf_pack(&mut self) {
        let ext = if self.animated { "ani" } else { "cur" };
        let default_name = format!("CursorStudio_{}.{ext}", self.style.cli_name());
        let Some(cursor_path) = winapi::pick_save_cursor_path(self.animated, &default_name) else {
            return;
        };
        let bytes = self.encode_current_cursor();
        if let Err(e) = fs::write(&cursor_path, bytes) {
            self.set_err(format!("Failed to write cursor file: {e}"));
            return;
        }

        let file_name = cursor_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("cursor.cur");
        let scheme_name = format!("Cursor Studio - {}", self.style.display_name());
        let inf_path = cursor_path.with_extension("inf");

        let inf_content = format!(
            "[Version]\r\n\
             signature=\"$CHICAGO$\"\r\n\r\n\
             [DefaultInstall]\r\n\
             CopyFiles = Scheme.Cur\r\n\
             AddReg    = Scheme.Reg\r\n\r\n\
             [DestinationDirs]\r\n\
             Scheme.Cur = 10,\"%CUR_DIR%\"\r\n\r\n\
             [Scheme.Reg]\r\n\
             HKCU,\"Control Panel\\Cursors\\Schemes\",\"%SCHEME_NAME%\",,\"%10%\\%CUR_DIR%\\%pointer%\"\r\n\r\n\
             [Scheme.Cur]\r\n\
             \"{file_name}\"\r\n\r\n\
             [Strings]\r\n\
             CUR_DIR     = \"Cursors\\CursorStudio\"\r\n\
             SCHEME_NAME = \"{scheme_name}\"\r\n\
             pointer     = \"{file_name}\"\r\n"
        );

        match fs::write(&inf_path, inf_content) {
            Ok(()) => self.set_ok(format!(
                "Exported cursor + Windows installer: {}",
                inf_path.display()
            )),
            Err(e) => self.set_err(format!("Saved cursor, but failed to write .inf: {e}")),
        }
    }

    fn open_and_apply_file(&mut self) {
        let Some(path) = winapi::pick_open_cursor_path() else {
            return;
        };
        let roles = self.active_roles_vec();
        match winapi::apply_cursor_to_roles(&path, &roles) {
            Ok(()) => self.set_ok(format!("Applied external file: {}", path.display())),
            Err(e) => self.set_err(e),
        }
    }

    fn cli_command_string(&self) -> String {
        let hex = Rgb::new(
            self.primary_color[0],
            self.primary_color[1],
            self.primary_color[2],
        )
        .to_hex();
        let mut cmd = format!(
            "cursor-rs set --style {} --color \"{hex}\" --size {}",
            self.style.cli_name(),
            self.size
        );
        if self.animated {
            cmd.push_str(&format!(
                " --animated --frames {} --jiffies {}",
                self.frames, self.jiffies
            ));
        }
        if self.selected_roles.len() > 1 {
            cmd.push_str(" --all");
        }
        cmd.push_str(" --persist");
        cmd
    }

    fn current_frame_index(&self) -> usize {
        if self.preview_textures.is_empty() {
            return 0;
        }
        if !self.animated {
            return 0;
        }
        if self.anim_playing {
            let frame_sec = (self.jiffies.max(1) as f64) / 60.0;
            ((self.anim_elapsed / frame_sec) as usize) % self.preview_textures.len()
        } else {
            self.scrub_frame.min(self.preview_textures.len() - 1)
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        let apply = ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::Enter));
        let restore = ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::R));
        let save = ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::S));
        let toggle_play = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Space));

        if apply {
            self.apply_current();
        }
        if restore {
            self.restore_default();
        }
        if save {
            self.save_to_file();
        }
        if toggle_play && self.animated {
            self.anim_playing = !self.anim_playing;
        }
    }

    fn render_sidebar(&mut self, ctx: &egui::Context, p: &FluentPalette) {
        egui::SidePanel::left("win11_nav_sidebar")
            .resizable(false)
            .exact_width(204.0)
            .frame(
                egui::Frame::NONE
                    .fill(p.sidebar_bg)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(Margin::symmetric(10, 14)),
            )
            .show(ctx, |ui| {
                // Brand header with live miniature cursor
                ui.horizontal(|ui| {
                    if let Some(tex) = self.preview_textures.get(self.current_frame_index()) {
                        egui::Frame::NONE
                            .fill(p.card_bg)
                            .stroke(Stroke::new(1.0_f32, p.border))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(4.0)
                            .show(ui, |ui| {
                                ui.add(
                                    egui::Image::new(tex).fit_to_exact_size(Vec2::splat(28.0)),
                                );
                            });
                    }
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(
                            RichText::new("Cursor Studio")
                                .size(15.5)
                                .strong()
                                .color(p.text_primary),
                        );
                        ui.label(
                            RichText::new("Win11 Fluent Edition")
                                .size(11.0)
                                .color(p.text_muted),
                        );
                    });
                });

                ui.add_space(16.0);

                if fluent_nav_item(ui, p, "◈", "Studio", self.active_tab == NavTab::Studio)
                    .clicked()
                {
                    self.active_tab = NavTab::Studio;
                }
                if fluent_nav_item(ui, p, "✦", "Presets", self.active_tab == NavTab::Presets)
                    .clicked()
                {
                    self.active_tab = NavTab::Presets;
                }
                let roles_label = format!("Cursor Roles ({})", self.selected_roles.len());
                if fluent_nav_item(
                    ui,
                    p,
                    "⊞",
                    &roles_label,
                    self.active_tab == NavTab::Roles,
                )
                .clicked()
                {
                    self.active_tab = NavTab::Roles;
                }
                if fluent_nav_item(
                    ui,
                    p,
                    "⤓",
                    "Export & CLI",
                    self.active_tab == NavTab::Export,
                )
                .clicked()
                {
                    self.active_tab = NavTab::Export;
                }

                // Bottom utility section
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;

                    if fluent_secondary_button(
                        ui,
                        p,
                        "✦  Surprise Me",
                        vec2(ui.available_width(), 32.0),
                    )
                    .on_hover_text("Generate a random harmonious cursor design")
                    .clicked()
                    {
                        self.randomize();
                    }

                    // Appearance mini-card
                    egui::Frame::NONE
                        .fill(p.card_bg_alt)
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 8.0;
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Dark Mode")
                                        .size(12.5)
                                        .color(p.text_secondary),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    fluent_toggle(ui, p, &mut self.dark_mode);
                                });
                            });
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Sync Accent")
                                        .size(12.5)
                                        .color(p.text_secondary),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    fluent_toggle(ui, p, &mut self.sync_accent_with_cursor);
                                });
                            });
                        });
                });
            });
    }

    fn render_bottom_bar(&mut self, ctx: &egui::Context, p: &FluentPalette) {
        egui::TopBottomPanel::bottom("win11_action_bar")
            .frame(
                egui::Frame::NONE
                    .fill(p.sidebar_bg)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(Margin::symmetric(16, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // Status indicator dot + message
                    let dot_col = if self.status_is_error {
                        p.danger
                    } else {
                        p.success
                    };
                    let (dot_rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
                    ui.painter()
                        .circle_filled(dot_rect.center(), 4.5, dot_col);

                    ui.label(
                        RichText::new(&self.status_text)
                            .size(12.5)
                            .color(if self.status_is_error {
                                p.danger
                            } else {
                                p.text_secondary
                            }),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;

                        if fluent_accent_button(ui, p, "Apply Cursor", vec2(138.0, 34.0))
                            .on_hover_text("Apply to selected Windows cursor roles (Ctrl+Enter)")
                            .clicked()
                        {
                            self.apply_current();
                        }

                        if fluent_secondary_button(ui, p, "Restore Default", vec2(124.0, 34.0))
                            .on_hover_text("Restore default Windows cursor scheme (Ctrl+R)")
                            .clicked()
                        {
                            self.restore_default();
                        }

                        if fluent_secondary_button(ui, p, "Save...", vec2(84.0, 34.0))
                            .on_hover_text("Save .cur or .ani file (Ctrl+S)")
                            .clicked()
                        {
                            self.save_to_file();
                        }
                    });
                });
            });
    }

    fn render_studio_page(&mut self, ui: &mut Ui, p: &FluentPalette) {
        // Page Header
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Cursor Studio")
                    .size(22.0)
                    .strong()
                    .color(p.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let fmt = if self.animated { ".ANI" } else { ".CUR" };
                fluent_badge(ui, p, fmt, true);
                fluent_badge(
                    ui,
                    p,
                    &format!("~{:.1} KB", self.estimated_file_kb()),
                    false,
                );
                let (hx, hy) = hotspot_for(self.style, self.size);
                fluent_badge(ui, p, &format!("Hotspot ({hx}, {hy})"), false);
            });
        });
        ui.add_space(8.0);

        // Two-column main workspace: Live Preview Stage (left) + Fluent Control Cards (right)
        let total_w = ui.available_width();
        let left_w = (total_w * 0.40).clamp(275.0, 330.0);

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;

            // LEFT COLUMN: Live Interactive Preview Stage
            ui.allocate_ui_with_layout(
                vec2(left_w, ui.available_height()),
                Layout::top_down(Align::LEFT),
                |ui| {
                    self.render_preview_column(ui, p, left_w);
                },
            );

            // RIGHT COLUMN: Scrollable Fluent Settings Cards
            ScrollArea::vertical()
                .id_salt("studio_controls_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 10.0;
                    self.render_style_card(ui, p);
                    self.render_color_card(ui, p);
                    self.render_effects_card(ui, p);
                    self.render_animation_card(ui, p);
                });
        });
    }

    fn render_preview_column(&mut self, ui: &mut Ui, p: &FluentPalette, col_w: f32) {
        fluent_card(ui, p, |ui| {
            ui.spacing_mut().item_spacing.y = 10.0;

            ui.horizontal(|ui| {
                section_title(ui, p, "Live Preview");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if fluent_pill_button(ui, p, "Hotspot", self.show_hotspot)
                        .on_hover_text("Show exact click hotspot pixel")
                        .clicked()
                    {
                        self.show_hotspot = !self.show_hotspot;
                    }
                });
            });

            // Interactive Preview Canvas
            let canvas_side = (col_w - 30.0).clamp(220.0, 290.0);
            let (rect, response) =
                ui.allocate_exact_size(vec2(canvas_side, canvas_side), Sense::hover());

            draw_preview_background(ui, rect, self.preview_bg, p);

            let frame_idx = self.current_frame_index();
            if let Some(tex) = self.preview_textures.get(frame_idx) {
                let hovered_pos = response.hover_pos();

                if let Some(pointer) = hovered_pos {
                    // Interactive 1:1 live cursor tracking inside the canvas!
                    let draw_size = self.size as f32;
                    let (hx, hy) = hotspot_for(self.style, self.size);
                    let cursor_rect = Rect::from_min_size(
                        pos2(pointer.x - hx as f32, pointer.y - hy as f32),
                        vec2(draw_size, draw_size),
                    );
                    ui.painter().with_clip_rect(rect).image(
                        tex.id(),
                        cursor_rect,
                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );

                    // Subtle "1:1 Live Test" pill
                    let badge_rect = Rect::from_min_size(
                        pos2(rect.left() + 8.0, rect.top() + 8.0),
                        vec2(84.0, 20.0),
                    );
                    ui.painter().rect_filled(
                        badge_rect,
                        CornerRadius::same(10),
                        Color32::from_rgba_unmultiplied(0, 0, 0, 150),
                    );
                    ui.painter().text(
                        badge_rect.center(),
                        Align2::CENTER_CENTER,
                        "1:1 Live Test",
                        FontId::proportional(11.0),
                        Color32::WHITE,
                    );
                } else {
                    // Centered zoomed inspection view
                    let draw_side = (64.0 * self.preview_zoom).min(canvas_side - 18.0);
                    let img_rect = Rect::from_center_size(rect.center(), vec2(draw_side, draw_side));
                    ui.painter().image(
                        tex.id(),
                        img_rect,
                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );

                    if self.show_hotspot {
                        let (hx, hy) = hotspot_for(self.style, self.size);
                        let u = hx as f32 / self.size as f32;
                        let v = hy as f32 / self.size as f32;
                        let hp = pos2(
                            img_rect.left() + u * img_rect.width(),
                            img_rect.top() + v * img_rect.height(),
                        );
                        let stroke = Stroke::new(1.2_f32, Color32::from_rgb(255, 70, 90));
                        ui.painter().line_segment(
                            [pos2(hp.x - 10.0, hp.y), pos2(hp.x + 10.0, hp.y)],
                            stroke,
                        );
                        ui.painter().line_segment(
                            [pos2(hp.x, hp.y - 10.0), pos2(hp.x, hp.y + 10.0)],
                            stroke,
                        );
                        ui.painter().circle_stroke(hp, 4.0, stroke);
                    }
                }
            }

            // Border around canvas
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(10),
                Stroke::new(1.0_f32, p.border_strong),
                StrokeKind::Inside,
            );

            ui.label(
                RichText::new("Hover canvas to test 1:1 actual size")
                    .size(11.5)
                    .color(p.text_muted),
            );

            // Background selector pills
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                for bg in [
                    PreviewBg::Win11Bloom,
                    PreviewBg::Dark,
                    PreviewBg::Light,
                    PreviewBg::Checkerboard,
                ] {
                    if fluent_pill_button(ui, p, bg.label(), self.preview_bg == bg).clicked() {
                        self.preview_bg = bg;
                    }
                }
            });

            // Zoom control
            ui.horizontal(|ui| {
                ui.label(RichText::new("Zoom").size(12.0).color(p.text_secondary));
                for (lbl, z) in [("1×", 1.0_f32), ("2×", 2.0), ("3×", 3.0)] {
                    if fluent_pill_button(ui, p, lbl, (self.preview_zoom - z).abs() < 0.2).clicked()
                    {
                        self.preview_zoom = z;
                    }
                }
            });

            // Playback controls when animated
            if self.animated && self.preview_textures.len() > 1 {
                ui.separator();
                let total_f = self.preview_textures.len();
                let fps = 60.0 / (self.jiffies.max(1) as f32);
                ui.horizontal(|ui| {
                    let play_lbl = if self.anim_playing { "❚❚" } else { "▶" };
                    if fluent_secondary_button(ui, p, play_lbl, vec2(32.0, 26.0))
                        .on_hover_text("Play / Pause animation (Space)")
                        .clicked()
                    {
                        if self.anim_playing {
                            self.scrub_frame = frame_idx;
                        }
                        self.anim_playing = !self.anim_playing;
                    }

                    let mut display_idx = frame_idx;
                    let slider = egui::Slider::new(&mut display_idx, 0..=(total_f - 1))
                        .show_value(false);
                    if ui.add(slider).changed() {
                        self.anim_playing = false;
                        self.scrub_frame = display_idx;
                    }

                    ui.label(
                        RichText::new(format!("{:02}/{:02} • {:.0}fps", frame_idx + 1, total_f, fps))
                            .size(11.0)
                            .color(p.text_secondary),
                    );
                });
            }
        });
    }

    fn render_style_card(&mut self, ui: &mut Ui, p: &FluentPalette) {
        fluent_card(ui, p, |ui| {
            section_title(ui, p, "Cursor Style");
            ui.add_space(6.0);

            let cols = 4;
            let gap = 8.0;
            let tile_w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32)
                .max(82.0);

            egui::Grid::new("style_gallery_grid")
                .spacing(vec2(gap, gap))
                .show(ui, |ui| {
                    for (idx, (st, tex)) in self.style_thumbs.iter().enumerate() {
                        let selected = self.style == *st;
                        let (rect, resp) =
                            ui.allocate_exact_size(vec2(tile_w, 68.0), Sense::click());

                        if ui.is_rect_visible(rect) {
                            let bg = if selected {
                                p.accent_subtle
                            } else if resp.hovered() {
                                p.control_hover
                            } else {
                                p.card_bg_alt
                            };
                            let stroke = if selected {
                                Stroke::new(1.5_f32, p.accent)
                            } else {
                                Stroke::new(1.0_f32, p.border)
                            };
                            ui.painter().rect(
                                rect,
                                CornerRadius::same(8),
                                bg,
                                stroke,
                                StrokeKind::Inside,
                            );

                            let img_rect = Rect::from_center_size(
                                pos2(rect.center().x, rect.top() + 24.0),
                                vec2(32.0, 32.0),
                            );
                            ui.painter().image(
                                tex.id(),
                                img_rect,
                                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                                Color32::WHITE,
                            );

                            ui.painter().text(
                                pos2(rect.center().x, rect.bottom() - 12.0),
                                Align2::CENTER_CENTER,
                                st.display_name(),
                                FontId::proportional(11.5),
                                if selected {
                                    p.text_primary
                                } else {
                                    p.text_secondary
                                },
                            );
                        }

                        if resp.on_hover_text(st.subtitle()).clicked() {
                            self.style = *st;
                            self.preview_dirty = true;
                        }

                        if (idx + 1) % cols == 0 {
                            ui.end_row();
                        }
                    }
                });
        });
    }

    fn render_color_card(&mut self, ui: &mut Ui, p: &FluentPalette) {
        fluent_card(ui, p, |ui| {
            ui.horizontal(|ui| {
                section_title(ui, p, "Color & Gradient");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if fluent_toggle(ui, p, &mut self.use_gradient).changed() {
                        self.preview_dirty = true;
                    }
                    ui.label(
                        RichText::new("Dual-Tone Gradient")
                            .size(12.0)
                            .color(p.text_secondary),
                    );
                });
            });

            ui.add_space(6.0);

            // Primary + HEX + Secondary
            ui.horizontal(|ui| {
                ui.label(RichText::new("Primary").size(12.5).color(p.text_secondary));
                if ui.color_edit_button_rgb(&mut self.primary_color).changed() {
                    self.sync_hex_from_primary();
                    self.preview_dirty = true;
                }

                let hex_edit = ui.add(
                    egui::TextEdit::singleline(&mut self.hex_input)
                        .desired_width(74.0)
                        .font(FontId::monospace(12.0)),
                );
                if hex_edit.changed() {
                    if let Ok(rgb) = Rgb::from_hex(self.hex_input.trim()) {
                        self.primary_color = [rgb.r, rgb.g, rgb.b];
                        self.preview_dirty = true;
                    }
                }

                if self.use_gradient {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("Secondary")
                            .size(12.5)
                            .color(p.text_secondary),
                    );
                    if ui.color_edit_button_rgb(&mut self.secondary_color).changed() {
                        self.preview_dirty = true;
                    }
                    if fluent_secondary_button(ui, p, "⇄", vec2(28.0, 24.0))
                        .on_hover_text("Swap primary and secondary colors")
                        .clicked()
                    {
                        std::mem::swap(&mut self.primary_color, &mut self.secondary_color);
                        self.sync_hex_from_primary();
                        self.preview_dirty = true;
                    }
                }
            });

            ui.add_space(6.0);

            // Swatches row
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for &(name, rgb) in COLOR_SWATCHES {
                    let c = Color32::from_rgb(
                        (rgb[0] * 255.0) as u8,
                        (rgb[1] * 255.0) as u8,
                        (rgb[2] * 255.0) as u8,
                    );
                    let is_active = (self.primary_color[0] - rgb[0]).abs() < 0.02
                        && (self.primary_color[1] - rgb[1]).abs() < 0.02
                        && (self.primary_color[2] - rgb[2]).abs() < 0.02;

                    let (rect, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
                    if ui.is_rect_visible(rect) {
                        ui.painter()
                            .circle_filled(rect.center(), 10.0, c);
                        if is_active {
                            ui.painter().circle_stroke(
                                rect.center(),
                                12.0,
                                Stroke::new(2.0_f32, p.text_primary),
                            );
                        } else if resp.hovered() {
                            ui.painter().circle_stroke(
                                rect.center(),
                                11.5,
                                Stroke::new(1.5_f32, p.border_strong),
                            );
                        }
                    }
                    if resp.on_hover_text(name).clicked() {
                        self.primary_color = rgb;
                        self.sync_hex_from_primary();
                        self.preview_dirty = true;
                    }
                }
            });
        });
    }

    fn render_effects_card(&mut self, ui: &mut Ui, p: &FluentPalette) {
        fluent_card(ui, p, |ui| {
            section_title(ui, p, "Geometry & Effects");
            ui.add_space(6.0);

            // Size row
            ui.horizontal(|ui| {
                ui.label(RichText::new("Size").size(12.5).color(p.text_secondary));
                for preset_sz in [32u32, 48, 64, 96] {
                    if fluent_pill_button(ui, p, &format!("{preset_sz}px"), self.size == preset_sz)
                        .clicked()
                    {
                        self.size = preset_sz;
                    }
                }
            });
            ui.add(egui::Slider::new(&mut self.size, 16..=128).suffix(" px"));

            ui.add_space(4.0);
            egui::Grid::new("effects_sliders_grid")
                .num_columns(2)
                .spacing(vec2(14.0, 6.0))
                .show(ui, |ui| {
                    ui.label(RichText::new("Glow Intensity").size(12.5).color(p.text_secondary));
                    if ui
                        .add(
                            egui::Slider::new(&mut self.glow, 0.0..=1.6)
                                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
                        )
                        .changed()
                    {
                        self.preview_dirty = true;
                    }
                    ui.end_row();

                    ui.label(RichText::new("Border Width").size(12.5).color(p.text_secondary));
                    if ui
                        .add(
                            egui::Slider::new(&mut self.border_scale, 0.5..=1.8)
                                .custom_formatter(|v, _| format!("{v:.2}×")),
                        )
                        .changed()
                    {
                        self.preview_dirty = true;
                    }
                    ui.end_row();

                    ui.label(RichText::new("Shadow Depth").size(12.5).color(p.text_secondary));
                    if ui
                        .add(
                            egui::Slider::new(&mut self.shadow, 0.0..=1.0)
                                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
                        )
                        .changed()
                    {
                        self.preview_dirty = true;
                    }
                    ui.end_row();

                    ui.label(RichText::new("Rotation / Tilt").size(12.5).color(p.text_secondary));
                    ui.horizontal(|ui| {
                        if ui
                            .add(egui::Slider::new(&mut self.rotation_deg, -45.0..=45.0).suffix("°"))
                            .changed()
                        {
                            self.preview_dirty = true;
                        }
                        if self.rotation_deg.abs() > 0.1
                            && fluent_secondary_button(ui, p, "0°", vec2(32.0, 22.0)).clicked()
                        {
                            self.rotation_deg = 0.0;
                            self.preview_dirty = true;
                        }
                    });
                    ui.end_row();
                });
        });
    }

    fn render_animation_card(&mut self, ui: &mut Ui, p: &FluentPalette) {
        fluent_card(ui, p, |ui| {
            ui.horizontal(|ui| {
                section_title(ui, p, "Animation Engine (.ani)");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if fluent_toggle(ui, p, &mut self.animated).changed() {
                        self.preview_dirty = true;
                    }
                });
            });

            if self.animated {
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for &mode in AnimMode::ALL {
                        if fluent_pill_button(ui, p, mode.label(), self.anim_mode == mode).clicked()
                        {
                            self.anim_mode = mode;
                            self.preview_dirty = true;
                        }
                    }
                });

                ui.add_space(6.0);
                egui::Grid::new("anim_sliders_grid")
                    .num_columns(2)
                    .spacing(vec2(14.0, 6.0))
                    .show(ui, |ui| {
                        ui.label(RichText::new("Frame Delay").size(12.5).color(p.text_secondary));
                        let fps = 60.0 / (self.jiffies.max(1) as f32);
                        ui.horizontal(|ui| {
                            ui.add(egui::Slider::new(&mut self.jiffies, 1..=12).suffix(" / 60s"));
                            ui.label(
                                RichText::new(format!("({fps:.0} FPS)"))
                                    .size(11.5)
                                    .color(p.text_muted),
                            );
                        });
                        ui.end_row();

                        ui.label(RichText::new("Frames").size(12.5).color(p.text_secondary));
                        if ui
                            .add(egui::Slider::new(&mut self.frames, 8..=36).suffix(" frames"))
                            .changed()
                        {
                            self.preview_dirty = true;
                        }
                        ui.end_row();
                    });
            }
        });
    }

    fn render_presets_page(&mut self, ui: &mut Ui, ctx: &egui::Context, p: &FluentPalette) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Preset Gallery")
                    .size(22.0)
                    .strong()
                    .color(p.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                fluent_badge(ui, p, &format!("{} Presets", self.presets.len()), true);
            });
        });
        ui.add_space(6.0);

        // Save current design as a custom preset bar
        fluent_card(ui, p, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Save current design:")
                        .size(13.0)
                        .color(p.text_secondary),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_preset_name)
                        .desired_width(210.0)
                        .hint_text("Preset name..."),
                );
                if fluent_accent_button(ui, p, "+ Save Preset", vec2(118.0, 28.0)).clicked() {
                    self.save_current_as_preset(ctx);
                }
            });
        });

        ui.add_space(10.0);

        let mut load_idx: Option<usize> = None;
        let mut apply_idx: Option<usize> = None;

        ScrollArea::vertical()
            .id_salt("presets_gallery_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let cols = 3;
                let gap = 10.0;
                let card_w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32)
                    .max(180.0);

                egui::Grid::new("presets_grid")
                    .spacing(vec2(gap, gap))
                    .show(ui, |ui| {
                        for (i, preset) in self.presets.iter().enumerate() {
                            egui::Frame::NONE
                                .fill(p.card_bg)
                                .stroke(Stroke::new(1.0_f32, p.border))
                                .corner_radius(CornerRadius::same(10))
                                .inner_margin(Margin::symmetric(12, 12))
                                .show(ui, |ui| {
                                    ui.set_width(card_w - 24.0);
                                    ui.horizontal(|ui| {
                                        if let Some(tex) = self.preset_thumbs.get(i) {
                                            egui::Frame::NONE
                                                .fill(Color32::from_rgb(20, 22, 30))
                                                .stroke(Stroke::new(1.0_f32, p.border))
                                                .corner_radius(CornerRadius::same(8))
                                                .inner_margin(6.0)
                                                .show(ui, |ui| {
                                                    ui.add(
                                                        egui::Image::new(tex)
                                                            .fit_to_exact_size(Vec2::splat(42.0)),
                                                    );
                                                });
                                        }
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 3.0;
                                            ui.label(
                                                RichText::new(&preset.name)
                                                    .size(13.5)
                                                    .strong()
                                                    .color(p.text_primary),
                                            );
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} • {}",
                                                    preset.tag,
                                                    if preset.animated { ".ani" } else { ".cur" }
                                                ))
                                                .size(11.5)
                                                .color(p.text_muted),
                                            );
                                        });
                                    });

                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        let half = (ui.available_width() - 6.0) * 0.5;
                                        if fluent_secondary_button(ui, p, "Customize", vec2(half, 28.0))
                                            .clicked()
                                        {
                                            load_idx = Some(i);
                                        }
                                        if fluent_accent_button(ui, p, "Apply", vec2(half, 28.0))
                                            .clicked()
                                        {
                                            apply_idx = Some(i);
                                        }
                                    });
                                });

                            if (i + 1) % cols == 0 {
                                ui.end_row();
                            }
                        }
                    });
            });

        if let Some(i) = load_idx {
            let pr = self.presets[i].clone();
            self.load_preset(&pr);
            self.active_tab = NavTab::Studio;
        }
        if let Some(i) = apply_idx {
            let pr = self.presets[i].clone();
            self.load_preset(&pr);
            self.apply_current();
        }
    }

    fn render_roles_page(&mut self, ui: &mut Ui, p: &FluentPalette) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Windows Cursor Roles")
                    .size(22.0)
                    .strong()
                    .color(p.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                fluent_badge(
                    ui,
                    p,
                    &format!("{} / {} Active", self.selected_roles.len(), CursorRole::ALL.len()),
                    true,
                );
            });
        });
        ui.label(
            RichText::new("Choose exactly which Windows system cursor pointers are replaced when you click Apply.")
                .size(12.5)
                .color(p.text_secondary),
        );
        ui.add_space(8.0);

        // Quick role selection bar
        fluent_card(ui, p, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Quick Select:").size(12.5).color(p.text_secondary));
                if fluent_secondary_button(ui, p, "Normal Only", vec2(106.0, 28.0)).clicked() {
                    self.selected_roles.clear();
                    self.selected_roles.insert(CursorRole::Normal);
                }
                if fluent_secondary_button(ui, p, "Pointer + Hand", vec2(118.0, 28.0)).clicked() {
                    self.selected_roles.clear();
                    self.selected_roles.insert(CursorRole::Normal);
                    self.selected_roles.insert(CursorRole::Hand);
                }
                if fluent_secondary_button(ui, p, "All 13 Roles", vec2(102.0, 28.0)).clicked() {
                    self.selected_roles = CursorRole::ALL.iter().copied().collect();
                }
                if fluent_secondary_button(ui, p, "Clear All", vec2(84.0, 28.0)).clicked() {
                    self.selected_roles.clear();
                }
            });
        });

        ui.add_space(10.0);

        ScrollArea::vertical()
            .id_salt("roles_list_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let col_w = ((ui.available_width() - 10.0) * 0.5).max(220.0);
                egui::Grid::new("roles_grid")
                    .num_columns(2)
                    .spacing(vec2(10.0, 8.0))
                    .show(ui, |ui| {
                        for (idx, &role) in CursorRole::ALL.iter().enumerate() {
                            let mut enabled = self.selected_roles.contains(&role);
                            egui::Frame::NONE
                                .fill(p.card_bg)
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    if enabled { p.accent } else { p.border },
                                ))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(Margin::symmetric(12, 9))
                                .show(ui, |ui| {
                                    ui.set_width(col_w - 24.0);
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.0;
                                            ui.label(
                                                RichText::new(role.label())
                                                    .size(13.0)
                                                    .strong()
                                                    .color(p.text_primary),
                                            );
                                            ui.label(
                                                RichText::new(role.code_name())
                                                    .size(11.0)
                                                    .monospace()
                                                    .color(p.text_muted),
                                            );
                                        });
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if fluent_toggle(ui, p, &mut enabled).changed() {
                                                    if enabled {
                                                        self.selected_roles.insert(role);
                                                    } else {
                                                        self.selected_roles.remove(&role);
                                                    }
                                                }
                                            },
                                        );
                                    });
                                });

                            if (idx + 1) % 2 == 0 {
                                ui.end_row();
                            }
                        }
                    });

                ui.add_space(10.0);
                fluent_card(ui, p, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Restore default Windows cursor on exit")
                                    .size(13.5)
                                    .strong()
                                    .color(p.text_primary),
                            );
                            ui.label(
                                RichText::new("Automatically calls SPI_SETCURSORS when Cursor Studio closes.")
                                    .size(11.5)
                                    .color(p.text_muted),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            fluent_toggle(ui, p, &mut self.restore_on_exit);
                        });
                    });
                });
            });
    }

    fn render_export_page(&mut self, ui: &mut Ui, ctx: &egui::Context, p: &FluentPalette) {
        ui.label(
            RichText::new("Export, Files & CLI")
                .size(22.0)
                .strong()
                .color(p.text_primary),
        );
        ui.add_space(8.0);

        ScrollArea::vertical()
            .id_salt("export_page_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 10.0;

                // Card 1: Export Files
                fluent_card(ui, p, |ui| {
                    section_title(ui, p, "Export Current Design");
                    ui.label(
                        RichText::new(
                            "Export your procedural cursor as a standalone Windows binary or with a right-click .inf installer.",
                        )
                        .size(12.5)
                        .color(p.text_secondary),
                    );
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        let ext = if self.animated { ".ani" } else { ".cur" };
                        if fluent_accent_button(
                            ui,
                            p,
                            &format!("Save Cursor ({ext})..."),
                            vec2(180.0, 34.0),
                        )
                        .clicked()
                        {
                            self.save_to_file();
                        }
                        if fluent_secondary_button(
                            ui,
                            p,
                            "Export + Windows .inf Installer...",
                            vec2(230.0, 34.0),
                        )
                        .clicked()
                        {
                            self.export_windows_inf_pack();
                        }
                    });
                });

                // Card 2: Load Custom File
                fluent_card(ui, p, |ui| {
                    section_title(ui, p, "Load External Cursor File");
                    ui.label(
                        RichText::new(
                            "Pick any existing .cur or .ani file from disk and apply it directly to your selected cursor roles.",
                        )
                        .size(12.5)
                        .color(p.text_secondary),
                    );
                    ui.add_space(8.0);
                    if fluent_secondary_button(
                        ui,
                        p,
                        "Browse & Apply .cur / .ani...",
                        vec2(210.0, 34.0),
                    )
                    .clicked()
                    {
                        self.open_and_apply_file();
                    }
                });

                // Card 3: CLI Command Generator
                fluent_card(ui, p, |ui| {
                    section_title(ui, p, "CLI Command");
                    ui.label(
                        RichText::new("Automate this cursor from PowerShell, batch scripts, or startup tasks:")
                            .size(12.5)
                            .color(p.text_secondary),
                    );
                    ui.add_space(6.0);
                    let cmd = self.cli_command_string();
                    egui::Frame::NONE
                        .fill(p.card_bg_alt)
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(&cmd)
                                        .monospace()
                                        .size(12.0)
                                        .color(p.accent),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if fluent_secondary_button(ui, p, "Copy", vec2(62.0, 24.0))
                                        .clicked()
                                    {
                                        ctx.copy_text(cmd.clone());
                                        self.set_ok("Copied CLI command to clipboard.");
                                    }
                                });
                            });
                        });
                });

                // Card 4: Keyboard Shortcuts
                fluent_card(ui, p, |ui| {
                    section_title(ui, p, "Keyboard Shortcuts");
                    ui.add_space(6.0);
                    egui::Grid::new("shortcuts_grid")
                        .num_columns(2)
                        .spacing(vec2(20.0, 6.0))
                        .show(ui, |ui| {
                            for (key, desc) in [
                                ("Ctrl + Enter", "Apply cursor to selected Windows roles"),
                                ("Ctrl + R", "Restore default Windows system cursor"),
                                ("Ctrl + S", "Save cursor to .cur or .ani file"),
                                ("Space", "Play / Pause animation preview"),
                            ] {
                                fluent_badge(ui, p, key, false);
                                ui.label(RichText::new(desc).size(12.5).color(p.text_secondary));
                                ui.end_row();
                            }
                        });
                });
            });
    }
}

impl eframe::App for CursorApp {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.restore_on_exit {
            let _ = winapi::restore_system_cursors();
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Sync native Windows 11 DWM titlebar dark/light mode when changed.
        if self.dwm_theme_applied != Some(self.dark_mode) {
            winapi::apply_win11_window_theme(WINDOW_TITLE, self.dark_mode);
            self.dwm_theme_applied = Some(self.dark_mode);
        }

        let palette = FluentPalette::build(
            self.dark_mode,
            if self.sync_accent_with_cursor {
                Some(self.primary_color)
            } else {
                None
            },
        );
        theme::apply_fluent_style(ctx, &palette);

        self.ensure_static_thumbnails(ctx);
        if self.preview_dirty {
            self.rebuild_preview(ctx);
        }
        self.handle_shortcuts(ctx);

        // Advance live animation timer.
        let now = ctx.input(|i| i.time);
        if let Some(prev) = self.last_time {
            if self.anim_playing {
                self.anim_elapsed += (now - prev).max(0.0);
            }
        }
        self.last_time = Some(now);

        if self.animated && self.anim_playing && self.preview_textures.len() > 1 {
            let frame_sec = (self.jiffies.max(1) as f64) / 60.0;
            ctx.request_repaint_after(Duration::from_secs_f64(frame_sec.min(0.05)));
        }

        self.render_sidebar(ctx, &palette);
        self.render_bottom_bar(ctx, &palette);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(palette.canvas_bg)
                    .inner_margin(Margin::symmetric(18, 16)),
            )
            .show(ctx, |ui| match self.active_tab {
                NavTab::Studio => self.render_studio_page(ui, &palette),
                NavTab::Presets => self.render_presets_page(ui, ctx, &palette),
                NavTab::Roles => self.render_roles_page(ui, &palette),
                NavTab::Export => self.render_export_page(ui, ctx, &palette),
            });
    }
}

fn build_thumb_texture(
    ctx: &egui::Context,
    name: &str,
    params: &RenderParams,
    size: u32,
) -> TextureHandle {
    let frame = render_frame_with_params(params, size, 0.2);
    let image = ColorImage::from_rgba_unmultiplied(
        [frame.width as usize, frame.height as usize],
        &frame.rgba,
    );
    ctx.load_texture(name, image, TextureOptions::LINEAR)
}

fn draw_preview_background(ui: &Ui, rect: Rect, bg: PreviewBg, p: &FluentPalette) {
    let painter = ui.painter();
    match bg {
        PreviewBg::Dark => {
            painter.rect_filled(rect, CornerRadius::same(10), Color32::from_rgb(18, 20, 26));
        }
        PreviewBg::Light => {
            painter.rect_filled(
                rect,
                CornerRadius::same(10),
                Color32::from_rgb(238, 241, 246),
            );
        }
        PreviewBg::Checkerboard => {
            painter.rect_filled(rect, CornerRadius::same(10), Color32::from_rgb(38, 40, 46));
            let clipped = painter.with_clip_rect(rect);
            let cell = 14.0;
            let c1 = if p.dark {
                Color32::from_rgb(36, 38, 44)
            } else {
                Color32::from_rgb(218, 222, 228)
            };
            let c2 = if p.dark {
                Color32::from_rgb(50, 52, 60)
            } else {
                Color32::from_rgb(242, 244, 248)
            };
            let cols = (rect.width() / cell).ceil() as i32;
            let rows = (rect.height() / cell).ceil() as i32;
            for r in 0..rows {
                for c in 0..cols {
                    let tile = Rect::from_min_size(
                        pos2(rect.left() + c as f32 * cell, rect.top() + r as f32 * cell),
                        vec2(cell, cell),
                    );
                    clipped.rect_filled(tile, CornerRadius::ZERO, if (r + c) % 2 == 0 { c1 } else { c2 });
                }
            }
        }
        PreviewBg::Win11Bloom => {
            // Windows 11 Bloom-inspired deep sapphire / violet soft backdrop.
            let base = if p.dark {
                Color32::from_rgb(13, 18, 34)
            } else {
                Color32::from_rgb(214, 232, 252)
            };
            painter.rect_filled(rect, CornerRadius::same(10), base);
            let clipped = painter.with_clip_rect(rect);
            let bloom1 = if p.dark {
                Color32::from_rgba_unmultiplied(0, 120, 212, 75)
            } else {
                Color32::from_rgba_unmultiplied(56, 152, 245, 70)
            };
            let bloom2 = if p.dark {
                Color32::from_rgba_unmultiplied(128, 72, 235, 60)
            } else {
                Color32::from_rgba_unmultiplied(136, 98, 240, 55)
            };
            clipped.circle_filled(
                pos2(rect.left() + rect.width() * 0.28, rect.top() + rect.height() * 0.72),
                rect.width() * 0.45,
                bloom1,
            );
            clipped.circle_filled(
                pos2(rect.left() + rect.width() * 0.74, rect.top() + rect.height() * 0.30),
                rect.width() * 0.38,
                bloom2,
            );
        }
    }
}

fn generate_app_icon() -> egui::IconData {
    let params = RenderParams {
        style: CursorStyle::Fluent,
        primary: Rgb::new(0.38, 0.80, 1.0),
        secondary: Rgb::new(0.54, 0.36, 0.96),
        use_gradient: true,
        glow: 1.1,
        border_scale: 1.1,
        shadow: 1.0,
        rotation_deg: 0.0,
        anim_mode: AnimMode::Pulse,
    };
    let frame = render_frame_with_params(&params, 48, 0.2);
    egui::IconData {
        rgba: frame.rgba,
        width: frame.width,
        height: frame.height,
    }
}

pub fn run_gui() -> Result<(), String> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 640.0])
            .with_min_inner_size([820.0, 560.0])
            .with_title(WINDOW_TITLE)
            .with_icon(generate_app_icon()),
        ..Default::default()
    };

    eframe::run_native(
        WINDOW_TITLE,
        options,
        Box::new(|cc| {
            theme::install_win11_fonts(&cc.egui_ctx);
            Ok(Box::new(CursorApp::default()))
        }),
    )
    .map_err(|e| format!("Failed to launch GUI: {e}"))
}
