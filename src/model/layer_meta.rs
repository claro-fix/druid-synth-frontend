use serde::{Deserialize, Serialize};
use south_north::style::{BlendMode, Color};

use crate::core::{theta_preset_window, ThetaPreset};
use crate::model::fx::FxBoxState;
use crate::model::trace::{ShadingPreset, TraceRenderMode, TraceState, TraceThetaPreset};

// Default single-trace palette entry used for the seeded layer.
const SEEDED_TRACE_COLORS: [Color; 1] = [Color::new(0.26, 0.78, 0.96, 1.0)];

fn default_traces() -> Vec<TraceState> {
    let (tmin, tmax) = theta_preset_window(ThetaPreset::Entire);
    let color = SEEDED_TRACE_COLORS[0];
    let mut trace = TraceState::default();
    trace.id = 1;
    trace.theta_start = tmin;
    trace.theta_end = tmax;
    trace.theta_preset = TraceThetaPreset::from_theta_preset(ThetaPreset::Entire);
    trace.render_mode = TraceRenderMode::Stroke;
    trace.shading = ShadingPreset::None;
    trace.fill = false;
    trace.stroke_color = color;
    trace.stroke_width = 1.0;
    trace.fill_color = Color::new(color.r, color.g, color.b, 0.35);
    trace.fill_alpha = 0.35;
    trace.blend_mode = None;
    vec![trace]
}

fn default_fx_chain() -> Vec<FxBoxState> {
    vec![FxBoxState::replicator_identity()]
}

/// UI-only metadata for CanvasEntry selection and labeling.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LayerMeta {
    pub id: String,
    pub name: String,
    pub visible: bool,
    #[serde(default = "default_traces")]
    pub traces: Vec<TraceState>,
    #[serde(default = "default_fx_chain")]
    pub fx_chain: Vec<FxBoxState>,
    #[serde(default = "default_blend_mode")]
    pub blend_mode: BlendMode,
}

fn default_blend_mode() -> BlendMode {
    BlendMode::Normal
}

impl LayerMeta {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        let mut meta =
            Self { id: id.into(), name: name.into(), visible: true, traces: default_traces(), fx_chain: default_fx_chain(), blend_mode: default_blend_mode() };
        meta.ensure_replicator_head();
        meta
    }

    pub fn default_traces() -> Vec<TraceState> {
        default_traces()
    }

    pub fn ensure_replicator_head(&mut self) {
        if let Some(FxBoxState::Replicator { .. }) = self.fx_chain.first() {
            return;
        }
        if self.fx_chain.is_empty() {
            self.fx_chain.push(FxBoxState::replicator_identity());
        } else {
            self.fx_chain.insert(0, FxBoxState::replicator_identity());
        }
    }
}
