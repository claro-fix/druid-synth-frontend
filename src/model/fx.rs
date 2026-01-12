use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FxBoxState {
    Replicator { k: u32, ghost: bool, bypass: bool },
    Noop,
}

impl FxBoxState {
    pub fn replicator_identity() -> Self {
        FxBoxState::Replicator { k: 1, ghost: false, bypass: false }
    }
}
