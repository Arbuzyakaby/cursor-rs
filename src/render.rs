//! Procedural supersampled RGBA cursor renderer with SDF shapes, gradients, glow, and animations.

use std::f32::consts::TAU;

use crate::format::CursorFrame;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CursorStyle {
    Modern,
    Neon,
    Fluent,
    Katana,
    Crosshair,
    Ring,
    Diamond,
    Orb,
}

impl CursorStyle {
    pub const ALL: &'static [CursorStyle] = &[
        CursorStyle::Fluent,
        CursorStyle::Modern,
        CursorStyle::Neon,
        CursorStyle::Katana,
        CursorStyle::Crosshair,
        CursorStyle::Ring,
        CursorStyle::Diamond,
        CursorStyle::Orb,
    ];

    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().as_str() {
            "modern" | "arrow" => Ok(Self::Modern),
            "neon" | "cyber" => Ok(Self::Neon),
            "fluent" | "win11" => Ok(Self::Fluent),
            "katana" | "blade" | "cyberblade" => Ok(Self::Katana),
            "crosshair" | "cross" => Ok(Self::Crosshair),
            "ring" | "circle" => Ok(Self::Ring),
            "diamond" | "reticle" => Ok(Self::Diamond),
            "orb" | "plasma" => Ok(Self::Orb),
            _ => Err(format!(
                "Unknown style '{s}'. Available styles: fluent, modern, neon, katana, crosshair, ring, diamond, orb"
            )),
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Modern => "Modern",
            Self::Neon => "Neon",
            Self::Fluent => "Win11 Fluent",
            Self::Katana => "Katana",
            Self::Crosshair => "Crosshair",
            Self::Ring => "Ring",
            Self::Diamond => "Diamond",
            Self::Orb => "Plasma Orb",
        }
    }

    pub fn cli_name(self) -> &'static str {
        match self {
            Self::Modern => "modern",
            Self::Neon => "neon",
            Self::Fluent => "fluent",
            Self::Katana => "katana",
            Self::Crosshair => "crosshair",
            Self::Ring => "ring",
            Self::Diamond => "diamond",
            Self::Orb => "orb",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::Modern => "High-contrast obsidian pointer",
            Self::Neon => "Cyberpunk halo arrowhead",
            Self::Fluent => "Soft-bevel Windows 11 glass",
            Self::Katana => "Split-blade sci-fi chevron",
            Self::Crosshair => "Tactical precision sight",
            Self::Ring => "Orbiting minimalist halo",
            Self::Diamond => "Rotating diamond reticle",
            Self::Orb => "Dual-ring plasma core",
        }
    }

    pub fn is_centered(self) -> bool {
        matches!(
            self,
            Self::Crosshair | Self::Ring | Self::Diamond | Self::Orb
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimMode {
    Pulse,
    Rainbow,
    Wave,
    Spin,
}

impl AnimMode {
    pub const ALL: &'static [AnimMode] = &[
        AnimMode::Pulse,
        AnimMode::Rainbow,
        AnimMode::Wave,
        AnimMode::Spin,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Pulse => "Pulse",
            Self::Rainbow => "RGB Chroma",
            Self::Wave => "Energy Wave",
            Self::Spin => "Orbit / Spin",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgb {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

impl Rgb {
    pub const fn new(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b }
    }

    pub fn from_hex(hex: &str) -> Result<Self, String> {
        let trimmed = hex.strip_prefix('#').unwrap_or(hex);
        if trimmed.len() != 6 {
            return Err(format!(
                "Invalid color format '{hex}'. Expected HEX like #00E5FF"
            ));
        }
        let r = u8::from_str_radix(&trimmed[0..2], 16)
            .map_err(|_| format!("Invalid HEX color '{hex}'"))?;
        let g = u8::from_str_radix(&trimmed[2..4], 16)
            .map_err(|_| format!("Invalid HEX color '{hex}'"))?;
        let b = u8::from_str_radix(&trimmed[4..6], 16)
            .map_err(|_| format!("Invalid HEX color '{hex}'"))?;
        Ok(Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
        })
    }

    pub fn to_hex(self) -> String {
        format!(
            "#{:02X}{:02X}{:02X}",
            (self.r.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.g.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.b.clamp(0.0, 1.0) * 255.0).round() as u8
        )
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            r: self.r + (other.r - self.r) * t,
            g: self.g + (other.g - self.g) * t,
            b: self.b + (other.b - self.b) * t,
        }
    }

    /// Shifts the hue of this RGB color by `shift` in `[0.0, 1.0]`.
    pub fn shift_hue(self, shift: f32) -> Self {
        let max = self.r.max(self.g).max(self.b);
        let min = self.r.min(self.g).min(self.b);
        let delta = max - min;

        let mut h = if delta < 1e-5 {
            0.0
        } else if (max - self.r).abs() < 1e-5 {
            ((self.g - self.b) / delta).rem_euclid(6.0) / 6.0
        } else if (max - self.g).abs() < 1e-5 {
            ((self.b - self.r) / delta + 2.0) / 6.0
        } else {
            ((self.r - self.g) / delta + 4.0) / 6.0
        };

        let s = if max < 1e-5 { 0.0 } else { delta / max };
        // Give pure white/gray a lively saturation in Rainbow mode.
        let s = if s < 0.15 { 0.85 } else { s };
        let v = max.max(0.85);
        h = (h + shift).rem_euclid(1.0);

        hsv_to_rgb(h, s, v)
    }
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Rgb {
    let h6 = h.rem_euclid(1.0) * 6.0;
    let i = h6.floor() as i32;
    let f = h6 - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    match i % 6 {
        0 => Rgb::new(v, t, p),
        1 => Rgb::new(q, v, p),
        2 => Rgb::new(p, v, t),
        3 => Rgb::new(p, q, v),
        4 => Rgb::new(t, p, v),
        _ => Rgb::new(v, p, q),
    }
}

/// Full procedural rendering parameters for Studio customization.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderParams {
    pub style: CursorStyle,
    pub primary: Rgb,
    pub secondary: Rgb,
    pub use_gradient: bool,
    pub glow: f32,
    pub border_scale: f32,
    pub shadow: f32,
    pub rotation_deg: f32,
    pub anim_mode: AnimMode,
}

impl RenderParams {
    pub fn simple(style: CursorStyle, accent: Rgb) -> Self {
        Self {
            style,
            primary: accent,
            secondary: accent,
            use_gradient: false,
            glow: 1.0,
            border_scale: 1.0,
            shadow: 1.0,
            rotation_deg: 0.0,
            anim_mode: AnimMode::Pulse,
        }
    }

    fn effective_accent(&self, u: f32, v: f32, phase: f32) -> Rgb {
        let base = if self.use_gradient {
            let t = ((u + v) * 0.65).clamp(0.0, 1.0);
            self.primary.lerp(self.secondary, t)
        } else {
            self.primary
        };

        match self.anim_mode {
            AnimMode::Rainbow => base.shift_hue(phase + (u + v) * 0.22),
            AnimMode::Wave => {
                let w = 0.5 + 0.5 * ((u * 6.0 + v * 6.0) - phase * TAU).sin();
                let target = if self.use_gradient {
                    self.secondary
                } else {
                    Rgb::new(1.0, 1.0, 1.0)
                };
                base.lerp(target, 0.35 * w)
            }
            AnimMode::Pulse | AnimMode::Spin => base,
        }
    }
}

/// Normalized tip coordinate `(u, v)` for arrow cursors (`Modern`, `Neon`, `Fluent`, `Katana`).
/// Leaves enough top/left margin (~5-7 px at 48 px) so outer glow and borders never clip.
const ARROW_TIP: f32 = 0.15;

/// Computes exact hotspot `(x, y)` in pixels for a given style and size.
pub fn hotspot_for(style: CursorStyle, size: u32) -> (u16, u16) {
    if style.is_centered() {
        ((size / 2) as u16, (size / 2) as u16)
    } else {
        let arrow_hotspot = (ARROW_TIP * size as f32).round().clamp(0.0, (size - 1) as f32) as u16;
        (arrow_hotspot, arrow_hotspot)
    }
}

/// Renders a single static cursor frame (`phase` in `0.0..1.0`) using default effect parameters.
pub fn render_frame(style: CursorStyle, size: u32, accent: Rgb, phase: f32) -> CursorFrame {
    render_frame_with_params(&RenderParams::simple(style, accent), size, phase)
}

/// Renders a looping sequence of frames for an animated `.ani` cursor using default effect parameters.
pub fn render_animation(
    style: CursorStyle,
    size: u32,
    accent: Rgb,
    frame_count: usize,
) -> Vec<CursorFrame> {
    render_animation_with_params(&RenderParams::simple(style, accent), size, frame_count)
}

/// Renders a single cursor frame with full `RenderParams` (gradients, glow, border, shadow, rotation, anim mode).
pub fn render_frame_with_params(params: &RenderParams, size: u32, phase: f32) -> CursorFrame {
    let (hotspot_x, hotspot_y) = hotspot_for(params.style, size);
    let pivot = if params.style.is_centered() {
        (0.5_f32, 0.5_f32)
    } else {
        (ARROW_TIP, ARROW_TIP)
    };

    let spin_extra = if params.anim_mode == AnimMode::Spin && params.style.is_centered() {
        phase * 360.0
    } else {
        0.0
    };
    let total_angle = (params.rotation_deg + spin_extra).to_radians();
    let (sin_a, cos_a) = (-total_angle).sin_cos();
    let do_rotate = total_angle.abs() > 1e-4;

    let mut rgba = vec![0u8; (size * size * 4) as usize];
    // 4x4 supersampling for crisp anti-aliased edges.
    const SS: u32 = 4;
    let inv_ss = 1.0 / (SS * SS) as f32;

    for py in 0..size {
        for px in 0..size {
            let mut acc_r = 0.0f32;
            let mut acc_g = 0.0f32;
            let mut acc_b = 0.0f32;
            let mut acc_a = 0.0f32;

            for sy in 0..SS {
                for sx in 0..SS {
                    let raw_u = (px as f32 + (sx as f32 + 0.5) / SS as f32) / size as f32;
                    let raw_v = (py as f32 + (sy as f32 + 0.5) / SS as f32) / size as f32;

                    let (u, v) = if do_rotate {
                        let dx = raw_u - pivot.0;
                        let dy = raw_v - pivot.1;
                        (
                            pivot.0 + dx * cos_a - dy * sin_a,
                            pivot.1 + dx * sin_a + dy * cos_a,
                        )
                    } else {
                        (raw_u, raw_v)
                    };

                    let [r, g, b, a] = sample_pixel(params, u, v, phase);
                    acc_r += r * a;
                    acc_g += g * a;
                    acc_b += b * a;
                    acc_a += a;
                }
            }

            let out_a = (acc_a * inv_ss).clamp(0.0, 1.0);
            let (out_r, out_g, out_b) = if out_a > 1e-5 {
                (
                    (acc_r * inv_ss / out_a).clamp(0.0, 1.0),
                    (acc_g * inv_ss / out_a).clamp(0.0, 1.0),
                    (acc_b * inv_ss / out_a).clamp(0.0, 1.0),
                )
            } else {
                (0.0, 0.0, 0.0)
            };

            let idx = ((py * size + px) * 4) as usize;
            rgba[idx] = (out_r * 255.0).round() as u8;
            rgba[idx + 1] = (out_g * 255.0).round() as u8;
            rgba[idx + 2] = (out_b * 255.0).round() as u8;
            rgba[idx + 3] = (out_a * 255.0).round() as u8;
        }
    }

    CursorFrame::new(size, size, hotspot_x, hotspot_y, rgba)
}

/// Renders a looping animation sequence with full `RenderParams`.
pub fn render_animation_with_params(
    params: &RenderParams,
    size: u32,
    frame_count: usize,
) -> Vec<CursorFrame> {
    let count = frame_count.max(1);
    (0..count)
        .map(|i| {
            let phase = i as f32 / count as f32;
            render_frame_with_params(params, size, phase)
        })
        .collect()
}

fn sample_pixel(params: &RenderParams, u: f32, v: f32, phase: f32) -> [f32; 4] {
    let accent = params.effective_accent(u, v, phase);
    match params.style {
        CursorStyle::Modern => sample_modern_arrow(u, v, accent, phase, params),
        CursorStyle::Neon => sample_neon_arrow(u, v, accent, phase, params),
        CursorStyle::Fluent => sample_fluent_arrow(u, v, accent, phase, params),
        CursorStyle::Katana => sample_katana(u, v, accent, phase, params),
        CursorStyle::Crosshair => sample_crosshair(u, v, accent, phase, params),
        CursorStyle::Ring => sample_ring(u, v, accent, phase, params),
        CursorStyle::Diamond => sample_diamond(u, v, accent, phase, params),
        CursorStyle::Orb => sample_orb(u, v, accent, phase, params),
    }
}

fn sample_modern_arrow(
    u: f32,
    v: f32,
    accent: Rgb,
    phase: f32,
    params: &RenderParams,
) -> [f32; 4] {
    const POLY: &[(f32, f32)] = &[
        (ARROW_TIP, ARROW_TIP),
        (ARROW_TIP, 0.806),
        (0.330, 0.650),
        (0.453, 0.888),
        (0.560, 0.839),
        (0.437, 0.601),
        (0.667, 0.585),
    ];

    let d = sd_polygon(u, v, POLY);
    let pulse = 0.85 + 0.15 * (phase * TAU).sin();

    let d_shadow = sd_polygon(u - 0.03, v - 0.035, POLY);
    let shadow_alpha = if d_shadow < 0.07 && params.shadow > 0.01 {
        ((0.07 - d_shadow.max(0.0)) / 0.07).powi(2) * 0.42 * params.shadow
    } else {
        0.0
    };

    let border_width = 0.034 * params.border_scale;
    if d <= 0.0 {
        if d > -border_width {
            let c = accent.lerp(Rgb::new(1.0, 1.0, 1.0), 0.25 * pulse);
            [c.r, c.g, c.b, 1.0]
        } else {
            let grad = (1.0 - (u * 0.5 + v * 0.7)).clamp(0.0, 1.0);
            let dark = Rgb::new(0.09, 0.10, 0.14);
            let sheen = dark.lerp(accent, 0.18 * grad * pulse);
            [sheen.r, sheen.g, sheen.b, 1.0]
        }
    } else if params.glow > 1.01 && d < 0.09 {
        let g = (1.0 - d / 0.09).powi(2) * 0.45 * (params.glow - 1.0).min(1.0);
        [accent.r, accent.g, accent.b, g.max(shadow_alpha)]
    } else if shadow_alpha > 0.0 {
        [0.0, 0.0, 0.0, shadow_alpha]
    } else {
        [0.0, 0.0, 0.0, 0.0]
    }
}

fn sample_neon_arrow(
    u: f32,
    v: f32,
    accent: Rgb,
    phase: f32,
    params: &RenderParams,
) -> [f32; 4] {
    const POLY: &[(f32, f32)] = &[
        (ARROW_TIP, ARROW_TIP),
        (0.320, 0.839),
        (0.469, 0.587),
        (0.755, 0.486),
    ];

    let d = sd_polygon(u, v, POLY);
    let pulse = 0.5 + 0.5 * (phase * TAU).sin();
    let wave = 0.5 + 0.5 * ((u + v) * 8.0 - phase * TAU).sin();

    // Keep outer glow bounded inside [0, 1]^2 at default glow=1.0 so edges never clip.
    let glow_radius = (0.11 + 0.03 * pulse) * params.glow.clamp(0.0, 1.15);
    let rim_width = 0.045 * params.border_scale;
    if d <= 0.0 {
        let rim = (-d / rim_width.max(0.01)).clamp(0.0, 1.0);
        let core = Rgb::new(0.06, 0.07, 0.11);
        let bright = accent.lerp(Rgb::new(1.0, 1.0, 1.0), 0.45 + 0.25 * wave);
        let col = bright.lerp(core, rim.powf(0.65));
        [col.r, col.g, col.b, 1.0]
    } else if glow_radius > 0.001 && d < glow_radius {
        let falloff = (1.0 - d / glow_radius).powi(2);
        let glow_alpha = (falloff * (0.65 + 0.25 * pulse) * params.glow.min(1.6)).clamp(0.0, 1.0);
        [accent.r, accent.g, accent.b, glow_alpha]
    } else {
        [0.0, 0.0, 0.0, 0.0]
    }
}

/// Windows 11 Fluent rounded soft-bevel cursor with glossy glass sheen.
fn sample_fluent_arrow(
    u: f32,
    v: f32,
    accent: Rgb,
    phase: f32,
    params: &RenderParams,
) -> [f32; 4] {
    // Slightly inset polygon rounded outward by `round_r` so tip stays at `(ARROW_TIP, ARROW_TIP)`.
    const ROUND_R: f32 = 0.022;
    const POLY: &[(f32, f32)] = &[
        (ARROW_TIP + 0.018, ARROW_TIP + 0.024),
        (ARROW_TIP + 0.018, 0.775),
        (0.335, 0.628),
        (0.452, 0.858),
        (0.534, 0.820),
        (0.418, 0.592),
        (0.642, 0.575),
    ];

    let d = sd_polygon(u, v, POLY) - ROUND_R;
    let pulse = 0.5 + 0.5 * (phase * TAU).sin();

    // Soft elevated Win11 drop shadow.
    let d_shadow = sd_polygon(u - 0.025, v - 0.038, POLY) - ROUND_R;
    let shadow_alpha = if d_shadow < 0.085 && params.shadow > 0.01 {
        ((0.085 - d_shadow.max(0.0)) / 0.085).powi(2) * 0.36 * params.shadow
    } else {
        0.0
    };

    let border_w = 0.028 * params.border_scale;
    if d <= 0.0 {
        if d > -border_w {
            // Luminous frosted rim (top-left brighter for Fluent lighting).
            let rim_light = (1.0 - (u + v) * 0.55).clamp(0.0, 1.0);
            let col = accent.lerp(Rgb::new(1.0, 1.0, 1.0), 0.45 + 0.35 * rim_light);
            [col.r, col.g, col.b, 1.0]
        } else {
            // Smooth Win11 Acrylic/Fluent gradient fill with subtle specular wave.
            let diag = ((u - ARROW_TIP) * 0.7 + (v - ARROW_TIP) * 0.9).clamp(0.0, 1.0);
            let deep = accent.lerp(Rgb::new(0.08, 0.11, 0.18), 0.42);
            let bright = accent.lerp(Rgb::new(1.0, 1.0, 1.0), 0.25 + 0.12 * pulse);
            let mut col = bright.lerp(deep, diag);
            // Subtle diagonal specular highlight streak.
            let spec = (1.0 - ((u * 1.1 - v * 0.7 + 0.12).abs() / 0.18).min(1.0)).powi(2);
            col = col.lerp(Rgb::new(1.0, 1.0, 1.0), 0.22 * spec);
            [col.r, col.g, col.b, 0.96]
        }
    } else {
        let glow_r = 0.095 * params.glow.clamp(0.0, 1.3);
        let glow_a = if glow_r > 0.001 && d < glow_r {
            (1.0 - d / glow_r).powi(2) * 0.32 * params.glow.min(1.4)
        } else {
            0.0
        };

        if glow_a > shadow_alpha {
            [accent.r, accent.g, accent.b, glow_a.clamp(0.0, 1.0)]
        } else if shadow_alpha > 0.0 {
            [0.0, 0.0, 0.0, shadow_alpha]
        } else {
            [0.0, 0.0, 0.0, 0.0]
        }
    }
}

/// Ultra-sharp sci-fi split-blade Katana chevron with glowing energy spine.
fn sample_katana(
    u: f32,
    v: f32,
    accent: Rgb,
    phase: f32,
    params: &RenderParams,
) -> [f32; 4] {
    const MAIN_BLADE: &[(f32, f32)] = &[
        (ARROW_TIP, ARROW_TIP),
        (0.275, 0.855),
        (0.420, 0.560),
        (0.795, 0.415),
        (0.455, 0.445),
    ];
    // Floating tail shard.
    const SHARD: &[(f32, f32)] = &[
        (0.475, 0.625),
        (0.615, 0.850),
        (0.700, 0.785),
        (0.555, 0.585),
    ];

    let d1 = sd_polygon(u, v, MAIN_BLADE);
    let d2 = sd_polygon(u, v, SHARD);
    let d = d1.min(d2);
    let pulse = 0.5 + 0.5 * (phase * TAU).sin();

    // Energy spine along the diagonal from the tip.
    let spine_dist = ((u - v).abs()) * 0.707;
    let border_w = 0.026 * params.border_scale;

    if d <= 0.0 {
        if d > -border_w {
            let c = accent.lerp(Rgb::new(1.0, 1.0, 1.0), 0.5);
            [c.r, c.g, c.b, 1.0]
        } else {
            let spine_glow = (1.0 - (spine_dist / 0.09).min(1.0)).powi(2);
            let dark = Rgb::new(0.05, 0.06, 0.10);
            let c = dark.lerp(accent, 0.25 + 0.65 * spine_glow * (0.7 + 0.3 * pulse));
            [c.r, c.g, c.b, 1.0]
        }
    } else {
        let glow_r = (0.10 + 0.025 * pulse) * params.glow.clamp(0.0, 1.25);
        if glow_r > 0.001 && d < glow_r {
            let falloff = (1.0 - d / glow_r).powi(2);
            [
                accent.r,
                accent.g,
                accent.b,
                (falloff * 0.72 * params.glow.min(1.5)).clamp(0.0, 1.0),
            ]
        } else {
            [0.0, 0.0, 0.0, 0.0]
        }
    }
}

fn sample_crosshair(
    u: f32,
    v: f32,
    accent: Rgb,
    phase: f32,
    params: &RenderParams,
) -> [f32; 4] {
    let x = u - 0.5;
    let y = v - 0.5;
    let r = (x * x + y * y).sqrt();
    let pulse = 0.5 + 0.5 * (phase * TAU).sin();
    let bs = params.border_scale;

    // Center dot.
    let dot_r = (0.055 + 0.015 * pulse) * (0.8 + 0.2 * bs);
    if r <= dot_r {
        return [accent.r, accent.g, accent.b, 1.0];
    }

    // Four cardinal bars with a clean inner gap and dark outline.
    let half_w = 0.032 * bs.clamp(0.6, 1.5);
    let in_h_bar = y.abs() <= half_w && x.abs() >= 0.15 && x.abs() <= 0.42;
    let in_v_bar = x.abs() <= half_w && y.abs() >= 0.15 && y.abs() <= 0.42;
    if in_h_bar || in_v_bar {
        let col = accent.lerp(Rgb::new(1.0, 1.0, 1.0), 0.3);
        return [col.r, col.g, col.b, 1.0];
    }

    let out_w = half_w + 0.026;
    let in_h_outline = y.abs() <= out_w && x.abs() >= 0.125 && x.abs() <= 0.445;
    let in_v_outline = x.abs() <= out_w && y.abs() >= 0.125 && y.abs() <= 0.445;
    if in_h_outline || in_v_outline {
        return [0.05, 0.06, 0.09, 0.92 * params.shadow.max(0.3)];
    }

    // Subtle outer ring.
    let ring_dist = (r - 0.30).abs();
    if ring_dist <= 0.02 * bs.clamp(0.7, 1.4) {
        return [accent.r, accent.g, accent.b, (0.75 * params.glow.min(1.3)).clamp(0.0, 1.0)];
    }

    [0.0, 0.0, 0.0, 0.0]
}

fn sample_ring(u: f32, v: f32, accent: Rgb, phase: f32, params: &RenderParams) -> [f32; 4] {
    let x = u - 0.5;
    let y = v - 0.5;
    let r = (x * x + y * y).sqrt();
    let angle = y.atan2(x);

    let orbit = (phase * TAU) % TAU;
    let mut diff = (angle - orbit).rem_euclid(TAU);
    if diff > std::f32::consts::PI {
        diff = TAU - diff;
    }
    let arc_boost = (1.0 - (diff / 1.1).min(1.0)).powi(2);
    let bs = params.border_scale.clamp(0.6, 1.6);

    if r <= 0.065 {
        return [1.0, 1.0, 1.0, 1.0];
    }
    if r <= 0.095 {
        return [0.05, 0.06, 0.09, 0.95];
    }

    let ring_d = (r - 0.31).abs();
    if ring_d <= 0.045 * bs {
        let col = accent.lerp(Rgb::new(1.0, 1.0, 1.0), 0.55 * arc_boost);
        return [col.r, col.g, col.b, 1.0];
    }
    if ring_d <= 0.045 * bs + 0.027 {
        return [0.05, 0.06, 0.09, 0.85 * params.shadow.max(0.25)];
    }

    let glow_span = 0.14 * params.glow.clamp(0.0, 1.3);
    if glow_span > 0.001 && ring_d < glow_span {
        let glow = (1.0 - ring_d / glow_span).powi(2) * (0.25 + 0.55 * arc_boost) * params.glow.min(1.5);
        return [accent.r, accent.g, accent.b, glow.clamp(0.0, 1.0)];
    }

    [0.0, 0.0, 0.0, 0.0]
}

/// Precision hollow diamond reticle with glowing corners and center pinpoint.
fn sample_diamond(
    u: f32,
    v: f32,
    accent: Rgb,
    phase: f32,
    params: &RenderParams,
) -> [f32; 4] {
    let x = u - 0.5;
    let y = v - 0.5;
    let manhattan = x.abs() + y.abs();
    let r = (x * x + y * y).sqrt();
    let pulse = 0.5 + 0.5 * (phase * TAU).sin();
    let bs = params.border_scale.clamp(0.6, 1.6);

    // Center pinpoint dot.
    if r <= 0.05 {
        return [1.0, 1.0, 1.0, 1.0];
    }
    if r <= 0.08 {
        return [0.05, 0.06, 0.09, 0.95];
    }

    // Hollow diamond shell.
    let target_r = 0.34 + 0.02 * pulse;
    let d_ring = (manhattan - target_r).abs();
    let half_t = 0.036 * bs;

    if d_ring <= half_t {
        // Brighten the 4 cardinal tips.
        let tip_boost = ((x.abs() - y.abs()).abs() / target_r).clamp(0.0, 1.0);
        let col = accent.lerp(Rgb::new(1.0, 1.0, 1.0), 0.25 + 0.45 * tip_boost * tip_boost);
        return [col.r, col.g, col.b, 1.0];
    }
    if d_ring <= half_t + 0.024 {
        return [0.05, 0.06, 0.10, 0.88 * params.shadow.max(0.25)];
    }

    let glow_r = 0.12 * params.glow.clamp(0.0, 1.3);
    if glow_r > 0.001 && d_ring < glow_r {
        let g = (1.0 - d_ring / glow_r).powi(2) * (0.45 + 0.25 * pulse) * params.glow.min(1.5);
        return [accent.r, accent.g, accent.b, g.clamp(0.0, 1.0)];
    }

    [0.0, 0.0, 0.0, 0.0]
}

/// Glowing plasma core with dual counter-rotating orbital energy arcs.
fn sample_orb(u: f32, v: f32, accent: Rgb, phase: f32, params: &RenderParams) -> [f32; 4] {
    let x = u - 0.5;
    let y = v - 0.5;
    let r = (x * x + y * y).sqrt();
    let angle = y.atan2(x);
    let pulse = 0.5 + 0.5 * (phase * TAU).sin();
    let bs = params.border_scale.clamp(0.6, 1.5);

    // Bright glowing plasma core.
    let core_r = 0.13 + 0.015 * pulse;
    if r <= core_r {
        let t = (r / core_r).powf(1.4);
        let col = Rgb::new(1.0, 1.0, 1.0).lerp(accent, t);
        return [col.r, col.g, col.b, 1.0];
    }

    // Inner orbital arc (clockwise).
    let a1 = (angle - phase * TAU).rem_euclid(TAU);
    let on_arc1 = a1 < 2.2 || (a1 > std::f32::consts::PI && a1 < std::f32::consts::PI + 2.2);
    let d_inner = (r - 0.26).abs();
    if on_arc1 && d_inner <= 0.028 * bs {
        let col = accent.lerp(Rgb::new(1.0, 1.0, 1.0), 0.35);
        return [col.r, col.g, col.b, 1.0];
    }

    // Outer orbital arc (counter-clockwise).
    let a2 = (angle + phase * TAU).rem_euclid(TAU);
    let on_arc2 = a2 < 1.8 || (a2 > std::f32::consts::PI && a2 < std::f32::consts::PI + 1.8);
    let d_outer = (r - 0.38).abs();
    if on_arc2 && d_outer <= 0.024 * bs {
        let col = accent.lerp(Rgb::new(1.0, 1.0, 1.0), 0.55);
        return [col.r, col.g, col.b, 0.95];
    }

    // Soft radial plasma glow.
    let glow_r = 0.46 * params.glow.clamp(0.0, 1.15);
    if glow_r > 0.001 && r < glow_r {
        let core_glow = (1.0 - r / glow_r).powi(2) * (0.45 + 0.2 * pulse) * params.glow.min(1.5);
        return [accent.r, accent.g, accent.b, core_glow.clamp(0.0, 1.0)];
    }

    [0.0, 0.0, 0.0, 0.0]
}

/// Signed distance to a closed 2D polygon (negative inside, positive outside).
fn sd_polygon(px: f32, py: f32, verts: &[(f32, f32)]) -> f32 {
    let n = verts.len();
    let mut min_dist_sq = f32::MAX;
    let mut inside = false;

    let mut j = n - 1;
    for i in 0..n {
        let (ax, ay) = verts[i];
        let (bx, by) = verts[j];

        let ex = bx - ax;
        let ey = by - ay;
        let wx = px - ax;
        let wy = py - ay;
        let len_sq = ex * ex + ey * ey;
        let t = if len_sq > 1e-12 {
            ((wx * ex + wy * ey) / len_sq).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let dx = wx - ex * t;
        let dy = wy - ey * t;
        let dist_sq = dx * dx + dy * dy;
        if dist_sq < min_dist_sq {
            min_dist_sq = dist_sq;
        }

        let crosses = (ay > py) != (by > py)
            && px < (bx - ax) * (py - ay) / (by - ay) + ax;
        if crosses {
            inside = !inside;
        }

        j = i;
    }

    let dist = min_dist_sq.sqrt();
    if inside { -dist } else { dist }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neon_arrow_glow_is_not_clipped_and_hotspot_matches_tip() {
        let color = Rgb::from_hex("#FF2E93").unwrap();
        let frame = render_frame(CursorStyle::Neon, 48, color, 0.25);

        assert_eq!(frame.hotspot_x, 7);
        assert_eq!(frame.hotspot_y, 7);

        for x in 0..frame.width {
            let top_a = frame.rgba[(x * 4 + 3) as usize];
            let bot_a = frame.rgba[(((frame.height - 1) * frame.width + x) * 4 + 3) as usize];
            assert_eq!(top_a, 0, "Top edge clipped at x={x}");
            assert_eq!(bot_a, 0, "Bottom edge clipped at x={x}");
        }
        for y in 0..frame.height {
            let left_a = frame.rgba[((y * frame.width) * 4 + 3) as usize];
            let right_a = frame.rgba[((y * frame.width + frame.width - 1) * 4 + 3) as usize];
            assert_eq!(left_a, 0, "Left edge clipped at y={y}");
            assert_eq!(right_a, 0, "Right edge clipped at y={y}");
        }
    }

    #[test]
    fn all_styles_render_non_empty_with_valid_hotspots() {
        let accent = Rgb::from_hex("#00A8FF").unwrap();
        for &style in CursorStyle::ALL {
            let frame = render_frame(style, 48, accent, 0.35);
            assert!(frame.hotspot_x < 48 && frame.hotspot_y < 48);
            let opaque_pixels = frame.rgba.chunks_exact(4).filter(|p| p[3] > 20).count();
            assert!(
                opaque_pixels > 40,
                "Style {:?} rendered too few visible pixels ({opaque_pixels})",
                style
            );
        }
    }

    #[test]
    fn rainbow_and_gradient_params_render_cleanly() {
        let params = RenderParams {
            style: CursorStyle::Fluent,
            primary: Rgb::from_hex("#0078D4").unwrap(),
            secondary: Rgb::from_hex("#A855F7").unwrap(),
            use_gradient: true,
            glow: 1.2,
            border_scale: 1.1,
            shadow: 0.9,
            rotation_deg: -8.0,
            anim_mode: AnimMode::Rainbow,
        };
        let frames = render_animation_with_params(&params, 48, 6);
        assert_eq!(frames.len(), 6);
        assert_ne!(frames[0].rgba, frames[3].rgba);
    }
}
