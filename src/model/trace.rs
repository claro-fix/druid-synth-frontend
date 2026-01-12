use serde::{Deserialize, Serialize};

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
    FullSdFull,
    HalfSd,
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
        }
    }
}
