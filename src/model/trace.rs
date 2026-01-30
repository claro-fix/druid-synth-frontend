use serde::{Deserialize, Serialize};
use south_north::style::{BlendMode, Color};

use crate::core::{ThetaPreset, SD};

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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
    Custom,
}

impl Default for TraceThetaPreset {
    fn default() -> Self {
        TraceThetaPreset::Entire
    }
}

impl TraceThetaPreset {
    pub fn as_theta_preset(&self) -> Option<ThetaPreset> {
        match self {
            TraceThetaPreset::A => Some(ThetaPreset::A),
            TraceThetaPreset::B => Some(ThetaPreset::B),
            TraceThetaPreset::C => Some(ThetaPreset::C),
            TraceThetaPreset::D => Some(ThetaPreset::D),
            TraceThetaPreset::E => Some(ThetaPreset::E),
            TraceThetaPreset::F => Some(ThetaPreset::F),
            TraceThetaPreset::G => Some(ThetaPreset::G),
            TraceThetaPreset::H => Some(ThetaPreset::H),
            TraceThetaPreset::Entire => Some(ThetaPreset::Entire),
            TraceThetaPreset::Left => Some(ThetaPreset::Left),
            TraceThetaPreset::LeftOuter => Some(ThetaPreset::LeftOuter),
            TraceThetaPreset::LeftInner => Some(ThetaPreset::LeftInner),
            TraceThetaPreset::Right => Some(ThetaPreset::Right),
            TraceThetaPreset::RightInner => Some(ThetaPreset::RightInner),
            TraceThetaPreset::RightOuter => Some(ThetaPreset::RightOuter),
            TraceThetaPreset::Custom => None,
        }
    }

    pub fn from_theta_preset(preset: ThetaPreset) -> Self {
        match preset {
            ThetaPreset::A => TraceThetaPreset::A,
            ThetaPreset::B => TraceThetaPreset::B,
            ThetaPreset::C => TraceThetaPreset::C,
            ThetaPreset::D => TraceThetaPreset::D,
            ThetaPreset::E => TraceThetaPreset::E,
            ThetaPreset::F => TraceThetaPreset::F,
            ThetaPreset::G => TraceThetaPreset::G,
            ThetaPreset::H => TraceThetaPreset::H,
            ThetaPreset::Entire => TraceThetaPreset::Entire,
            ThetaPreset::Left => TraceThetaPreset::Left,
            ThetaPreset::LeftOuter => TraceThetaPreset::LeftOuter,
            ThetaPreset::LeftInner => TraceThetaPreset::LeftInner,
            ThetaPreset::Right => TraceThetaPreset::Right,
            ThetaPreset::RightInner => TraceThetaPreset::RightInner,
            ThetaPreset::RightOuter => TraceThetaPreset::RightOuter,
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
    use crate::theta::THETA_PRESET_CATALOG;
    use crate::core::theta_preset_window;
    use crate::theta::match_theta_window;

    #[test]
    fn trace_theta_preset_roundtrip_and_match_with_epsilon() {
        let eps = 0.001;
        for &preset in THETA_PRESET_CATALOG.iter() {
            // Roundtrip: from_theta_preset -> as_theta_preset
            let ttp = TraceThetaPreset::from_theta_preset(preset);
            assert_eq!(ttp.as_theta_preset(), Some(preset));

            // Match by preset window using the allowed epsilon.
            let (minv, maxv) = theta_preset_window(preset);
            let matched = match_theta_window(minv, maxv, eps);
            assert_eq!(matched, Some(preset), "preset {:?} failed to match window", preset);
        }
    }
}
