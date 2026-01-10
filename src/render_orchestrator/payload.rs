use pf_synth_shared::{CanvasDocument, DEFAULT_THETA_SAMPLES, PfSynthPreset};
use sha2::{Digest, Sha256};
use south_north::canvas::ThetaSpec;
use south_north::pf_synth::core::PfSynthArgs;
use crate::model::layer_meta::LayerMeta;

use crate::core::{apply_mute, domain_to_window, RenderSize, Params, SD};

/// Immutable payload used for hashing and dispatching renders.
#[derive(Clone, Debug)]
pub struct RenderPayload {
    pub doc: CanvasDocument,
    pub size: RenderSize,
    pub include_label: bool,
}

/// Build a single-entry CanvasDocument snapshot from current editor state.
pub fn build_canvas_document(
    preset: &PfSynthPreset,
    activations: &[f32],
    muted: &[bool],
    domain_mode: &crate::core::DomainMode,
    r_bias_px: f64,
    r_scale_px: f64,
    size: RenderSize,
) -> CanvasDocument {
    let effective = apply_mute(activations, muted);
    let (theta_min, theta_max) = domain_to_window(domain_mode);
    let theta = ThetaSpec::path(theta_min, theta_max, DEFAULT_THETA_SAMPLES);
    let args = PfSynthArgs {
        v: effective.iter().map(|&x| x as f64).collect(),
        l: None,
        c: 1,
        y_alpha: preset.yarn.alpha as f64,
        y_beta: preset.yarn.beta as f64,
        e_alpha: preset.evolution.alpha as f64,
        e_beta: preset.evolution.beta as f64,
        r_bias_px,
        r_scale_px,
    };
    CanvasDocument::single_entry_with_theta(args, size.pixels(), theta)
}

/// Convert a CanvasDocument into render Params (single-layer compatibility shim).
pub fn params_from_document(doc: &CanvasDocument) -> Option<Params> {
    let entry = doc.entries.first()?;
    let args = &entry.args;
    Some(Params {
        v: args.v.clone(),
        c: args.c,
        y_alpha: args.y_alpha,
        y_beta: args.y_beta,
        e_alpha: args.e_alpha,
        e_beta: args.e_beta,
        r_bias_px: args.r_bias_px,
        r_scale_px: args.r_scale_px,
        theta_domain: SD,
    })
}

/// Filter entries by visibility metadata, preserving canvas size and version.
pub fn filter_visible_entries(doc: &CanvasDocument, metas: &[LayerMeta]) -> CanvasDocument {
    let entries: Vec<_> = doc
        .entries
        .iter()
        .zip(metas.iter())
        .filter_map(|(e, m)| if m.visible { Some(e.clone()) } else { None })
        .collect();
    if entries.is_empty() {
        return doc.clone();
    }
    CanvasDocument { version: doc.version.clone(), canvas_size: doc.canvas_size, entries }
}

/// Deterministic hash for caching and deduplication.
pub fn hash_render_payload(payload: &RenderPayload) -> Result<String, String> {
    let doc_hash = payload.doc.hash_hex()?;
    let mut hasher = Sha256::new();
    hasher.update(doc_hash.as_bytes());
    hasher.update(payload.size.pixels().to_le_bytes());
    hasher.update([payload.include_label as u8]);
    Ok(hex::encode(hasher.finalize()))
}
