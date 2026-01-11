use serde::{Deserialize, Serialize};

/// UI-only metadata for CanvasEntry selection and labeling.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayerMeta {
    pub id: String,
    pub name: String,
    pub visible: bool,
}

impl LayerMeta {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self { id: id.into(), name: name.into(), visible: true }
    }
}
