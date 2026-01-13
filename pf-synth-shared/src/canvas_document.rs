use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use south_north::canvas::{CanvasEntry, PlacementSpec, StyleSpec, ThetaSpec};
use south_north::pf_synth::core::PfSynthArgs;
use south_north::math::SD;
use crate::{Activation, PfSynthPreset};

/// Default theta sample count for synthesized single-entry documents.
pub const DEFAULT_THETA_SAMPLES: usize = 1 << 12;

/// Serializable document for layered PF Synth canvases.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanvasDocument {
    pub version: String,
    pub canvas_size: (u32, u32),
    pub entries: Vec<CanvasEntry>,
}

impl CanvasDocument {
    /// Create a single-entry document from PfSynthArgs with default placement/style/theta.
    pub fn single_entry(args: PfSynthArgs, canvas_px: u32) -> Self {
        let entry = CanvasEntry {
            args,
            theta: ThetaSpec::path(-SD, SD, DEFAULT_THETA_SAMPLES),
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: canvas_px as f64, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        Self { version: "1.0".into(), canvas_size: (canvas_px, canvas_px), entries: vec![entry] }
    }

    /// Create a single-entry document with an explicit theta range.
    pub fn single_entry_with_theta(args: PfSynthArgs, canvas_px: u32, theta: ThetaSpec) -> Self {
        let entry = CanvasEntry {
            args,
            theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: canvas_px as f64, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        Self { version: "1.0".into(), canvas_size: (canvas_px, canvas_px), entries: vec![entry] }
    }

    /// Legacy adapter: wrap a PfSynthPreset (activation/evol/yarn) into a single CanvasEntry.
    ///
    /// Defaults:
    /// - theta: full shadow domain [-SD, SD] with DEFAULT_SAMPLES samples.
    /// - placement: centered, rotation 0, output_size = canvas_px.
    /// - style: StyleSpec::default().
    pub fn from_preset(preset: &PfSynthPreset, canvas_px: u32) -> Self {
        let args = preset_to_args(preset, canvas_px as f64);
        Self::single_entry(args, canvas_px)
    }

    /// Compute a deterministic SHA-256 hex over the document contents.
    pub fn hash_hex(&self) -> Result<String, String> {
        let bytes = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        let mut hasher = Sha256::new();
        hasher.update(bytes);
        Ok(hex::encode(hasher.finalize()))
    }
}

fn preset_to_args(preset: &PfSynthPreset, r_scale_px: f64) -> PfSynthArgs {
    let v: Vec<f64> = match &preset.activation {
        Activation::Binary { v } => v.iter().map(|&b| if b { 1.0 } else { 0.0 }).collect(),
        Activation::Counts { v } => v.iter().map(|&n| n as f64).collect(),
    };
    PfSynthArgs {
        v,
        l: None,
        c: 1,
        y_alpha: preset.yarn.alpha as f64,
        y_beta: preset.yarn.beta as f64,
        e_alpha: preset.evolution.alpha as f64,
        e_beta: preset.evolution.beta as f64,
        r_bias_px: 0.0,
        r_scale_px,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_json_preserves_fields() {
        let args =
            PfSynthArgs { v: vec![0.0, 1.5, -2.0], l: None, c: 1, y_alpha: 0.5, y_beta: 1.25, e_alpha: 2.0, e_beta: 0.75, r_bias_px: 10.0, r_scale_px: 640.0 };
        let theta = ThetaSpec::path(-SD * 0.5, SD * 0.5, DEFAULT_THETA_SAMPLES);
        let doc = CanvasDocument::single_entry_with_theta(args, 512, theta);
        let json = serde_json::to_string(&doc).expect("serialize");
        let back: CanvasDocument = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back.canvas_size, (512, 512));
        assert_eq!(back.entries.len(), 1);
        assert_eq!(back.entries[0].args.v.len(), 3);
        assert_eq!(back.entries[0].args.v[1], 1.5);
        assert_eq!(back.entries[0].args.y_beta, 1.25);
        assert_eq!(back.entries[0].args.e_beta, 0.75);
        assert_eq!(back.entries[0].args.r_scale_px, 640.0);
    }

    #[test]
    fn round_trip_preserves_non_square_canvas_size() {
        let args = PfSynthArgs { v: vec![1.0], l: None, c: 1, y_alpha: 1.0, y_beta: 1.0, e_alpha: 1.0, e_beta: 1.0, r_bias_px: 0.0, r_scale_px: 1080.0 };
        let theta = ThetaSpec::path(-SD, SD, DEFAULT_THETA_SAMPLES);
        let mut doc = CanvasDocument::single_entry_with_theta(args, 1080, theta);
        doc.canvas_size = (1920, 1080);
        if let Some(entry) = doc.entries.first_mut() {
            entry.placement.output_size = 1080.0;
        }
        let json = serde_json::to_string(&doc).expect("serialize");
        let back: CanvasDocument = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back.canvas_size, (1920, 1080));
        assert_eq!(back.entries.first().unwrap().placement.output_size, 1080.0);
    }
}
