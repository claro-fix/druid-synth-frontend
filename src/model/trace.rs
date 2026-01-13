use serde::{Deserialize, Serialize};
use south_north::style::{BlendMode, Color};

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
    HalfSdLeft,
    HalfSdFull,
    HalfSdRight,
    FullSdLeft,
    FullSdFull,
    FullSdRight,
    Custom,
}

impl Default for TraceThetaPreset {
    fn default() -> Self {
        TraceThetaPreset::FullSdFull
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
    3.0
}

fn default_fill_color() -> Color {
    Color::new(1.0, 1.0, 1.0, 0.0)
}

fn default_fill_alpha() -> f32 {
    1.0
}

impl Default for TraceState {
    fn default() -> Self {
        Self {
            id: 1,
            theta_start: -std::f64::consts::PI * std::f64::consts::PI * std::f64::consts::PI,
            theta_end: std::f64::consts::PI * std::f64::consts::PI * std::f64::consts::PI,
            theta_preset: TraceThetaPreset::FullSdFull,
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
