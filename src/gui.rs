//! Interactive `eframe`/`egui` GUI for designing, previewing, saving, and applying Windows cursors.

use std::env;
use std::fs;
use std::time::Duration;

use eframe::egui::{
    self, Color32, ColorImage, CornerRadius, RichText, Stroke, TextureHandle, TextureOptions, Vec2,
};

use crate::format::{encode_ani, encode_cur};
use crate::render::{CursorStyle, Rgb, render_animation, render_frame};
use crate::winapi;

const COLOR_SWATCHES: &[(&str, [f32; 3])] = &[
    ("Циан", [0.0, 0.90, 1.0]),
    ("Неон", [1.0, 0.18, 0.58]),
    ("Лайм", [0.0, 1.0, 0.53]),
    ("Фиолет", [0.68, 0.35, 1.0]),
    ("Золото", [1.0, 0.78, 0.15]),
    ("Красный", [1.0, 0.24, 0.24]),
    ("Белый", [1.0, 1.0, 1.0]),
];

struct CursorApp {
    style: CursorStyle,
    color: [f32; 3],
    size: u32,
    animated: bool,
    frames: usize,
    jiffies: u32,
    all_roles: bool,
    restore_on_exit: bool,
    light_preview_bg: bool,

    // Preview cache
    preview_dirty: bool,
    preview_textures: Vec<TextureHandle>,
    anim_elapsed: f64,
    last_time: Option<f64>,

    // Status banner
    status_text: String,
    status_is_error: bool,
}

impl Default for CursorApp {
    fn default() -> Self {
        Self {
            style: CursorStyle::Neon,
            color: [0.0, 0.90, 1.0],
            size: 48,
            animated: true,
            frames: 24,
            jiffies: 3,
            all_roles: false,
            restore_on_exit: false,
            light_preview_bg: false,
            preview_dirty: true,
            preview_textures: Vec::new(),
            anim_elapsed: 0.0,
            last_time: None,
            status_text: "Готово. Выберите стиль и нажмите «Применить курсор».".into(),
            status_is_error: false,
        }
    }
}

impl CursorApp {
    fn rgb(&self) -> Rgb {
        Rgb {
            r: self.color[0],
            g: self.color[1],
            b: self.color[2],
        }
    }

    fn set_ok(&mut self, msg: impl Into<String>) {
        self.status_text = msg.into();
        self.status_is_error = false;
    }

    fn set_err(&mut self, msg: impl Into<String>) {
        self.status_text = msg.into();
        self.status_is_error = true;
    }

    fn rebuild_preview(&mut self, ctx: &egui::Context) {
        let preview_size = 64;
        let frames = if self.animated {
            render_animation(self.style, preview_size, self.rgb(), self.frames.min(24))
        } else {
            vec![render_frame(self.style, preview_size, self.rgb(), 0.0)]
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
        self.preview_dirty = false;
    }

    fn encode_current_cursor(&self) -> Vec<u8> {
        if self.animated {
            let frames = render_animation(self.style, self.size, self.rgb(), self.frames);
            encode_ani(&frames, self.jiffies)
        } else {
            let frame = render_frame(self.style, self.size, self.rgb(), 0.0);
            encode_cur(&frame)
        }
    }

    fn apply_current(&mut self) {
        let ext = if self.animated { "ani" } else { "cur" };
        let temp_path = env::temp_dir().join(format!("cursor_rs_gui_active.{ext}"));
        let bytes = self.encode_current_cursor();
        if let Err(e) = fs::write(&temp_path, bytes) {
            self.set_err(format!("Не удалось создать временный файл: {e}"));
            return;
        }
        match winapi::apply_cursor_file(&temp_path, self.all_roles) {
            Ok(()) => self.set_ok(format!(
                "Курсор применён ({}×{}, .{ext}{})!",
                self.size,
                self.size,
                if self.all_roles { ", все роли" } else { "" }
            )),
            Err(e) => self.set_err(e),
        }
    }

    fn restore_default(&mut self) {
        match winapi::restore_system_cursors() {
            Ok(()) => self.set_ok("Стандартный курсор Windows восстановлен."),
            Err(e) => self.set_err(e),
        }
    }

    fn save_to_file(&mut self) {
        let ext = if self.animated { "ani" } else { "cur" };
        let style_name = match self.style {
            CursorStyle::Modern => "modern",
            CursorStyle::Neon => "neon",
            CursorStyle::Crosshair => "crosshair",
            CursorStyle::Ring => "ring",
        };
        let default_name = format!("cursor_{style_name}.{ext}");
        let Some(path) = winapi::pick_save_cursor_path(self.animated, &default_name) else {
            return;
        };
        let bytes = self.encode_current_cursor();
        match fs::write(&path, bytes) {
            Ok(()) => self.set_ok(format!("Сохранено в: {}", path.display())),
            Err(e) => self.set_err(format!("Ошибка записи файла: {e}")),
        }
    }

    fn open_and_apply_file(&mut self) {
        let Some(path) = winapi::pick_open_cursor_path() else {
            return;
        };
        match winapi::apply_cursor_file(&path, self.all_roles) {
            Ok(()) => self.set_ok(format!("Применён файл: {}", path.display())),
            Err(e) => self.set_err(e),
        }
    }

    fn apply_preset(&mut self, style: CursorStyle, color: [f32; 3], size: u32, animated: bool) {
        self.style = style;
        self.color = color;
        self.size = size;
        self.animated = animated;
        self.preview_dirty = true;
    }
}

impl eframe::App for CursorApp {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.restore_on_exit {
            let _ = winapi::restore_system_cursors();
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.preview_dirty {
            self.rebuild_preview(ctx);
        }

        // Advance live animation timer.
        let now = ctx.input(|i| i.time);
        if let Some(prev) = self.last_time {
            self.anim_elapsed += (now - prev).max(0.0);
        }
        self.last_time = Some(now);

        if self.animated && self.preview_textures.len() > 1 {
            let frame_sec = (self.jiffies.max(1) as f64) / 60.0;
            ctx.request_repaint_after(Duration::from_secs_f64(frame_sec.min(0.05)));
        }

        // Pin action buttons and status bar to the bottom so they are always visible.
        egui::TopBottomPanel::bottom("actions_panel")
            .frame(
                egui::Frame::NONE
                    .fill(ctx.style().visuals.panel_fill)
                    .inner_margin(egui::Margin::symmetric(12, 10)),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                ui.separator();
                ui.add_space(2.0);

                ui.columns(2, |cols| {
                    let apply_btn = egui::Button::new(
                        RichText::new("Применить курсор")
                            .strong()
                            .size(16.0)
                            .color(Color32::from_rgb(10, 16, 24)),
                    )
                    .fill(Color32::from_rgb(0, 220, 245))
                    .min_size(Vec2::new(cols[0].available_width(), 42.0));

                    if cols[0].add(apply_btn).clicked() {
                        self.apply_current();
                    }

                    let restore_btn = egui::Button::new(
                        RichText::new("Вернуть стандартный")
                            .strong()
                            .size(15.0)
                            .color(Color32::WHITE),
                    )
                    .fill(Color32::from_rgb(70, 74, 86))
                    .min_size(Vec2::new(cols[1].available_width(), 42.0));

                    if cols[1].add(restore_btn).clicked() {
                        self.restore_default();
                    }
                });

                ui.columns(2, |cols| {
                    let save_btn = egui::Button::new("Сохранить в файл (.cur / .ani)...")
                        .min_size(Vec2::new(cols[0].available_width(), 32.0));
                    if cols[0].add(save_btn).clicked() {
                        self.save_to_file();
                    }

                    let open_btn = egui::Button::new("Загрузить свой .cur / .ani...")
                        .min_size(Vec2::new(cols[1].available_width(), 32.0));
                    if cols[1].add(open_btn).clicked() {
                        self.open_and_apply_file();
                    }
                });

                let status_color = if self.status_is_error {
                    Color32::from_rgb(255, 100, 100)
                } else {
                    Color32::from_rgb(120, 235, 160)
                };
                ui.label(
                    RichText::new(&self.status_text)
                        .color(status_color)
                        .size(13.0),
                );
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);

            // Header
            ui.horizontal(|ui| {
                ui.heading(RichText::new("Cursor Studio").strong().size(22.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new("Windows .cur / .ani")
                            .color(Color32::from_gray(150))
                            .size(12.0),
                    );
                });
            });
            ui.separator();

            // Quick 1-click presets
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Пресеты:").strong());
                if ui.button("Кибер-циан").clicked() {
                    self.apply_preset(CursorStyle::Neon, [0.0, 0.90, 1.0], 48, true);
                }
                if ui.button("Неон-розовый").clicked() {
                    self.apply_preset(CursorStyle::Modern, [1.0, 0.18, 0.58], 48, false);
                }
                if ui.button("Лайм-прицел").clicked() {
                    self.apply_preset(CursorStyle::Crosshair, [0.0, 1.0, 0.53], 48, true);
                }
                if ui.button("Золотое кольцо").clicked() {
                    self.apply_preset(CursorStyle::Ring, [1.0, 0.78, 0.15], 48, true);
                }
            });

            ui.add_space(2.0);

            // Main 2-column area: Preview on left, controls on right
            ui.columns(2, |cols| {
                // LEFT: Fixed-size Live Preview
                cols[0].vertical_centered(|ui| {
                    let bg_color = if self.light_preview_bg {
                        Color32::from_rgb(235, 238, 242)
                    } else {
                        Color32::from_rgb(20, 22, 30)
                    };

                    egui::Frame::NONE
                        .fill(bg_color)
                        .stroke(Stroke::new(1.0_f32, Color32::from_gray(70)))
                        .corner_radius(CornerRadius::same(12))
                        .inner_margin(16.0)
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::splat(168.0));
                            ui.set_max_size(Vec2::splat(168.0));
                            ui.vertical_centered(|ui| {
                                ui.add_space(16.0);
                                if !self.preview_textures.is_empty() {
                                    let frame_sec = (self.jiffies.max(1) as f64) / 60.0;
                                    let idx = if self.animated {
                                        ((self.anim_elapsed / frame_sec) as usize)
                                            % self.preview_textures.len()
                                    } else {
                                        0
                                    };
                                    let tex = &self.preview_textures[idx];
                                    ui.add(
                                        egui::Image::new(tex)
                                            .fit_to_exact_size(Vec2::splat(136.0)),
                                    );
                                }
                            });
                        });

                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let bg_label = if self.light_preview_bg {
                            "Фон: светлый"
                        } else {
                            "Фон: тёмный"
                        };
                        if ui.button(bg_label).clicked() {
                            self.light_preview_bg = !self.light_preview_bg;
                        }
                        let fmt = if self.animated { ".ani" } else { ".cur" };
                        ui.label(
                            RichText::new(format!("{}×{} px • {fmt}", self.size, self.size))
                                .color(Color32::from_gray(160)),
                        );
                    });
                });

                // RIGHT: Style, Color, Size, Animation
                cols[1].vertical(|ui| {
                    ui.label(RichText::new("Стиль курсора").strong());
                    ui.horizontal_wrapped(|ui| {
                        for (label, st) in [
                            ("Modern", CursorStyle::Modern),
                            ("Neon", CursorStyle::Neon),
                            ("Crosshair", CursorStyle::Crosshair),
                            ("Ring", CursorStyle::Ring),
                        ] {
                            if ui.selectable_label(self.style == st, label).clicked() {
                                self.style = st;
                                self.preview_dirty = true;
                            }
                        }
                    });

                    ui.add_space(4.0);
                    ui.label(RichText::new("Цвет").strong());
                    ui.horizontal_wrapped(|ui| {
                        if ui.color_edit_button_rgb(&mut self.color).changed() {
                            self.preview_dirty = true;
                        }
                        for (name, rgb) in COLOR_SWATCHES {
                            let c = Color32::from_rgb(
                                (rgb[0] * 255.0) as u8,
                                (rgb[1] * 255.0) as u8,
                                (rgb[2] * 255.0) as u8,
                            );
                            let btn = egui::Button::new(" ")
                                .fill(c)
                                .min_size(Vec2::new(22.0, 22.0));
                            if ui.add(btn).on_hover_text(*name).clicked() {
                                self.color = *rgb;
                                self.preview_dirty = true;
                            }
                        }
                    });

                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Размер:").strong());
                        for preset_sz in [32u32, 48, 64] {
                            if ui
                                .selectable_label(self.size == preset_sz, format!("{preset_sz}"))
                                .clicked()
                            {
                                self.size = preset_sz;
                            }
                        }
                    });
                    ui.add(egui::Slider::new(&mut self.size, 16..=128).suffix(" px"));

                    ui.add_space(4.0);
                    if ui
                        .checkbox(&mut self.animated, "Анимация (.ani)")
                        .changed()
                    {
                        self.preview_dirty = true;
                    }

                    if self.animated {
                        ui.horizontal(|ui| {
                            ui.label("Задержка кадра:");
                            ui.add(egui::Slider::new(&mut self.jiffies, 1..=12).suffix(" / 60с"));
                        });
                    }

                    ui.checkbox(&mut self.all_roles, "Заменить все роли курсора");
                    ui.checkbox(
                        &mut self.restore_on_exit,
                        "Вернуть стандартный при закрытии",
                    );
                });
            });
        });
    }
}

pub fn run_gui() -> Result<(), String> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([560.0, 500.0])
            .with_min_inner_size([500.0, 460.0])
            .with_title("Cursor Studio — Редактор курсора Windows"),
        ..Default::default()
    };

    eframe::run_native(
        "Cursor Studio",
        options,
        Box::new(|_cc| Ok(Box::new(CursorApp::default()))),
    )
    .map_err(|e| format!("Не удалось запустить GUI: {e}"))
}
