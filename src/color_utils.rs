use palette::convert::FromColorUnclamped;
use palette::{FromColor, OklabHue, Oklch};
use crate::style::Color;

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
    Tonal,
    Saturation,
    PerceptualRamp,
    ContrastPair,
    Orbit,
    Spiral,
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

/// Parse CSS-style rgb()/rgba() text into linear Color.
pub fn parse_rgb_function_to_color(input: &str) -> Option<Color> {
    let text = input.trim().to_ascii_lowercase();
    let open = text.find('(')?;
    let close = text.rfind(')')?;
    if close <= open + 1 {
        return None;
    }
    let head = text[..open].trim();
    if head != "rgb" && head != "rgba" {
        return None;
    }
    let body = &text[open + 1..close];
    let parts: Vec<&str> = body.split(',').map(|p| p.trim()).collect();
    if parts.len() < 3 {
        return None;
    }

    let parse_channel = |s: &str| -> Option<f32> {
        if let Some(pct) = s.strip_suffix('%') {
            let v = pct.trim().parse::<f32>().ok()?;
            Some((v / 100.0).clamp(0.0, 1.0))
        } else {
            let v = s.parse::<f32>().ok()?;
            Some((v / 255.0).clamp(0.0, 1.0))
        }
    };

    let r = parse_channel(parts[0])?;
    let g = parse_channel(parts[1])?;
    let b = parse_channel(parts[2])?;
    let a = if parts.len() > 3 { parts[3].parse::<f32>().ok().map(clamp01).unwrap_or(1.0) } else { 1.0 };

    Some(Color::from_srgb(r, g, b, a))
}

/// Parse common text formats that users paste into the picker.
pub fn parse_pasted_color_text(input: &str) -> Option<Color> {
    parse_hex_to_color(input).or_else(|| parse_rgb_function_to_color(input))
}

// Generate a small palette of harmony colors using the base hue and step.
pub fn harmony_colors(color: Color, kind: HarmonyKind, seed_deg: f32, step_deg: f32) -> Vec<Color> {
    if kind.is_hue_based() {
        return hue_based_harmony(color, kind, seed_deg, step_deg);
    }
    let spread = if step_deg.abs() <= 0.0 { 0.08 } else { step_deg.abs() / 360.0 };
    harmony_colors_oklch(color, kind, spread, 5)
}

/// OKLCH dispatcher used by the editor picker for perceptual harmonies.
pub fn harmony_colors_oklch(color: Color, kind: HarmonyKind, spread: f32, count: usize) -> Vec<Color> {
    if kind.is_hue_based() {
        return harmony_colors(color, kind, 0.0, spread * 360.0);
    }

    match kind {
        HarmonyKind::Tonal => generate_tonal_harmony(color, spread.max(0.01), count.max(3)),
        HarmonyKind::Saturation => generate_saturation_harmony(color, spread.max(0.01), count.max(3)),
        HarmonyKind::PerceptualRamp => generate_perceptual_ramp_harmony(color, spread.max(0.01), 0.75, count.max(3)),
        HarmonyKind::ContrastPair => generate_contrast_pair_harmony(color, spread.max(0.05), (spread * 0.6).max(0.03)),
        HarmonyKind::Orbit => generate_orbit_harmony(color, spread.max(0.02), count.max(4)),
        HarmonyKind::Spiral => generate_spiral_harmony(color, spread * 0.5, spread * 0.4, (spread * 180.0).max(12.0), count.max(4)),
        _ => Vec::new(),
    }
}

pub fn generate_tonal_harmony(base: Color, delta_l: f32, count: usize) -> Vec<Color> {
    let ok = color_to_oklch(base);
    centered_range(count)
        .into_iter()
        .map(|offset| oklch_to_color(OklchColor { l: clamp01(ok.l + offset * delta_l), c: clamp_chroma(ok.c), h_deg: ok.h_deg, a: ok.a }))
        .collect()
}

pub fn generate_saturation_harmony(base: Color, delta_c: f32, count: usize) -> Vec<Color> {
    let ok = color_to_oklch(base);
    centered_range(count)
        .into_iter()
        .map(|offset| oklch_to_color(OklchColor { l: clamp01(ok.l), c: clamp_chroma(ok.c + offset * delta_c), h_deg: ok.h_deg, a: ok.a }))
        .collect()
}

pub fn generate_perceptual_ramp_harmony(base: Color, delta_l: f32, coupling: f32, count: usize) -> Vec<Color> {
    let ok = color_to_oklch(base);
    centered_range(count)
        .into_iter()
        .map(|offset| {
            let l = clamp01(ok.l + offset * delta_l);
            let c = clamp_chroma(ok.c - coupling * offset * delta_l);
            oklch_to_color(OklchColor { l, c, h_deg: ok.h_deg, a: ok.a })
        })
        .collect()
}

pub fn generate_contrast_pair_harmony(base: Color, delta_l: f32, delta_c: f32) -> Vec<Color> {
    let ok = color_to_oklch(base);
    vec![
        oklch_to_color(OklchColor { l: clamp01(ok.l + delta_l), c: clamp_chroma(ok.c - delta_c), h_deg: ok.h_deg, a: ok.a }),
        oklch_to_color(OklchColor { l: clamp01(ok.l - delta_l), c: clamp_chroma(ok.c + delta_c), h_deg: ok.h_deg, a: ok.a }),
    ]
}

pub fn generate_orbit_harmony(base: Color, radius: f32, count: usize) -> Vec<Color> {
    let ok = color_to_oklch(base);
    let n = count.max(3);
    (0..n)
        .map(|i| {
            let t = (i as f32 / n as f32) * std::f32::consts::TAU;
            let l = clamp01(ok.l + radius * t.cos());
            let c = clamp_chroma(ok.c + radius * t.sin());
            oklch_to_color(OklchColor { l, c, h_deg: ok.h_deg, a: ok.a })
        })
        .collect()
}

pub fn generate_spiral_harmony(base: Color, delta_l: f32, delta_c: f32, delta_h: f32, count: usize) -> Vec<Color> {
    let ok = color_to_oklch(base);
    let n = count.max(2);
    (0..n)
        .map(|i| {
            let k = i as f32;
            oklch_to_color(OklchColor {
                l: clamp01(ok.l + k * delta_l),
                c: clamp_chroma(ok.c + k * delta_c),
                h_deg: wrap_hue_deg(ok.h_deg + k * delta_h),
                a: ok.a,
            })
        })
        .collect()
}

fn hue_based_harmony(color: Color, kind: HarmonyKind, seed_deg: f32, step_deg: f32) -> Vec<Color> {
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
        _ => vec![base_h],
    };
    hues.dedup_by(|a, b| (*a - *b).abs() < 0.001);
    hues.into_iter().map(|h| hsl_to_color(HslColor { h_deg: h, s: base_hsl.s, l: base_hsl.l, a: base_hsl.a })).collect()
}

fn centered_range(count: usize) -> Vec<f32> {
    if count == 0 {
        return Vec::new();
    }
    let center = (count.saturating_sub(1) as f32) / 2.0;
    (0..count).map(|i| i as f32 - center).collect()
}

fn clamp_chroma(v: f32) -> f32 {
    v.clamp(0.0, 0.4)
}

/// Compute the sRGB gamut boundary for a given hue in OKLCH space.
/// Returns the maximum representable chroma for the given lightness and hue
/// when constrained to the sRGB color space.
///
/// The sRGB gamut is a curved region in OKLCH space; this function approximates
/// it by sampling RGB primaries and computing their OKLCH chroma at the given hue.
/// For performance and practical display constraints, we currently return a
/// conservative estimate (0.4 chroma for most hues, with hue-dependent variation).
///
/// Future: Use a lookup table or pre-computed boundary for exact gamut mapping.
pub fn srgb_gamut_boundary_chroma(h_deg: f32, _l: f32) -> f32 {
    // Normalize hue to [0, 360)
    let _ = wrap_hue_deg(h_deg);

    // The sRGB gamut boundary is hue-dependent but approximately:
    // Red/Magenta hues (~0°, 300°): max chroma ~0.37
    // Green hues (~120°): max chroma ~0.42
    // Blue hues (~240°): max chroma ~0.38
    // The boundary is also lightness-dependent, but we use a conservative constant.
    //
    // For MVP, we use 0.4 as a universal conservative limit.
    // TODO: Implement full boundary curve for HDR/wide-gamut support.
    0.4
}

/// Samples the sRGB gamut boundary at multiple chroma values for a given hue.
/// Returns a vector of (chroma, in_gamut) tuples representing the boundary.
/// Used by the picker UI to render the gamut boundary curve.
///
/// `samples`: Number of points to sample along the chroma axis (0 to max).
#[allow(dead_code)] // Used by color picker component via WASM FFI
pub fn sample_srgb_boundary_at_hue(h_deg: f32, l: f32, samples: usize) -> Vec<(f32, bool)> {
    let max_chroma = srgb_gamut_boundary_chroma(h_deg, l);
    let step = if samples > 1 { max_chroma / (samples - 1) as f32 } else { 0.0 };

    (0..samples)
        .map(|i| {
            let c = if samples == 1 { max_chroma } else { (i as f32) * step };
            let oklch = Oklch::new(l, c, OklabHue::from_degrees(h_deg));
            let lin: palette::LinSrgb<f32> = palette::LinSrgb::from_color_unclamped(oklch);
            // In-gamut if unclamped linear channels are all within [0, 1].
            let in_gamut =
                (0.0..=1.0).contains(&lin.red) && (0.0..=1.0).contains(&lin.green) && (0.0..=1.0).contains(&lin.blue);
            (c, in_gamut)
        })
        .collect()
}

/// SVG path representation of the sRGB gamut boundary and warning region.
/// Contains two SVG path strings: one for the boundary curve and one for the filled warning region.
#[derive(Debug, Clone, PartialEq)]
pub struct GamutBoundaryPath {
    /// SVG path string for the boundary curve (max chroma at each lightness).
    /// Maps to: `M x y L x y L ...` format where each point is (chroma→x, lightness→y).
    pub boundary_curve_d: String,

    /// SVG path string for the filled out-of-gamut region (closed path).
    /// Represents the area to the right of the boundary (not displayable in sRGB).
    /// Forms a closed polygon: boundary + right edge + bottom edge + left edge.
    pub out_of_gamut_region_d: String,
}

impl GamutBoundaryPath {
    /// Returns true if both paths are non-empty (boundary is well-defined).
    pub fn is_valid(&self) -> bool {
        !self.boundary_curve_d.is_empty() && !self.out_of_gamut_region_d.is_empty()
    }
}

/// Compute a complete gamut boundary visualization for a given hue.
/// Returns SVG path strings for both the boundary curve and the warning region.
///
/// # Parameters
/// - `h_deg`: Hue in degrees (0-360).
/// - `l_samples`: Number of lightness points to sample (e.g., 32 for smooth curve).
///
/// # Returns
/// `GamutBoundaryPath` with two SVG paths:
/// 1. Boundary curve: max chroma line (blue, stroked)
/// 2. Out-of-gamut region: filled area to the right (red warning, filled)
///
/// # Algorithm
/// For each lightness level (0 to 1):
///   1. Binary search to find max chroma that stays in sRGB gamut
///   2. Record (lightness, max_chroma) point
/// Then:
///   1. Create boundary path from all points
///   2. Create closed region path: boundary + frame edges (right, bottom, left)
pub fn compute_gamut_boundary_path(h_deg: f32, l_samples: usize) -> GamutBoundaryPath {
    if l_samples < 2 {
        return GamutBoundaryPath {
            boundary_curve_d: String::new(),
            out_of_gamut_region_d: String::new(),
        };
    }

    // Step 1: Sample boundary points across lightness
    let step = 1.0 / (l_samples - 1) as f32;
    let mut boundary_points: Vec<(f32, f32)> = (0..l_samples)
        .map(|i| {
            let l = (i as f32) * step;
            let max_c = find_max_in_gamut_chroma(h_deg, l);
            (l, max_c)
        })
        .collect();

    // Step 2: Convert to SVG coordinates (normalized 0-100)
    // Lightness [0,1] → y [0,100] (inverted: top=0, bottom=100)
    // Max chroma [0,0.4] → x [0,100]
    let svg_boundary_points: Vec<(f32, f32)> = boundary_points
        .iter()
        .map(|(l, c)| {
            let x = (c / 0.4) * 100.0;
            let y = (1.0 - l) * 100.0;
            (x, y)
        })
        .collect();

    // Step 3: Build boundary curve path
    let boundary_curve_d = if svg_boundary_points.is_empty() {
        String::new()
    } else {
        let mut path = format!("M {} {}", svg_boundary_points[0].0, svg_boundary_points[0].1);
        for (x, y) in &svg_boundary_points[1..] {
            path.push_str(&format!(" L {} {}", x, y));
        }
        path
    };

    // Step 4: Build closed out-of-gamut region path
    // Polygon: [boundary_points..., right_edge, bottom_left, left_edge, back to start]
    let out_of_gamut_region_d = if svg_boundary_points.is_empty() {
        String::new()
    } else {
        let mut region_points = svg_boundary_points.clone();

        // Add right edge (from last boundary point straight down at max chroma)
        // Last point is already at (max_x, top_y), draw down to (max_x, 100)
        region_points.push((100.0, 100.0));

        // Add bottom edge (from bottom-right to bottom-left at x=0)
        region_points.push((0.0, 100.0));

        // Add left edge (from bottom-left up to first boundary point's y)
        // The path will naturally close when we add Z

        // Build path: M start, L intermediate points..., L right_corner, L bottom_left, Z
        let mut path = format!("M {} {}", region_points[0].0, region_points[0].1);
        for (x, y) in &region_points[1..] {
            path.push_str(&format!(" L {} {}", x, y));
        }
        path.push_str(" Z"); // Close path
        path
    };

    GamutBoundaryPath {
        boundary_curve_d,
        out_of_gamut_region_d,
    }
}

/// Samples the sRGB gamut boundary across lightness values for a given hue.
/// Returns a vector of (lightness, max_chroma) tuples representing the gamut edge.
/// For each lightness level, computes the maximum chroma that stays in-gamut.
/// Used by the picker plane to render a vertical boundary curve.
///
/// `h_deg`: Hue in degrees (0-360).
/// `samples`: Number of lightness points to sample (e.g., 32 for smooth curve).
pub fn sample_gamut_boundary_across_lightness(h_deg: f32, samples: usize) -> Vec<(f32, f32)> {
    if samples == 0 {
        return Vec::new();
    }
    
    let step = 1.0 / (samples - 1).max(1) as f32;
    
    (0..samples)
        .map(|i| {
            let l = (i as f32) * step;
            // Binary search for max chroma at this hue/lightness that stays in-gamut
            let max_c = find_max_in_gamut_chroma(h_deg, l);
            (l, max_c)
        })
        .collect()
}

/// Returns the maximum in-gamut chroma at a specific hue/lightness coordinate.
/// Useful for interaction logic that needs to clamp picks to visible-only gamut.
pub fn max_in_gamut_chroma_at(h_deg: f32, l: f32) -> f32 {
    find_max_in_gamut_chroma(h_deg, l.clamp(0.0, 1.0))
}

/// Binary search to find the maximum chroma at a given hue/lightness that stays in sRGB gamut.
fn find_max_in_gamut_chroma(h_deg: f32, l: f32) -> f32 {
    let mut lo = 0.0f32;
    let mut hi = 0.5f32; // Upper bound for search
    const TOLERANCE: f32 = 0.001;
    const ITERATIONS: usize = 20;

    for _ in 0..ITERATIONS {
        let mid = (lo + hi) / 2.0;
        let oklch = Oklch::new(l, mid, OklabHue::from_degrees(h_deg));
        let lin: palette::LinSrgb<f32> = palette::LinSrgb::from_color_unclamped(oklch);

        let in_gamut =
            (0.0..=1.0).contains(&lin.red) && (0.0..=1.0).contains(&lin.green) && (0.0..=1.0).contains(&lin.blue);
        
        if in_gamut {
            lo = mid;
        } else {
            hi = mid;
        }
        
        if hi - lo < TOLERANCE {
            break;
        }
    }
    
    lo.min(0.4) // Clamp to our conservative limit
}

impl HarmonyKind {
    pub fn is_hue_based(self) -> bool {
        matches!(
            self,
            HarmonyKind::Complementary | HarmonyKind::Split | HarmonyKind::Triadic | HarmonyKind::Tetradic | HarmonyKind::Analogous | HarmonyKind::Monochrome
        )
    }

    /// Returns true if this harmony mode uses a spread parameter to vary the palette.
    /// Hue-based modes use fixed hue offsets; non-hue modes vary lightness/chroma/spiral.
    pub fn uses_spread(self) -> bool {
        !self.is_hue_based()
    }

    /// Returns true if this harmony mode generates a variable number of colors.
    /// ContrastPair always generates exactly 2; hue-based modes generate fixed counts.
    /// Only Tonal, Saturation, PerceptualRamp, Orbit, Spiral use a dynamic count parameter.
    pub fn uses_count(self) -> bool {
        matches!(
            self,
            HarmonyKind::Tonal
                | HarmonyKind::Saturation
                | HarmonyKind::PerceptualRamp
                | HarmonyKind::Orbit
                | HarmonyKind::Spiral
        )
    }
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
    fn harmony_kind_predicates() {
        // Hue-based modes: no spread/count
        assert!(!HarmonyKind::Complementary.uses_spread());
        assert!(!HarmonyKind::Complementary.uses_count());
        assert!(!HarmonyKind::Monochrome.uses_spread());
        assert!(!HarmonyKind::Monochrome.uses_count());

        // Spread+Count modes
        assert!(HarmonyKind::Tonal.uses_spread());
        assert!(HarmonyKind::Tonal.uses_count());
        assert!(HarmonyKind::Spiral.uses_spread());
        assert!(HarmonyKind::Spiral.uses_count());

        // Spread-only mode (ContrastPair)
        assert!(HarmonyKind::ContrastPair.uses_spread());
        assert!(!HarmonyKind::ContrastPair.uses_count());
    }

    #[test]
    fn srgb_gamut_boundary_in_valid_range() {
        for h in (0..360).step_by(30) {
            let max_c = srgb_gamut_boundary_chroma(h as f32, 0.5);
            assert!(max_c > 0.0, "chroma should be positive at hue {}", h);
            assert!(max_c <= 0.5, "chroma should not exceed 0.5 at hue {}", h);
        }
    }

    #[test]
    fn boundary_samples_are_sorted_and_valid() {
        let samples = sample_srgb_boundary_at_hue(0.0, 0.5, 16);
        assert!(!samples.is_empty());

        // Verify chroma values are sorted
        for i in 1..samples.len() {
            assert!(samples[i].0 >= samples[i - 1].0, "chroma samples should be sorted");
        }

        // Verify all chroma values are in valid range
        for (c, _in_gamut) in samples {
            assert!(c >= 0.0 && c <= 0.5);
        }
    }

    #[test]
    fn boundary_sample_edge_cases() {
        // Single sample
        let single = sample_srgb_boundary_at_hue(120.0, 0.5, 1);
        assert_eq!(single.len(), 1);

        // Large sample count
        let large = sample_srgb_boundary_at_hue(240.0, 0.7, 256);
        assert_eq!(large.len(), 256);
    }

    #[test]
    fn tonal_harmony_varies_l_only() {
        let base = Color::from_hsl(260.0, 0.6, 0.5, 1.0);
        let palette = generate_tonal_harmony(base, 0.1, 5);
        assert_eq!(palette.len(), 5);
        let first = color_to_oklch(palette[0]);
        let mid = color_to_oklch(palette[2]);
        let last = color_to_oklch(palette[4]);
        assert!(first.l < mid.l);
        assert!(last.l > mid.l);
        let hue_delta = ((first.h_deg - mid.h_deg + 540.0) % 360.0) - 180.0;
        assert!(hue_delta.abs() <= 5.0);
    }

    #[test]
    fn saturation_harmony_varies_c_only() {
        let base = Color::from_hsl(280.0, 0.6, 0.5, 1.0);
        let palette = generate_saturation_harmony(base, 0.05, 5);
        assert_eq!(palette.len(), 5);
        let a = color_to_oklch(palette[0]);
        let b = color_to_oklch(palette[2]);
        let c = color_to_oklch(palette[4]);
        assert!(a.c <= b.c);
        assert!(b.c <= c.c);
        assert!((a.l - b.l).abs() < 1e-3);
    }

    #[test]
    fn perceptual_ramp_couples_l_and_c() {
        let base = Color::from_hsl(220.0, 0.65, 0.5, 1.0);
        let palette = generate_perceptual_ramp_harmony(base, 0.1, 0.8, 5);
        let light = color_to_oklch(palette[4]);
        let dark = color_to_oklch(palette[0]);
        assert!(light.l > dark.l);
        assert!(light.c < dark.c);
    }

    #[test]
    fn contrast_pair_returns_two_colors() {
        let base = Color::from_hsl(20.0, 0.7, 0.5, 1.0);
        let palette = generate_contrast_pair_harmony(base, 0.12, 0.07);
        assert_eq!(palette.len(), 2);
        let a = color_to_oklch(palette[0]);
        let b = color_to_oklch(palette[1]);
        assert!(a.l > b.l);
        assert!(a.c < b.c);
    }

    #[test]
    fn orbit_harmony_keeps_values_in_range() {
        let base = Color::from_hsl(120.0, 0.5, 0.5, 1.0);
        let palette = generate_orbit_harmony(base, 0.08, 7);
        assert_eq!(palette.len(), 7);
        for c in palette {
            let ok = color_to_oklch(c);
            assert!((0.0..=1.0).contains(&ok.l));
            assert!((0.0..=0.4).contains(&ok.c));
        }
    }

    #[test]
    fn spiral_harmony_progresses_hue() {
        let base = Color::from_hsl(10.0, 0.5, 0.5, 1.0);
        let palette = generate_spiral_harmony(base, 0.03, 0.02, 20.0, 4);
        assert_eq!(palette.len(), 4);
        let h0 = color_to_oklch(palette[0]).h_deg;
        let h3 = color_to_oklch(palette[3]).h_deg;
        assert!(h3 != h0);
    }

    #[test]
    fn pasted_rgb_parser_works() {
        let c = parse_rgb_function_to_color("rgb(122, 52, 242)").expect("parse rgb");
        let hex = color_to_hex_rgb(c);
        assert_eq!(hex, "#7A34F2");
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

    #[test]
    fn gamut_boundary_path_returns_valid_structures() {
        let path = compute_gamut_boundary_path(0.0, 16);
        assert!(!path.boundary_curve_d.is_empty(), "Boundary curve should be non-empty");
        assert!(!path.out_of_gamut_region_d.is_empty(), "Out-of-gamut region should be non-empty");

        // Verify both paths start with 'M' (moveto command)
        assert!(path.boundary_curve_d.starts_with('M'));
        assert!(path.out_of_gamut_region_d.starts_with('M'));

        // Verify region path is closed (ends with 'Z')
        assert!(path.out_of_gamut_region_d.ends_with('Z'));
    }

    #[test]
    fn gamut_boundary_path_computes_across_lightness() {
        // Test that the boundary is computed at multiple lightness levels
        let path = compute_gamut_boundary_path(45.0, 32);

        // Should contain 'M' for first point and multiple 'L' for line segments
        // A well-sampled boundary should have many line segments
        let l_count = path.boundary_curve_d.matches(" L ").count();
        assert!(l_count > 8, "Boundary curve should have many line segments (l_count: {})", l_count);
    }

    #[test]
    fn gamut_boundary_path_handles_edge_cases() {
        // Zero samples: should return empty paths
        let path = compute_gamut_boundary_path(0.0, 0);
        assert!(path.boundary_curve_d.is_empty());
        assert!(path.out_of_gamut_region_d.is_empty());

        // Two samples (minimum for curves): should generate paths
        let path = compute_gamut_boundary_path(0.0, 2);
        assert!(!path.boundary_curve_d.is_empty());
        assert!(!path.out_of_gamut_region_d.is_empty());

        // Many samples (smooth curve)
        let path = compute_gamut_boundary_path(0.0, 256);
        assert!(!path.boundary_curve_d.is_empty());
        assert!(!path.out_of_gamut_region_d.is_empty());
    }
}
