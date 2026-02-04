use palette::{FromColor, OklabHue, Oklch};
use south_north::style::Color;

// Color utilities: conversions, harmonies, parsing, and helpers.
// HSL color representation: hue in degrees, saturation, lightness, alpha.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HslColor {
    pub h_deg: f32,
    pub s: f32,
    pub l: f32,
    pub a: f32,
}

// Oklch color representation: lightness, chroma, hue (degrees), alpha.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OklchColor {
    pub l: f32,
    pub c: f32,
    pub h_deg: f32,
    pub a: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Harmony kinds used to generate related hues for palettes.
pub enum HarmonyKind {
    Complementary,
    Split,
    Triadic,
    Tetradic,
    Analogous,
    Monochrome,
}

// Normalize degrees into [0,360).
pub fn wrap_hue_deg(h: f32) -> f32 {
    let m = h % 360.0;
    if m < 0.0 {
        m + 360.0
    } else {
        m
    }
}

// Convert linear Color to HSL using sRGB transform + clamp.
pub fn color_to_hsl(c: Color) -> HslColor {
    let r = linear_to_srgb(c.r);
    let g = linear_to_srgb(c.g);
    let b = linear_to_srgb(c.b);
    let max = r.max(g.max(b));
    let min = r.min(g.min(b));
    let l = 0.5 * (max + min);
    let d = max - min;
    let s = if d <= 0.0 { 0.0 } else { d / (1.0 - (2.0 * l - 1.0).abs()) };
    let h = if d <= 0.0 {
        0.0
    } else if max == r {
        60.0 * (((g - b) / d) % 6.0)
    } else if max == g {
        60.0 * (((b - r) / d) + 2.0)
    } else {
        60.0 * (((r - g) / d) + 4.0)
    };
    HslColor { h_deg: wrap_hue_deg(h), s: clamp01(s), l: clamp01(l), a: clamp01(c.a) }
}

// Build linear Color from HSL (degrees + normalized s/l).
pub fn hsl_to_color(hsl: HslColor) -> Color {
    Color::from_hsl(wrap_hue_deg(hsl.h_deg), clamp01(hsl.s), clamp01(hsl.l), clamp01(hsl.a))
}

// Convert linear Color to Oklch via palette's LinSrgb conversion.
pub fn color_to_oklch(c: Color) -> OklchColor {
    let lin = srgb_from_linear(c);
    let oklch: Oklch = Oklch::from_color(lin);
    OklchColor { l: oklch.l, c: oklch.chroma, h_deg: wrap_hue_deg(oklch.hue.into_degrees() as f32), a: clamp01(c.a) }
}

// Convert OklchColor back into linear Color via LinSrgb.
pub fn oklch_to_color(ok: OklchColor) -> Color {
    let oklch = Oklch::new(ok.l, ok.c, OklabHue::from_degrees(ok.h_deg));
    let lin: palette::LinSrgb<f32> = palette::LinSrgb::from_color(oklch);
    Color::new(clamp01(lin.red), clamp01(lin.green), clamp01(lin.blue), clamp01(ok.a))
}

// Rotate hue by degrees using an HSL round-trip.
pub fn hue_rotate(color: Color, degrees: f32) -> Color {
    let hsl = color_to_hsl(color);
    hsl_to_color(HslColor { h_deg: wrap_hue_deg(hsl.h_deg + degrees), ..hsl })
}

// Hex helpers for export/import (RGBA/RGB).
/// Convert linear Color to 8-digit hex (#RRGGBBAA) using sRGB transform.
pub fn color_to_hex_rgba(color: Color) -> String {
    let (r, g, b, a) = color_linear_to_srgb(color);
    format!("#{:02X}{:02X}{:02X}{:02X}", to_u8(r), to_u8(g), to_u8(b), to_u8(a))
}

// 6-digit hex (alpha omitted) for display.
/// Convert linear Color to 6-digit hex (#RRGGBB) dropping alpha.
pub fn color_to_hex_rgb(color: Color) -> String {
    let (r, g, b, _a) = color_linear_to_srgb(color);
    format!("#{:02X}{:02X}{:02X}", to_u8(r), to_u8(g), to_u8(b))
}

// Parse hex string (#RRGGBB or #RRGGBBAA) into linear Color with normalized channels.
/// Parse #RRGGBB or #RRGGBBAA (case-insensitive) into linear Color.
pub fn parse_hex_to_color(input: &str) -> Option<Color> {
    let val = input.trim();
    if !val.starts_with('#') {
        return None;
    }
    let hex = &val[1..];
    let (r, g, b, a) = match hex.len() {
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            (r, g, b, 255u8)
        }
        8 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
            (r, g, b, a)
        }
        _ => return None,
    };
    Some(Color::from_srgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a as f32 / 255.0))
}

// Generate a small palette of harmony colors using the base hue and step.
pub fn harmony_colors(color: Color, kind: HarmonyKind, seed_deg: f32, step_deg: f32) -> Vec<Color> {
    let base_hsl = color_to_hsl(color);
    let base_h = wrap_hue_deg(base_hsl.h_deg + seed_deg);
    let mut hues: Vec<f32> = match kind {
        HarmonyKind::Complementary => vec![base_h, wrap_hue_deg(base_h + 180.0)],
        HarmonyKind::Split => {
            let split = if step_deg.abs() <= 0.0 { 30.0 } else { step_deg.abs().min(180.0) };
            vec![wrap_hue_deg(base_h + (180.0 - split)), base_h, wrap_hue_deg(base_h + (180.0 + split))]
        }
        HarmonyKind::Triadic => vec![base_h, wrap_hue_deg(base_h + 120.0), wrap_hue_deg(base_h + 240.0)],
        HarmonyKind::Tetradic => vec![base_h, wrap_hue_deg(base_h + 90.0), wrap_hue_deg(base_h + 180.0), wrap_hue_deg(base_h + 270.0)],
        HarmonyKind::Analogous => {
            let span = if step_deg.abs() <= 0.0 { 30.0 } else { step_deg.abs() };
            vec![wrap_hue_deg(base_h - span), base_h, wrap_hue_deg(base_h + span)]
        }
        HarmonyKind::Monochrome => vec![base_h],
    };
    hues.dedup_by(|a, b| (*a - *b).abs() < 0.001);
    hues.into_iter().map(|h| hsl_to_color(HslColor { h_deg: h, s: base_hsl.s, l: base_hsl.l, a: base_hsl.a })).collect()
}

// Convert linear Color to palette::LinSrgb for color-space operations.
fn srgb_from_linear(c: Color) -> palette::LinSrgb<f32> {
    palette::LinSrgb::new(clamp01(c.r), clamp01(c.g), clamp01(c.b))
}

// Clamp float to [0,1]; treat NaN as 0.
fn clamp01(x: f32) -> f32 {
    if x.is_nan() {
        0.0
    } else if x < 0.0 {
        0.0
    } else if x > 1.0 {
        1.0
    } else {
        x
    }
}

// Apply sRGB gamma curve to linear channel values.
fn linear_to_srgb(c_lin: f32) -> f32 {
    let c = clamp01(c_lin);
    if c <= 0.003_130_8 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

// Convert linear Color channels to sRGB and clamp alpha.
fn color_linear_to_srgb(c: Color) -> (f32, f32, f32, f32) {
    (linear_to_srgb(c.r), linear_to_srgb(c.g), linear_to_srgb(c.b), clamp01(c.a))
}

// Convert normalized channel to rounded u8 0..255.
fn to_u8(v: f32) -> u8 {
    (v * 255.0).round().clamp(0.0, 255.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    // Unit tests for conversion round-trips and helpers.
    #[test]
    fn hsl_round_trip_preserves() {
        let c = Color::from_hsl(200.0, 0.6, 0.4, 0.8);
        let hsl = color_to_hsl(c);
        assert!((hsl.h_deg - 200.0).abs() < 1e-3);
        assert!((hsl.s - 0.6).abs() < 1e-3);
        assert!((hsl.l - 0.4).abs() < 1e-3);
        assert!((hsl.a - 0.8).abs() < 1e-6);
    }

    #[test]
    fn oklch_round_trip_linear() {
        let c = Color::from_srgb(0.2, 0.4, 0.8, 0.9);
        let ok = color_to_oklch(c);
        let back = oklch_to_color(ok);
        assert!((back.r - c.r).abs() < 1e-3);
        assert!((back.g - c.g).abs() < 1e-3);
        assert!((back.b - c.b).abs() < 1e-3);
        assert!((back.a - c.a).abs() < 1e-6);
    }

    #[test]
    fn hue_rotate_wraps() {
        let c = Color::from_hsl(350.0, 0.5, 0.5, 1.0);
        let rotated = hue_rotate(c, 20.0);
        let hsl = color_to_hsl(rotated);
        assert!((hsl.h_deg - 10.0).abs() < 1e-3);
    }

    #[test]
    fn harmony_sets_expected_hues() {
        let base = Color::from_hsl(60.0, 0.5, 0.5, 1.0);
        let triadic = harmony_colors(base, HarmonyKind::Triadic, 0.0, 30.0);
        let hues: Vec<f32> = triadic.iter().map(|c| color_to_hsl(*c).h_deg.round()).collect();
        assert_eq!(hues, vec![60.0, 180.0, 300.0]);
    }

    #[test]
    fn hex_round_trip_rgba() {
        let c = Color::from_srgb(0.2, 0.4, 0.6, 0.8);
        let hex = color_to_hex_rgba(c);
        assert_eq!(hex, "#336699CC");
        let back = parse_hex_to_color(&hex).unwrap();
        assert!((back.r - c.r).abs() < 1e-3);
        assert!((back.g - c.g).abs() < 1e-3);
        assert!((back.b - c.b).abs() < 1e-3);
        assert!((back.a - c.a).abs() < 1e-3);
    }
}
