use serde::{Deserialize, Serialize};
use south_north::style::{BlendMode, Color};

use crate::core::{SD, THETA_SEGMENT_WIDTH};
use crate::theta::{THETA_PRESET_CATALOG, match_theta_window};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum TraceThetaPreset {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    Entire,
    Left,
    LeftOuter,
    LeftInner,
    Right,
    RightInner,
    RightOuter,
    Custom(f64, f64),
}

impl Default for TraceThetaPreset {
    fn default() -> Self {
        TraceThetaPreset::Entire
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TraceRenderMode {
    Stroke,
    Points,
}

impl Default for TraceRenderMode {
    fn default() -> Self {
        TraceRenderMode::Stroke
    }
}

impl TraceThetaPreset {
    /// Return the canonical window for this preset, or `None` for `Custom`.
    pub fn window(&self) -> Option<(f64, f64)> {
        let start = -SD;
        let step = THETA_SEGMENT_WIDTH;
        match self {
            TraceThetaPreset::A => Some((start, start + step)),
            TraceThetaPreset::B => Some((start + step, start + step * 2.0)),
            TraceThetaPreset::C => Some((start + step * 2.0, start + step * 3.0)),
            TraceThetaPreset::D => Some((start + step * 3.0, start + step * 4.0)),
            TraceThetaPreset::E => Some((start + step * 4.0, start + step * 5.0)),
            TraceThetaPreset::F => Some((start + step * 5.0, start + step * 6.0)),
            TraceThetaPreset::G => Some((start + step * 6.0, start + step * 7.0)),
            TraceThetaPreset::H => Some((start + step * 7.0, start + step * 8.0)),
            TraceThetaPreset::Entire => Some((-SD, SD)),
            TraceThetaPreset::Left => Some((-SD, 0.0)),
            TraceThetaPreset::LeftOuter => Some((-SD, -SD * 0.5)),
            TraceThetaPreset::LeftInner => Some((-SD * 0.5, 0.0)),
            TraceThetaPreset::Right => Some((0.0, SD)),
            TraceThetaPreset::RightInner => Some((0.0, SD * 0.5)),
            TraceThetaPreset::RightOuter => Some((SD * 0.5, SD)),
            TraceThetaPreset::Custom(minv, maxv) => Some((*minv, *maxv)),
        }
    }

    /// Short code for persisted representation (A..H or extended name).
    pub fn code(&self) -> &'static str {
        match self {
            TraceThetaPreset::A => "A",
            TraceThetaPreset::B => "B",
            TraceThetaPreset::C => "C",
            TraceThetaPreset::D => "D",
            TraceThetaPreset::E => "E",
            TraceThetaPreset::F => "F",
            TraceThetaPreset::G => "G",
            TraceThetaPreset::H => "H",
            TraceThetaPreset::Entire => "Entire",
            TraceThetaPreset::Left => "Left",
            TraceThetaPreset::LeftOuter => "LeftOuter",
            TraceThetaPreset::LeftInner => "LeftInner",
            TraceThetaPreset::Right => "Right",
            TraceThetaPreset::RightInner => "RightInner",
            TraceThetaPreset::RightOuter => "RightOuter",
            TraceThetaPreset::Custom(..) => "Custom",
        }
    }

    /// Parse a code string into a `TraceThetaPreset` when possible.
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "A" => Some(TraceThetaPreset::A),
            "B" => Some(TraceThetaPreset::B),
            "C" => Some(TraceThetaPreset::C),
            "D" => Some(TraceThetaPreset::D),
            "E" => Some(TraceThetaPreset::E),
            "F" => Some(TraceThetaPreset::F),
            "G" => Some(TraceThetaPreset::G),
            "H" => Some(TraceThetaPreset::H),
            "Entire" => Some(TraceThetaPreset::Entire),
            "Left" => Some(TraceThetaPreset::Left),
            "LeftOuter" => Some(TraceThetaPreset::LeftOuter),
            "LeftInner" => Some(TraceThetaPreset::LeftInner),
            "Right" => Some(TraceThetaPreset::Right),
            "RightInner" => Some(TraceThetaPreset::RightInner),
            "RightOuter" => Some(TraceThetaPreset::RightOuter),
            _ => None,
        }
    }

    /// Match a numeric window to a known preset within absolute tolerance `eps`.
    pub fn match_window(minv: f64, maxv: f64, eps: f64) -> Option<Self> {
        match match_theta_window(minv, maxv, eps) {
            Some(p) => Some(p),
            None => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ShadingPreset {
    None,
    Soft,
    Hard,
}

impl Default for ShadingPreset {
    fn default() -> Self {
        ShadingPreset::None
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TraceState {
    pub id: u32,
    pub theta_start: f64,
    pub theta_end: f64,
    pub theta_preset: TraceThetaPreset,
    pub render_mode: TraceRenderMode,
    pub shading: ShadingPreset,
    pub fill: bool,
    #[serde(default = "default_stroke_color")]
    pub stroke_color: Color,
    #[serde(default = "default_stroke_width")]
    pub stroke_width: f32,
    #[serde(default = "default_fill_color")]
    pub fill_color: Color,
    #[serde(default = "default_fill_alpha")]
    pub fill_alpha: f32,
    #[serde(default)]
    pub blend_mode: Option<BlendMode>,
}

fn default_stroke_color() -> Color {
    Color::new(1.0, 1.0, 1.0, 1.0)
}

fn default_stroke_width() -> f32 {
    1.0
}

fn default_fill_color() -> Color {
    // Seed a visible alpha so newly toggled fills are not transparent
    Color::new(1.0, 1.0, 1.0, 0.35)
}

fn default_fill_alpha() -> f32 {
    0.35
}

impl Default for TraceState {
    fn default() -> Self {
        let (tmin, tmax) = (-SD, SD);
        Self {
            id: 1,
            theta_start: tmin,
            theta_end: tmax,
            theta_preset: TraceThetaPreset::Entire,
            render_mode: TraceRenderMode::Stroke,
            shading: ShadingPreset::None,
            fill: false,
            stroke_color: default_stroke_color(),
            stroke_width: default_stroke_width(),
            fill_color: default_fill_color(),
            fill_alpha: default_fill_alpha(),
            blend_mode: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theta::{THETA_PRESET_CATALOG, PRESET_MATCH_EPS};
    use crate::core::theta_preset_window;
    use crate::theta::match_theta_window;

    #[test]
    fn trace_theta_preset_roundtrip_and_match_with_epsilon() {
        let eps = PRESET_MATCH_EPS;
        for &preset in THETA_PRESET_CATALOG.iter() {
            // Roundtrip: code -> from_code
            let code = preset.code();
            assert_eq!(TraceThetaPreset::from_code(code), Some(preset));

            // Match by preset window using the allowed epsilon.
            let (minv, maxv) = theta_preset_window(preset);
            let matched = match_theta_window(minv, maxv, eps);
            assert_eq!(matched, Some(preset), "preset {:?} failed to match window", preset);
        }
    }

    #[test]
    fn trace_theta_preset_string_roundtrip_exact() {
        let eps = PRESET_MATCH_EPS;
        for &preset in THETA_PRESET_CATALOG.iter() {
            let (minv, maxv) = theta_preset_window(preset);
            let smin = format!("{}", minv);
            let smax = format!("{}", maxv);
            let pmin = smin.parse::<f64>().unwrap();
            let pmax = smax.parse::<f64>().unwrap();
            let matched = match_theta_window(pmin, pmax, eps);
            assert_eq!(matched, Some(preset), "preset {:?} failed exact-string-roundtrip", preset);
        }
    }

    #[test]
    fn trace_theta_preset_string_roundtrip_formatted() {
        let eps = PRESET_MATCH_EPS;
        for &preset in THETA_PRESET_CATALOG.iter() {
            let (minv, maxv) = theta_preset_window(preset);
            let smin = format!("{:.6}", minv);
            let smax = format!("{:.6}", maxv);
            let pmin = smin.parse::<f64>().unwrap();
            let pmax = smax.parse::<f64>().unwrap();
            let matched = match_theta_window(pmin, pmax, eps);
            assert_eq!(matched, Some(preset), "preset {:?} failed formatted-string-roundtrip", preset);
        }
    }
}
