//! Procedural supersampled RGBA cursor renderer.

use std::f32::consts::TAU;

use crate::format::CursorFrame;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorStyle {
    Modern,
    Neon,
    Crosshair,
    Ring,
}

impl CursorStyle {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().as_str() {
            "modern" | "arrow" => Ok(Self::Modern),
            "neon" | "cyber" => Ok(Self::Neon),
            "crosshair" | "cross" => Ok(Self::Crosshair),
            "ring" | "circle" => Ok(Self::Ring),
            _ => Err(format!(
                "Неизвестный стиль '{s}'. Доступные стили: modern, neon, crosshair, ring"
            )),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Rgb {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

impl Rgb {
    pub fn from_hex(hex: &str) -> Result<Self, String> {
        let trimmed = hex.strip_prefix('#').unwrap_or(hex);
        if trimmed.len() != 6 {
            return Err(format!(
                "Неверный формат цвета '{hex}'. Ожидается HEX вида #00E5FF"
            ));
        }
        let r = u8::from_str_radix(&trimmed[0..2], 16)
            .map_err(|_| format!("Неверный HEX-цвет '{hex}'"))?;
        let g = u8::from_str_radix(&trimmed[2..4], 16)
            .map_err(|_| format!("Неверный HEX-цвет '{hex}'"))?;
        let b = u8::from_str_radix(&trimmed[4..6], 16)
            .map_err(|_| format!("Неверный HEX-цвет '{hex}'"))?;
        Ok(Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
        })
    }

    fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            r: self.r + (other.r - self.r) * t,
            g: self.g + (other.g - self.g) * t,
            b: self.b + (other.b - self.b) * t,
        }
    }
}

/// Normalized tip coordinate `(u, v)` for arrow cursors (`Modern`, `Neon`).
/// Leaves enough top/left margin (~5-7 px at 48 px) so outer glow and borders never clip.
const ARROW_TIP: f32 = 0.15;

/// Renders a single static cursor frame (`phase` in `0.0..1.0`).
pub fn render_frame(style: CursorStyle, size: u32, accent: Rgb, phase: f32) -> CursorFrame {
    let arrow_hotspot = (ARROW_TIP * size as f32).round().clamp(0.0, (size - 1) as f32) as u16;
    let (hotspot_x, hotspot_y) = match style {
        CursorStyle::Modern | CursorStyle::Neon => (arrow_hotspot, arrow_hotspot),
        CursorStyle::Crosshair | CursorStyle::Ring => ((size / 2) as u16, (size / 2) as u16),
    };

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
                    let u = (px as f32 + (sx as f32 + 0.5) / SS as f32) / size as f32;
                    let v = (py as f32 + (sy as f32 + 0.5) / SS as f32) / size as f32;
                    let [r, g, b, a] = sample_pixel(style, u, v, accent, phase);
                    // Accumulate premultiplied alpha for accurate AA blending.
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

/// Renders a looping sequence of frames for an animated `.ani` cursor.
pub fn render_animation(
    style: CursorStyle,
    size: u32,
    accent: Rgb,
    frame_count: usize,
) -> Vec<CursorFrame> {
    let count = frame_count.max(1);
    (0..count)
        .map(|i| {
            let phase = i as f32 / count as f32;
            render_frame(style, size, accent, phase)
        })
        .collect()
}

fn sample_pixel(style: CursorStyle, u: f32, v: f32, accent: Rgb, phase: f32) -> [f32; 4] {
    match style {
        CursorStyle::Modern => sample_modern_arrow(u, v, accent, phase),
        CursorStyle::Neon => sample_neon_arrow(u, v, accent, phase),
        CursorStyle::Crosshair => sample_crosshair(u, v, accent, phase),
        CursorStyle::Ring => sample_ring(u, v, accent, phase),
    }
}

fn sample_modern_arrow(u: f32, v: f32, accent: Rgb, phase: f32) -> [f32; 4] {
    // Classic sleek pointer polygon in normalized [0, 1]^2 coordinates,
    // shifted down-right to `(ARROW_TIP, ARROW_TIP)` so borders and shadow never clip.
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

    // Soft drop shadow offset slightly down-right.
    let d_shadow = sd_polygon(u - 0.03, v - 0.035, POLY);
    let shadow_alpha = if d_shadow < 0.07 {
        ((0.07 - d_shadow.max(0.0)) / 0.07).powi(2) * 0.42
    } else {
        0.0
    };

    let border_width = 0.034;
    if d <= 0.0 {
        if d > -border_width {
            // Crisp glowing accent border.
            let c = accent.lerp(Rgb { r: 1.0, g: 1.0, b: 1.0 }, 0.25 * pulse);
            [c.r, c.g, c.b, 1.0]
        } else {
            // Deep obsidian fill with subtle top-left sheen.
            let grad = (1.0 - (u * 0.5 + v * 0.7)).clamp(0.0, 1.0);
            let dark = Rgb {
                r: 0.09,
                g: 0.10,
                b: 0.14,
            };
            let sheen = dark.lerp(accent, 0.18 * grad * pulse);
            [sheen.r, sheen.g, sheen.b, 1.0]
        }
    } else if shadow_alpha > 0.0 {
        [0.0, 0.0, 0.0, shadow_alpha]
    } else {
        [0.0, 0.0, 0.0, 0.0]
    }
}

fn sample_neon_arrow(u: f32, v: f32, accent: Rgb, phase: f32) -> [f32; 4] {
    // Sleek futuristic notched arrowhead shifted to `(ARROW_TIP, ARROW_TIP)`
    // so the outer neon halo (radius <= 0.14) fits completely inside [0, 1]^2.
    const POLY: &[(f32, f32)] = &[
        (ARROW_TIP, ARROW_TIP),
        (0.318, 0.839),
        (0.469, 0.587),
        (0.755, 0.486),
    ];

    let d = sd_polygon(u, v, POLY);
    let pulse = 0.5 + 0.5 * (phase * TAU).sin();
    let wave = 0.5 + 0.5 * ((u + v) * 8.0 - phase * TAU).sin();

    // Outer neon halo.
    let glow_radius = 0.11 + 0.03 * pulse;
    if d <= 0.0 {
        let rim = (-d / 0.045).clamp(0.0, 1.0);
        let core = Rgb {
            r: 0.06,
            g: 0.07,
            b: 0.11,
        };
        let bright = accent.lerp(Rgb { r: 1.0, g: 1.0, b: 1.0 }, 0.45 + 0.25 * wave);
        let col = bright.lerp(core, rim.powf(0.65));
        [col.r, col.g, col.b, 1.0]
    } else if d < glow_radius {
        let falloff = (1.0 - d / glow_radius).powi(2);
        let glow_alpha = falloff * (0.65 + 0.25 * pulse);
        [accent.r, accent.g, accent.b, glow_alpha]
    } else {
        [0.0, 0.0, 0.0, 0.0]
    }
}

fn sample_crosshair(u: f32, v: f32, accent: Rgb, phase: f32) -> [f32; 4] {
    let x = u - 0.5;
    let y = v - 0.5;
    let r = (x * x + y * y).sqrt();
    let pulse = 0.5 + 0.5 * (phase * TAU).sin();

    // Center dot.
    let dot_r = 0.055 + 0.015 * pulse;
    if r <= dot_r {
        return [accent.r, accent.g, accent.b, 1.0];
    }

    // Four cardinal bars with a clean inner gap and dark outline for visibility on any background.
    let in_h_bar = y.abs() <= 0.032 && x.abs() >= 0.15 && x.abs() <= 0.42;
    let in_v_bar = x.abs() <= 0.032 && y.abs() >= 0.15 && y.abs() <= 0.42;
    if in_h_bar || in_v_bar {
        let col = accent.lerp(Rgb { r: 1.0, g: 1.0, b: 1.0 }, 0.3);
        return [col.r, col.g, col.b, 1.0];
    }

    let in_h_outline = y.abs() <= 0.058 && x.abs() >= 0.125 && x.abs() <= 0.445;
    let in_v_outline = x.abs() <= 0.058 && y.abs() >= 0.125 && y.abs() <= 0.445;
    if in_h_outline || in_v_outline {
        return [0.05, 0.06, 0.09, 0.92];
    }

    // Subtle outer ring.
    let ring_dist = (r - 0.30).abs();
    if ring_dist <= 0.02 {
        return [accent.r, accent.g, accent.b, 0.75];
    }

    [0.0, 0.0, 0.0, 0.0]
}

fn sample_ring(u: f32, v: f32, accent: Rgb, phase: f32) -> [f32; 4] {
    let x = u - 0.5;
    let y = v - 0.5;
    let r = (x * x + y * y).sqrt();
    let angle = y.atan2(x); // -PI..PI

    // Orbiting highlight angle.
    let orbit = (phase * TAU) % TAU;
    let mut diff = (angle - orbit).rem_euclid(TAU);
    if diff > std::f32::consts::PI {
        diff = TAU - diff;
    }
    let arc_boost = (1.0 - (diff / 1.1).min(1.0)).powi(2);

    // Center pinpoint dot.
    if r <= 0.065 {
        return [1.0, 1.0, 1.0, 1.0];
    }
    if r <= 0.095 {
        return [0.05, 0.06, 0.09, 0.95];
    }

    // Main ring.
    let ring_d = (r - 0.31).abs();
    if ring_d <= 0.045 {
        let col = accent.lerp(Rgb { r: 1.0, g: 1.0, b: 1.0 }, 0.55 * arc_boost);
        return [col.r, col.g, col.b, 1.0];
    }
    if ring_d <= 0.072 {
        return [0.05, 0.06, 0.09, 0.85];
    }

    // Soft outer glow near the orbiting arc.
    if ring_d < 0.14 {
        let glow = (1.0 - ring_d / 0.14).powi(2) * (0.25 + 0.55 * arc_boost);
        return [accent.r, accent.g, accent.b, glow];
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

        // Distance to edge segment AB.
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

        // Ray-casting parity check for interior test.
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

        // Verify outer 1-pixel border is completely transparent (no clipped glow).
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
}
