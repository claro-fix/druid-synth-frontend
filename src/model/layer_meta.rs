use serde::{Deserialize, Serialize};
use south_north::style::BlendMode;

use crate::model::fx::FxBoxState;
use crate::model::trace::TraceState;

fn default_traces() -> Vec<TraceState> {
    vec![TraceState::default()]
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
