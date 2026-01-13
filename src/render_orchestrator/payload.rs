use pf_synth_shared::{CanvasDocument, DEFAULT_THETA_SAMPLES, PfSynthPreset};
use serde_json::json;
use sha2::{Digest, Sha256};
use south_north::canvas::{CanvasFill, ThetaSpec};
use south_north::pf_synth::core::PfSynthArgs;
use south_north::style::{PathCap, PathJoin, Stroke};
use crate::model::layer_meta::LayerMeta;
use crate::model::trace::{ShadingPreset, TraceRenderMode};

use crate::core::{apply_mute, domain_to_window, RenderSize, Params, SD};

/// Immutable payload used for hashing and dispatching renders.
#[derive(Clone, Debug)]
pub struct RenderPayload {
    pub doc: CanvasDocument,
    pub size: RenderSize,
    pub include_label: bool,
}

/// Compose a deterministic cache key from split hashes and render sizing flags.
pub fn cache_key(geom_hash: &str, style_hash: &str, size_px: u32, include_label: bool) -> String {
    format!("{}::{}::{}::{}", geom_hash, style_hash, size_px, include_label as u8)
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
    let entries: Vec<_> = doc.entries.iter().zip(metas.iter()).filter_map(|(e, m)| if m.visible { Some(e.clone()) } else { None }).collect();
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

/// Deterministic geometry-only hash (theta, placement, args, canvas size/version).
pub fn hash_geometry(payload: &RenderPayload) -> Result<String, String> {
    let entries: Vec<_> = payload
        .doc
        .entries
        .iter()
        .map(|e| {
            json!({
                "args": e.args,
                "theta": e.theta,
                "placement": e.placement,
            })
        })
        .collect();
    let value = json!({
        "version": payload.doc.version,
        "canvas_size": payload.doc.canvas_size,
        "entries": entries,
    });
    let mut hasher = Sha256::new();
    hasher.update(serde_json::to_vec(&value).map_err(|e| e.to_string())?);
    Ok(hex::encode(hasher.finalize()))
}

/// Deterministic style-only hash (style, z/visibility; excludes geometry).
pub fn hash_style(payload: &RenderPayload) -> Result<String, String> {
    let entries: Vec<_> = payload
        .doc
        .entries
        .iter()
        .map(|e| {
            json!({
                "style": e.style,
            })
        })
        .collect();
    let value = json!({
        "version": payload.doc.version,
        "canvas_size": payload.doc.canvas_size,
        "entries": entries,
        "include_label": payload.include_label,
    });
    let mut hasher = Sha256::new();
    hasher.update(serde_json::to_vec(&value).map_err(|e| e.to_string())?);
    Ok(hex::encode(hasher.finalize()))
}

/// Assemble a render payload from UI state (muted activations already applied).
/// Apply activations/mute and visibility before dispatching to orchestrator.
pub fn apply_activations_and_visibility(doc: &CanvasDocument, metas: &[LayerMeta], activations: &[f32], muted: &[bool]) -> CanvasDocument {
    let effective = apply_mute(activations, muted);
    let effective_v: Vec<f64> = effective.iter().map(|&x| x as f64).collect();

    let mut doc_clone = doc.clone();
    for entry in doc_clone.entries.iter_mut() {
        entry.args.v = effective_v.clone();
    }

    let mut entries = Vec::new();
    for (idx, entry) in doc_clone.entries.iter().enumerate() {
        let meta = match metas.get(idx) {
            Some(m) => m,
            None => {
                entries.push(entry.clone());
                continue;
            }
        };

        if !meta.visible {
            continue;
        }

        let traces = if meta.traces.is_empty() { LayerMeta::default_traces() } else { meta.traces.clone() };
        for trace in traces {
            let mut traced_entry = entry.clone();
            traced_entry.theta = match trace.render_mode {
                TraceRenderMode::Stroke => ThetaSpec::path(trace.theta_start, trace.theta_end, traced_entry.theta.samples),
                TraceRenderMode::Points => ThetaSpec::points(trace.theta_start, trace.theta_end, traced_entry.theta.samples),
            };

            let mut style = traced_entry.style.clone();
            style.stroke = (trace.stroke_width > 0.0).then(|| Stroke::new(trace.stroke_width, trace.stroke_color));
            style.fill = match trace.render_mode {
                TraceRenderMode::Points => CanvasFill::flat_with_alpha(trace.stroke_color, 1.0),
                TraceRenderMode::Stroke if trace.fill => CanvasFill::flat_with_alpha(trace.fill_color, trace.fill_alpha),
                _ => CanvasFill::Stroke,
            };

            match trace.shading {
                ShadingPreset::Soft => {
                    style.path_join = PathJoin::Round;
                    style.line_cap = PathCap::Round;
                }
                ShadingPreset::Hard => {
                    style.path_join = PathJoin::Bevel;
                    style.line_cap = PathCap::Square;
                }
                ShadingPreset::None => {
                    style.path_join = PathJoin::Miter;
                    style.line_cap = PathCap::Butt;
                }
            }

            style.blend_mode = trace.blend_mode.unwrap_or(meta.blend_mode);
            traced_entry.style = style;
            entries.push(traced_entry);
        }
    }

    if entries.is_empty() {
        doc_clone
    } else {
        CanvasDocument { version: doc_clone.version.clone(), canvas_size: doc_clone.canvas_size, entries }
    }
}

/// Wrap a prebuilt document into a render payload (no mutation inside orchestrator).
pub fn assemble_payload(doc: CanvasDocument, size: RenderSize, include_label: bool) -> RenderPayload {
    RenderPayload { doc, size, include_label }
}

#[cfg(test)]
mod tests {
    use super::*;
    use south_north::canvas::{CanvasEntry, PlacementSpec, StyleSpec, ThetaSpec};
    use south_north::math::SD as SN_SD;
    use south_north::pf_synth::core::PfSynthArgs;
    use south_north::style::BlendMode;

    fn base_payload() -> RenderPayload {
        let args = PfSynthArgs::with_v(vec![0.0, 1.0]);
        let theta = ThetaSpec::path(-SN_SD, SN_SD, DEFAULT_THETA_SAMPLES);
        let entry = CanvasEntry {
            args,
            theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 512.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let doc = CanvasDocument { version: "1.0".into(), canvas_size: (512, 512), entries: vec![entry] };
        RenderPayload { doc, size: RenderSize::Px512, include_label: true }
    }

    #[test]
    fn style_only_change_keeps_geometry_hash() {
        let mut p1 = base_payload();
        let mut p2 = p1.clone();
        if let Some(entry) = p2.doc.entries.first_mut() {
            entry.style.blend_mode = BlendMode::Screen;
        }
        let g1 = hash_geometry(&p1).expect("geom hash ok");
        let g2 = hash_geometry(&p2).expect("geom hash ok");
        assert_eq!(g1, g2, "geometry hash unchanged by style tweaks");
        let s1 = hash_style(&p1).expect("style hash ok");
        let s2 = hash_style(&p2).expect("style hash ok");
        assert_ne!(s1, s2, "style hash changes when style changes");
    }

    #[test]
    fn geometry_change_preserves_style_hash() {
        let mut p1 = base_payload();
        let mut p2 = p1.clone();
        if let Some(entry) = p2.doc.entries.first_mut() {
            entry.args.v[0] = 2.0;
        }
        let g1 = hash_geometry(&p1).expect("geom hash ok");
        let g2 = hash_geometry(&p2).expect("geom hash ok");
        assert_ne!(g1, g2, "geometry hash should differ when args change");
        let s1 = hash_style(&p1).expect("style hash ok");
        let s2 = hash_style(&p2).expect("style hash ok");
        assert_eq!(s1, s2, "style hash should stay stable when geometry changes");
    }
}
