//! Windows 11 Fluent Design palette, Segoe UI font loader, and custom egui widgets.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin,
    Rect, Response, RichText, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};

/// Complete Windows 11 Fluent Design color token set.
#[derive(Debug, Clone, Copy)]
pub struct FluentPalette {
    pub dark: bool,
    pub canvas_bg: Color32,
    pub sidebar_bg: Color32,
    pub card_bg: Color32,
    pub card_bg_alt: Color32,
    pub control_bg: Color32,
    pub control_hover: Color32,
    pub control_active: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_subtle: Color32,
    pub accent_text: Color32,
    pub success: Color32,
    pub danger: Color32,
}

impl FluentPalette {
    pub fn build(dark: bool, custom_accent: Option<[f32; 3]>) -> Self {
        let base_accent = if let Some([r, g, b]) = custom_accent {
            let mut c = Color32::from_rgb(
                (r.clamp(0.0, 1.0) * 255.0) as u8,
                (g.clamp(0.0, 1.0) * 255.0) as u8,
                (b.clamp(0.0, 1.0) * 255.0) as u8,
            );
            // Keep accent readable against dark/light surfaces.
            let lum = luminance(c);
            if dark && lum < 0.22 {
                c = blend(c, Color32::WHITE, 0.35);
            } else if !dark && lum > 0.72 {
                c = blend(c, Color32::from_rgb(15, 25, 45), 0.38);
            }
            c
        } else if dark {
            Color32::from_rgb(96, 205, 255) // Win11 Dark Accent Blue (#60CDFF)
        } else {
            Color32::from_rgb(0, 103, 192) // Win11 Light Accent Blue (#0067C0)
        };

        let accent_hover = if dark {
            blend(base_accent, Color32::WHITE, 0.12)
        } else {
            blend(base_accent, Color32::BLACK, 0.10)
        };
        let accent_text = if luminance(base_accent) > 0.45 {
            Color32::from_rgb(12, 16, 22)
        } else {
            Color32::WHITE
        };
        let accent_subtle = Color32::from_rgba_unmultiplied(
            base_accent.r(),
            base_accent.g(),
            base_accent.b(),
            if dark { 34 } else { 26 },
        );

        if dark {
            Self {
                dark: true,
                canvas_bg: Color32::from_rgb(28, 28, 28),      // #1C1C1C Mica base
                sidebar_bg: Color32::from_rgb(32, 32, 32),     // #202020 Nav pane
                card_bg: Color32::from_rgb(43, 43, 43),        // #2B2B2B Layer fill
                card_bg_alt: Color32::from_rgb(38, 38, 38),    // #262626 Recessed
                control_bg: Color32::from_rgb(53, 53, 53),     // #353535 Control fill
                control_hover: Color32::from_rgb(62, 62, 62),  // #3E3E3E Hover
                control_active: Color32::from_rgb(47, 47, 47), // #2F2F2F Pressed
                border: Color32::from_rgba_unmultiplied(255, 255, 255, 18),
                border_strong: Color32::from_rgba_unmultiplied(255, 255, 255, 34),
                text_primary: Color32::from_rgb(245, 245, 245),
                text_secondary: Color32::from_rgb(176, 176, 176),
                text_muted: Color32::from_rgb(128, 128, 128),
                accent: base_accent,
                accent_hover,
                accent_subtle,
                accent_text,
                success: Color32::from_rgb(108, 203, 95), // Win11 SystemFillColorSuccess
                danger: Color32::from_rgb(255, 153, 164), // Win11 SystemFillColorCritical
            }
        } else {
            Self {
                dark: false,
                canvas_bg: Color32::from_rgb(243, 243, 243),   // #F3F3F3 Mica light
                sidebar_bg: Color32::from_rgb(238, 238, 238),  // #EEEEEE Nav pane
                card_bg: Color32::from_rgb(255, 255, 255),     // #FFFFFF Card
                card_bg_alt: Color32::from_rgb(249, 249, 249), // #F9F9F9 Recessed
                control_bg: Color32::from_rgb(252, 252, 252),  // #FCFCFC Control
                control_hover: Color32::from_rgb(245, 245, 245),
                control_active: Color32::from_rgb(237, 237, 237),
                border: Color32::from_rgba_unmultiplied(0, 0, 0, 18),
                border_strong: Color32::from_rgba_unmultiplied(0, 0, 0, 36),
                text_primary: Color32::from_rgb(26, 26, 26),
                text_secondary: Color32::from_rgb(92, 92, 92),
                text_muted: Color32::from_rgb(130, 130, 130),
                accent: base_accent,
                accent_hover,
                accent_subtle,
                accent_text,
                success: Color32::from_rgb(15, 123, 15),
                danger: Color32::from_rgb(196, 43, 28),
            }
        }
    }
}

pub fn luminance(c: Color32) -> f32 {
    (0.2126 * c.r() as f32 + 0.7152 * c.g() as f32 + 0.0722 * c.b() as f32) / 255.0
}

pub fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t).round() as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t).round() as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t).round() as u8,
    )
}

/// Loads native Windows 11 Segoe UI fonts into egui for authentic typography & Cyrillic support.
pub fn install_win11_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let ui_candidates = [
        r"C:\Windows\Fonts\SegUIVar.ttf",
        r"C:\Windows\Fonts\segoeui.ttf",
    ];
    for path in ui_candidates {
        if Path::new(path).exists() {
            if let Ok(bytes) = fs::read(path) {
                fonts
                    .font_data
                    .insert("segoe_ui".into(), Arc::new(FontData::from_owned(bytes)));
                fonts
                    .families
                    .entry(FontFamily::Proportional)
                    .or_default()
                    .insert(0, "segoe_ui".into());
                break;
            }
        }
    }

    let mono_candidates = [
        r"C:\Windows\Fonts\CascadiaMono.ttf",
        r"C:\Windows\Fonts\consola.ttf",
    ];
    for path in mono_candidates {
        if Path::new(path).exists() {
            if let Ok(bytes) = fs::read(path) {
                fonts
                    .font_data
                    .insert("win11_mono".into(), Arc::new(FontData::from_owned(bytes)));
                fonts
                    .families
                    .entry(FontFamily::Monospace)
                    .or_default()
                    .insert(0, "win11_mono".into());
                break;
            }
        }
    }

    ctx.set_fonts(fonts);
}

/// Applies Windows 11 Fluent Design visuals globally to the egui context.
pub fn apply_fluent_style(ctx: &egui::Context, p: &FluentPalette) {
    let mut style = (*ctx.style()).clone();
    let mut visuals = if p.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    visuals.panel_fill = p.canvas_bg;
    visuals.window_fill = p.card_bg;
    visuals.faint_bg_color = p.card_bg_alt;
    visuals.extreme_bg_color = p.card_bg_alt;
    visuals.code_bg_color = p.card_bg_alt;
    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.menu_corner_radius = CornerRadius::same(8);
    visuals.window_stroke = Stroke::new(1.0_f32, p.border_strong);
    visuals.override_text_color = Some(p.text_primary);

    visuals.selection.bg_fill = p.accent_subtle;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.accent);

    visuals.widgets.noninteractive.bg_fill = p.card_bg;
    visuals.widgets.noninteractive.weak_bg_fill = p.card_bg_alt;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);

    visuals.widgets.inactive.bg_fill = p.control_bg;
    visuals.widgets.inactive.weak_bg_fill = p.control_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

    visuals.widgets.hovered.bg_fill = p.control_hover;
    visuals.widgets.hovered.weak_bg_fill = p.control_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);
    visuals.widgets.hovered.expansion = 0.0;

    visuals.widgets.active.bg_fill = p.control_active;
    visuals.widgets.active.weak_bg_fill = p.control_active;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);
    visuals.widgets.active.expansion = 0.0;

    visuals.slider_trailing_fill = true;

    style.visuals = visuals;
    style.spacing.item_spacing = vec2(8.0, 8.0);
    style.spacing.button_padding = vec2(12.0, 6.0);
    style.spacing.slider_width = 170.0;
    style.spacing.interact_size = vec2(40.0, 28.0);
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.bar_inner_margin = 4.0;

    ctx.set_style(style);
}

/// Elevated Windows 11 Settings-style card container.
pub fn fluent_card<R>(
    ui: &mut Ui,
    p: &FluentPalette,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    egui::Frame::NONE
        .fill(p.card_bg)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(14, 12))
        .show(ui, add_contents)
}

/// Compact section header inside a Fluent card.
pub fn section_title(ui: &mut Ui, p: &FluentPalette, title: &str) {
    ui.label(
        RichText::new(title)
            .size(13.5)
            .strong()
            .color(p.text_primary),
    );
}

/// Iconic Windows 11 pill toggle switch with smooth animated knob.
pub fn fluent_toggle(ui: &mut Ui, p: &FluentPalette, on: &mut bool) -> Response {
    let desired_size = vec2(42.0, 22.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }

    if ui.is_rect_visible(rect) {
        let how_on = ui.ctx().animate_bool_responsive(response.id, *on);
        let radius = rect.height() * 0.5;
        let bg_off = if response.hovered() {
            p.control_hover
        } else {
            p.card_bg_alt
        };
        let bg_on = if response.hovered() {
            p.accent_hover
        } else {
            p.accent
        };
        let fill = blend(bg_off, bg_on, how_on);
        let stroke = if *on {
            Stroke::NONE
        } else {
            Stroke::new(1.0_f32, p.border_strong)
        };

        ui.painter()
            .rect(rect, CornerRadius::same(radius as u8), fill, stroke, StrokeKind::Inside);

        let knob_r = if response.hovered() { 7.2 } else { 6.4 };
        let knob_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
        let knob_color = if *on {
            p.accent_text
        } else if p.dark {
            Color32::from_rgb(208, 208, 208)
        } else {
            Color32::from_rgb(90, 90, 90)
        };
        ui.painter()
            .circle_filled(pos2(knob_x, rect.center().y), knob_r, knob_color);
    }

    response
}

/// Windows 11 NavigationView sidebar item with left 3px rounded accent pill indicator.
pub fn fluent_nav_item(
    ui: &mut Ui,
    p: &FluentPalette,
    glyph: &str,
    label: &str,
    selected: bool,
) -> Response {
    let desired = vec2(ui.available_width(), 38.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

    if ui.is_rect_visible(rect) {
        let bg = if selected {
            if p.dark {
                Color32::from_rgba_unmultiplied(255, 255, 255, 16)
            } else {
                Color32::from_rgba_unmultiplied(0, 0, 0, 12)
            }
        } else if response.hovered() {
            if p.dark {
                Color32::from_rgba_unmultiplied(255, 255, 255, 10)
            } else {
                Color32::from_rgba_unmultiplied(0, 0, 0, 8)
            }
        } else {
            Color32::TRANSPARENT
        };

        ui.painter()
            .rect_filled(rect, CornerRadius::same(6), bg);

        // Signature Windows 11 active indicator pill on the left edge.
        if selected {
            let pill = Rect::from_min_size(
                pos2(rect.left() + 3.0, rect.center().y - 9.0),
                vec2(3.2, 18.0),
            );
            ui.painter()
                .rect_filled(pill, CornerRadius::same(2), p.accent);
        }

        let text_col = if selected {
            p.text_primary
        } else {
            p.text_secondary
        };

        ui.painter().text(
            pos2(rect.left() + 20.0, rect.center().y),
            Align2::CENTER_CENTER,
            glyph,
            FontId::proportional(14.0),
            if selected { p.accent } else { text_col },
        );

        ui.painter().text(
            pos2(rect.left() + 38.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(13.5),
            text_col,
        );
    }

    response
}

/// Primary Windows 11 Accent button.
pub fn fluent_accent_button(
    ui: &mut Ui,
    p: &FluentPalette,
    label: &str,
    min_size: Vec2,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(min_size, Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if response.is_pointer_button_down_on() {
            blend(p.accent, Color32::BLACK, 0.12)
        } else if response.hovered() {
            p.accent_hover
        } else {
            p.accent
        };
        ui.painter()
            .rect_filled(rect, CornerRadius::same(6), fill);
        // Subtle top Fluent highlight line.
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(6),
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 36)),
            StrokeKind::Inside,
        );
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(14.0),
            p.accent_text,
        );
    }
    response
}

/// Secondary Windows 11 button with subtle surface border.
pub fn fluent_secondary_button(
    ui: &mut Ui,
    p: &FluentPalette,
    label: &str,
    min_size: Vec2,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(min_size, Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if response.is_pointer_button_down_on() {
            p.control_active
        } else if response.hovered() {
            p.control_hover
        } else {
            p.control_bg
        };
        let border = if response.hovered() {
            p.border_strong
        } else {
            p.border
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(6),
            fill,
            Stroke::new(1.0_f32, border),
            StrokeKind::Inside,
        );
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(13.5),
            p.text_primary,
        );
    }
    response
}

/// Segmented pill button for compact option bars.
pub fn fluent_pill_button(
    ui: &mut Ui,
    p: &FluentPalette,
    label: &str,
    selected: bool,
) -> Response {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::proportional(12.5),
        if selected { p.accent_text } else { p.text_primary },
    );
    let size = vec2((galley.size().x + 20.0).max(44.0), 27.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let (fill, stroke, text_col) = if selected {
            (p.accent, Stroke::NONE, p.accent_text)
        } else if response.hovered() {
            (p.control_hover, Stroke::new(1.0_f32, p.border_strong), p.text_primary)
        } else {
            (p.control_bg, Stroke::new(1.0_f32, p.border), p.text_secondary)
        };
        ui.painter()
            .rect(rect, CornerRadius::same(13), fill, stroke, StrokeKind::Inside);
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(12.5),
            text_col,
        );
    }
    response
}

/// Small metadata badge pill.
pub fn fluent_badge(ui: &mut Ui, p: &FluentPalette, text: &str, accent: bool) {
    let bg = if accent { p.accent_subtle } else { p.card_bg_alt };
    let fg = if accent { p.accent } else { p.text_secondary };
    let stroke = if accent {
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 80))
    } else {
        Stroke::new(1.0_f32, p.border)
    };
    egui::Frame::NONE
        .fill(bg)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.5).color(fg));
        });
}
