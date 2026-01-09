use serde::{Deserialize, Serialize};
use std::num::NonZeroU32;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Activation {
    Binary { v: Vec<bool> },
    Counts { v: Vec<u32> },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct Pair {
    pub alpha: f32,
    pub beta: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PfSynthPreset {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub activation: Activation,
    pub evolution: Pair,
    pub yarn: Pair,
    pub resolution: NonZeroU32,
    pub expected_l_len: usize,
    pub version: u32,
}
