use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TraceState {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub effects: usize,
}

impl TraceState {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self { id: id.into(), name: name.into(), effects: 0 }
    }
}

impl Default for TraceState {
    fn default() -> Self {
        Self::new("trace-1", "Trace 1")
    }
}

fn default_traces() -> Vec<TraceState> {
    vec![TraceState::default()]
}

/// UI-only metadata for CanvasEntry selection and labeling.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayerMeta {
    pub id: String,
    pub name: String,
    pub visible: bool,
    #[serde(default = "default_traces")]
    pub traces: Vec<TraceState>,
}

impl LayerMeta {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self { id: id.into(), name: name.into(), visible: true, traces: default_traces() }
    }

    pub fn default_traces() -> Vec<TraceState> {
        default_traces()
    }
}
