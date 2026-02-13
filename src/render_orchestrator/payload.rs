use pf_synth_shared::{CanvasDocument, DEFAULT_THETA_SAMPLES, PfSynthPreset};
use serde_json::json;
use sha2::{Digest, Sha256};
use south_north::canvas::{CanvasFill, ThetaSpec};
use south_north::pf_synth::core::PfSynthArgs;
use south_north::style::{PathCap, PathJoin, Stroke};
use crate::model::fx::FxBoxState;
use crate::model::layer_meta::LayerMeta;
use crate::model::trace::{ShadingPreset, TraceRenderMode, TraceThetaPreset};
use crate::validation::{validate_c, C_MIN};

use crate::core::{apply_mute, domain_to_window, Params, RenderSize, SD};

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
    c: u32,
    size: RenderSize,
) -> CanvasDocument {
    let effective = apply_mute(activations, muted);
    let (theta_min, theta_max) = domain_to_window(domain_mode);
    let theta = ThetaSpec::path(theta_min, theta_max, DEFAULT_THETA_SAMPLES);
    let c_val = validate_c(c).unwrap_or(C_MIN);
    let args = PfSynthArgs {
        v: effective.iter().map(|&x| x as f64).collect(),
        l: None,
        c: c_val,
        y_alpha: preset.yarn.alpha as f64,
        y_beta: preset.yarn.beta as f64,
        e_alpha: preset.evolution.alpha as f64,
        e_beta: preset.evolution.beta as f64,
        r_bias_px,
        r_scale_px,
    };
    CanvasDocument::single_entry_with_theta(args, size.pixels(), theta)
}

/// Resolve the theta window for a document, preferring entry slices and falling back to the domain mode when empty.
pub fn theta_window_from_entries(doc: &CanvasDocument, domain_mode: &crate::core::DomainMode) -> (f64, f64) {
    let mut iter = doc.entries.iter();
    let first = match iter.next() {
        Some(e) => e,
        None => return domain_to_window(domain_mode),
    };

    let mut minv = first.theta.start.min(first.theta.end);
    let mut maxv = first.theta.start.max(first.theta.end);

    for entry in iter {
        minv = minv.min(entry.theta.start.min(entry.theta.end));
        maxv = maxv.max(entry.theta.start.max(entry.theta.end));
    }

    (minv, maxv)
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

fn resolve_replicator(meta: &LayerMeta) -> (u32, bool) {
    meta.fx_chain
        .iter()
        .find_map(|fx| match fx {
            FxBoxState::Replicator { k, ghost, bypass } if !*bypass => Some((*k, *ghost)),
            _ => None,
        })
        .map(|(k_raw, ghost_raw)| {
            let k = k_raw.max(1);
            let ghost = ghost_raw && k > 1;
            (k, ghost)
        })
        .unwrap_or((1, false))
}

/// Expand traces into CanvasEntry list, applying activations, visibility, style mapping, and Replicator duplication.
pub fn expand_traces(doc: &CanvasDocument, metas: &[LayerMeta], activations: &[f32], muted: &[bool]) -> Vec<south_north::canvas::CanvasEntry> {
    let effective = apply_mute(activations, muted);
    let effective_v: Vec<f64> = effective.iter().map(|&x| x as f64).collect();

    let mut staged: Vec<(usize, usize, u32, south_north::canvas::CanvasEntry)> = Vec::new();
    for (idx, entry) in doc.entries.iter().enumerate() {
        let mut base_entry = entry.clone();
        base_entry.args.v = effective_v.clone();

        let meta = match metas.get(idx) {
            Some(m) => m,
            None => {
                staged.push((idx, 0, 0, base_entry));
                continue;
            }
        };

        if !meta.visible {
            continue;
        }

        let (replica_count, ghost_mode) = resolve_replicator(meta);
        let traces = if meta.traces.is_empty() { LayerMeta::default_traces() } else { meta.traces.clone() };
        for (trace_idx, trace) in traces.into_iter().enumerate() {
            let mut traced_entry = base_entry.clone();
            traced_entry.theta = match trace.render_mode {
                TraceRenderMode::Stroke => ThetaSpec::path(trace.theta_start, trace.theta_end, traced_entry.theta.samples),
                TraceRenderMode::Points => ThetaSpec::points(trace.theta_start, trace.theta_end, traced_entry.theta.samples),
            };

            let mut style = traced_entry.style.clone();
            let stroke_width = trace.stroke_width.max(0.0);
            style.stroke = (stroke_width > 0.0).then(|| Stroke::new(stroke_width, trace.stroke_color));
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

            for replica_idx in 0..replica_count {
                if ghost_mode && replica_idx == 0 {
                    continue;
                }
                staged.push((idx, trace_idx, replica_idx, traced_entry.clone()));
            }
        }
    }

    staged.sort_by_key(|(layer_idx, trace_idx, replica_idx, _)| (*layer_idx, *trace_idx, *replica_idx));
    staged.into_iter().map(|(_, _, _, entry)| entry).collect()
}

/// Assemble a render payload from UI state (muted activations already applied).
/// Apply activations/mute and visibility before dispatching to orchestrator.
pub fn apply_activations_and_visibility(doc: &CanvasDocument, metas: &[LayerMeta], activations: &[f32], muted: &[bool]) -> CanvasDocument {
    let entries = expand_traces(doc, metas, activations, muted);
    CanvasDocument { version: doc.version.clone(), canvas_size: doc.canvas_size, entries }
}

/// Wrap a prebuilt document into a render payload (no mutation inside orchestrator).
pub fn assemble_payload(doc: CanvasDocument, size: RenderSize, include_label: bool) -> RenderPayload {
    RenderPayload { doc, size, include_label }
}

#[cfg(test)]
mod tests {
    use super::*;
    use south_north::canvas::{CanvasEntry, PlacementSpec, RenderMode, StyleSpec, ThetaSpec};
    use south_north::math::SD as SN_SD;
    use south_north::pf_synth::core::PfSynthArgs;
    use south_north::style::{BlendMode, Color, PathCap, PathJoin};
    use crate::model::fx::FxBoxState;
    use crate::model::trace::{ShadingPreset, TraceRenderMode, TraceState};
    use crate::model::layer_meta::LayerMeta;
    use south_north::canvas::CanvasFill;
    use serde_json::Value;

    fn meta_with_single_trace(id: &str, name: &str) -> LayerMeta {
        let mut meta = LayerMeta::new(id, name);
        meta.traces = vec![TraceState::default()];
        meta
    }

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

    #[test]
    fn stroke_width_clamps_and_drops_when_zero_or_negative() {
        let args = PfSynthArgs::with_v(vec![1.0]);
        let theta = ThetaSpec::path(-SN_SD, SN_SD, DEFAULT_THETA_SAMPLES);
        let entry = CanvasEntry {
            args,
            theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 256.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let doc = CanvasDocument { version: "1.0".into(), canvas_size: (256, 256), entries: vec![entry] };

        let mut meta = meta_with_single_trace("layer-1", "Layer 1");
        if let Some(trace) = meta.traces.first_mut() {
            trace.stroke_width = -2.0;
        }
        let out = apply_activations_and_visibility(&doc, &[meta], &[1.0], &[false]);
        assert_eq!(out.entries.len(), 1);
        assert!(out.entries[0].style.stroke.is_none(), "stroke should be removed when width clamps to zero");
    }

    #[test]
    fn points_mode_sets_fill_from_stroke_color() {
        let args = PfSynthArgs::with_v(vec![1.0]);
        let theta = ThetaSpec::path(-SN_SD, SN_SD, DEFAULT_THETA_SAMPLES);
        let entry = CanvasEntry {
            args,
            theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 128.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let doc = CanvasDocument { version: "1.0".into(), canvas_size: (128, 128), entries: vec![entry] };

        let mut meta = meta_with_single_trace("layer-1", "Layer 1");
        if let Some(trace) = meta.traces.first_mut() {
            trace.render_mode = TraceRenderMode::Points;
            trace.stroke_color = Color::new(0.25, 0.5, 0.75, 0.6);
        }

        let out = apply_activations_and_visibility(&doc, &[meta], &[1.0], &[false]);
        assert_eq!(out.entries.len(), 1);
        match &out.entries[0].style.fill {
            CanvasFill::Flat { color, alpha } => {
                assert_eq!(color.r, 0.25);
                assert_eq!(color.g, 0.5);
                assert_eq!(color.b, 0.75);
                assert_eq!(color.a, 0.6);
                assert_eq!(*alpha, 1.0, "points fill alpha should be forced to 1.0 multiplier");
            }
            other => panic!("unexpected fill for points mode: {:?}", other),
        }
    }

    #[test]
    fn trace_theta_overrides_base_entry() {
        let args = PfSynthArgs::with_v(vec![1.0]);
        let base_theta = ThetaSpec::path(-SN_SD, SN_SD, DEFAULT_THETA_SAMPLES);
        let entry = CanvasEntry {
            args,
            theta: base_theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 180.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let doc = CanvasDocument { version: "1.0".into(), canvas_size: (180, 180), entries: vec![entry] };

        let mut meta = meta_with_single_trace("layer-1", "Layer 1");
        if let Some(trace) = meta.traces.first_mut() {
            trace.theta_start = -1.25;
            trace.theta_end = 0.75;
            trace.render_mode = TraceRenderMode::Stroke;
        }

        let out = apply_activations_and_visibility(&doc, &[meta], &[1.0], &[false]);
        assert_eq!(out.entries.len(), 1);
        let theta = &out.entries[0].theta;
        assert!((theta.start + 1.25).abs() < 1e-6, "theta_start should come from trace");
        assert!((theta.end - 0.75).abs() < 1e-6, "theta_end should come from trace");
        assert_eq!(theta.mode, RenderMode::Path);
    }

    #[test]
    fn invisible_layer_drops_entries() {
        let args = PfSynthArgs::with_v(vec![1.0]);
        let theta = ThetaSpec::path(-SN_SD, SN_SD, DEFAULT_THETA_SAMPLES);
        let entry = CanvasEntry {
            args,
            theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 64.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let doc = CanvasDocument { version: "1.0".into(), canvas_size: (64, 64), entries: vec![entry] };

        let mut meta = meta_with_single_trace("layer-1", "Layer 1");
        meta.visible = false;

        let out = apply_activations_and_visibility(&doc, &[meta], &[1.0], &[false]);
        assert!(out.entries.is_empty(), "invisible layer should drop entries");
    }

    #[test]
    fn shading_and_blend_mapping_applied() {
        let args = PfSynthArgs::with_v(vec![1.0]);
        let theta = ThetaSpec::path(-SN_SD, SN_SD, DEFAULT_THETA_SAMPLES);
        let entry = CanvasEntry {
            args,
            theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 200.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let doc = CanvasDocument { version: "1.0".into(), canvas_size: (200, 200), entries: vec![entry] };

        let mut meta = meta_with_single_trace("layer-1", "Layer 1");
        meta.blend_mode = BlendMode::Screen;
        if let Some(trace) = meta.traces.first_mut() {
            trace.shading = ShadingPreset::Soft;
            trace.blend_mode = Some(BlendMode::Multiply);
        }

        let out = apply_activations_and_visibility(&doc, &[meta], &[1.0], &[false]);
        assert_eq!(out.entries.len(), 1);
        let style = &out.entries[0].style;
        assert_eq!(style.blend_mode, BlendMode::Multiply, "trace blend overrides layer blend");
        assert_eq!(style.path_join, PathJoin::Round);
        assert_eq!(style.line_cap, PathCap::Round);
    }

    #[test]
    fn ordering_is_layer_then_trace() {
        let args = PfSynthArgs::with_v(vec![1.0]);
        let theta = ThetaSpec::path(-SN_SD, SN_SD, DEFAULT_THETA_SAMPLES);
        let entry = CanvasEntry {
            args,
            theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 100.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let doc = CanvasDocument { version: "1.0".into(), canvas_size: (100, 100), entries: vec![entry.clone(), entry.clone()] };

        let mut meta1 = LayerMeta::new("layer-1", "Layer 1");
        let mut t1 = TraceState::default();
        t1.theta_start = -1.0;
        t1.theta_end = 1.0;
        meta1.traces = vec![t1];

        let mut meta2 = LayerMeta::new("layer-2", "Layer 2");
        let mut t2a = TraceState::default();
        t2a.theta_start = 2.0;
        t2a.theta_end = 3.0;
        let mut t2b = TraceState::default();
        t2b.theta_start = 4.0;
        t2b.theta_end = 5.0;
        meta2.traces = vec![t2a, t2b];

        let entries = expand_traces(&doc, &[meta1, meta2], &[1.0], &[false]);
        let starts: Vec<f64> = entries.iter().map(|e| e.theta.start).collect();
        assert_eq!(starts, vec![-1.0, 2.0, 4.0]);
    }

    #[test]
    fn ordering_is_layer_trace_replica() {
        let args = PfSynthArgs::with_v(vec![1.0]);
        let theta = ThetaSpec::path(-SN_SD, SN_SD, DEFAULT_THETA_SAMPLES);
        let entry = CanvasEntry {
            args,
            theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 100.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let doc = CanvasDocument { version: "1.0".into(), canvas_size: (100, 100), entries: vec![entry] };

        let mut meta = LayerMeta::new("layer-1", "Layer 1");
        let mut t1 = TraceState::default();
        t1.theta_start = -1.0;
        t1.theta_end = 1.0;
        let mut t2 = TraceState::default();
        t2.theta_start = 2.0;
        t2.theta_end = 3.0;
        meta.traces = vec![t1, t2];
        meta.fx_chain = vec![FxBoxState::Replicator { k: 2, ghost: false, bypass: false }];

        let entries = apply_activations_and_visibility(&doc, &[meta], &[1.0], &[false]);
        let starts: Vec<f64> = entries.entries.iter().map(|e| e.theta.start).collect();
        assert_eq!(starts, vec![-1.0, -1.0, 2.0, 2.0], "layer -> trace -> replica ordering must be stable");
    }

    #[test]
    fn replicator_duplicates_entries_k_times() {
        let args = PfSynthArgs::with_v(vec![1.0]);
        let theta = ThetaSpec::path(-SN_SD, SN_SD, DEFAULT_THETA_SAMPLES);
        let entry = CanvasEntry {
            args,
            theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 96.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let doc = CanvasDocument { version: "1.0".into(), canvas_size: (96, 96), entries: vec![entry] };

        let mut meta = meta_with_single_trace("layer-1", "Layer 1");
        meta.fx_chain = vec![FxBoxState::Replicator { k: 3, ghost: false, bypass: false }];

        let out = apply_activations_and_visibility(&doc, &[meta], &[1.0], &[false]);
        assert_eq!(out.entries.len(), 3, "replicator should duplicate entries when k > 1");
    }

    #[test]
    fn ghost_true_applies_expected_style_behavior() {
        let args = PfSynthArgs::with_v(vec![1.0]);
        let theta = ThetaSpec::path(-SN_SD, SN_SD, DEFAULT_THETA_SAMPLES);
        let entry = CanvasEntry {
            args,
            theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 88.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let doc = CanvasDocument { version: "1.0".into(), canvas_size: (88, 88), entries: vec![entry] };

        let mut meta = meta_with_single_trace("layer-1", "Layer 1");
        if let Some(trace) = meta.traces.first_mut() {
            trace.fill = true;
            trace.fill_color = Color::new(0.2, 0.4, 0.6, 0.5);
            trace.fill_alpha = 0.75;
        }
        meta.fx_chain = vec![FxBoxState::Replicator { k: 4, ghost: true, bypass: false }];

        let out = apply_activations_and_visibility(&doc, &[meta], &[1.0], &[false]);
        assert_eq!(out.entries.len(), 3, "ghost=true should drop fundamental only when k>1");
        for entry in &out.entries {
            match &entry.style.fill {
                CanvasFill::Flat { alpha, .. } => {
                    assert_eq!(*alpha, 0.75, "fill alpha should pass through for replicas");
                }
                other => panic!("unexpected fill variant: {:?}", other),
            }
        }
    }

    #[test]
    fn render_doc_payload_carries_trace_styles() {
        let args = PfSynthArgs::with_v(vec![1.0]);
        let theta = ThetaSpec::path(-SN_SD * 0.5, SN_SD * 0.5, DEFAULT_THETA_SAMPLES);
        let entry = CanvasEntry {
            args,
            theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 256.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let doc = CanvasDocument { version: "1.0".into(), canvas_size: (256, 256), entries: vec![entry] };

        let mut meta = LayerMeta::new("layer-1", "Layer 1");
        meta.blend_mode = BlendMode::Screen;
        meta.traces = vec![
            TraceState {
                id: 1,
                theta_start: -1.0,
                theta_end: 0.0,
                theta_preset: crate::model::trace::TraceThetaPreset::Custom(-1.0, 0.0),
                render_mode: TraceRenderMode::Stroke,
                shading: ShadingPreset::Soft,
                fill: true,
                stroke_color: Color::new(1.0, 0.0, 0.0, 1.0),
                stroke_width: 4.5,
                fill_color: Color::new(0.0, 1.0, 0.0, 0.8),
                fill_alpha: 0.6,
                blend_mode: Some(BlendMode::Overlay),
            },
            TraceState {
                id: 2,
                theta_start: 0.0,
                theta_end: 1.0,
                theta_preset: crate::model::trace::TraceThetaPreset::Custom(0.0, 1.0),
                render_mode: TraceRenderMode::Points,
                shading: ShadingPreset::None,
                fill: false,
                stroke_color: Color::new(0.0, 0.0, 1.0, 0.9),
                stroke_width: 2.0,
                fill_color: Color::new(1.0, 1.0, 0.0, 0.5),
                fill_alpha: 0.5,
                blend_mode: Some(BlendMode::Difference),
            },
        ];

        let out = apply_activations_and_visibility(&doc, &[meta], &[1.0], &[false]);
        assert_eq!(out.entries.len(), 2);
        let json: Value = serde_json::to_value(&out).expect("serialize canvas doc");
        let entries = json.get("entries").and_then(|v| v.as_array()).expect("entries array");
        assert_eq!(entries.len(), 2);

        let first_style = entries[0].get("style").expect("first style");
        assert_eq!(first_style.get("stroke").unwrap()["width"], Value::from(4.5));
        let first_stroke: Color = serde_json::from_value(first_style.get("stroke").unwrap()["color"].clone()).expect("first stroke color");
        assert!((first_stroke.r - 1.0).abs() < 1e-6);
        assert!((first_stroke.g - 0.0).abs() < 1e-6);
        assert!((first_stroke.b - 0.0).abs() < 1e-6);
        assert!((first_stroke.a - 1.0).abs() < 1e-6);
        let first_fill = first_style.get("fill").expect("first fill");
        let flat_fill = first_fill.get("Flat").expect("flat fill variant");
        let alpha = flat_fill.get("alpha").and_then(|v| v.as_f64()).expect("alpha present");
        assert!((alpha - 0.6).abs() < 1e-6, "fill alpha should survive serialization");
        assert_eq!(first_style.get("blend_mode"), Some(&Value::String("Overlay".into())));

        let second_style = entries[1].get("style").expect("second style");
        assert_eq!(second_style.get("stroke").unwrap()["width"], Value::from(2.0));
        let second_stroke: Color = serde_json::from_value(second_style.get("stroke").unwrap()["color"].clone()).expect("second stroke color");
        assert!((second_stroke.r - 0.0).abs() < 1e-6);
        assert!((second_stroke.g - 0.0).abs() < 1e-6);
        assert!((second_stroke.b - 1.0).abs() < 1e-6);
        assert!((second_stroke.a - 0.9).abs() < 1e-6);
        assert_eq!(second_style.get("blend_mode"), Some(&Value::String("Difference".into())));
        let second_fill = second_style.get("fill").expect("second fill");
        let flat_fill = second_fill.get("Flat").expect("flat fill variant");
        let alpha = flat_fill.get("alpha").and_then(|v| v.as_f64()).expect("alpha present");
        assert!((alpha - 1.0).abs() < 1e-6, "points mode should force alpha to 1.0");
        let flat_color: Color = serde_json::from_value(flat_fill.get("color").cloned().expect("flat fill color")).expect("flat fill color decode");
        assert!((flat_color.b - 1.0).abs() < 1e-6, "flat fill should reuse stroke color for points mode");
        assert!((flat_color.a - 0.9).abs() < 1e-6, "fill color alpha should match stroke alpha in points mode");
    }

    #[test]
    fn k1_ghost_policy_is_stable() {
        let args = PfSynthArgs::with_v(vec![1.0]);
        let theta = ThetaSpec::path(-SN_SD, SN_SD, DEFAULT_THETA_SAMPLES);
        let entry = CanvasEntry {
            args,
            theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 72.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let doc = CanvasDocument { version: "1.0".into(), canvas_size: (72, 72), entries: vec![entry] };

        let mut meta = meta_with_single_trace("layer-1", "Layer 1");
        meta.fx_chain = vec![FxBoxState::Replicator { k: 1, ghost: true, bypass: false }];

        let out = apply_activations_and_visibility(&doc, &[meta], &[1.0], &[false]);
        assert_eq!(out.entries.len(), 1, "ghost should be ignored when k==1 to avoid empty docs");
    }

    #[test]
    fn replica_order_is_stable() {
        let args = PfSynthArgs::with_v(vec![1.0]);
        let theta = ThetaSpec::path(-SN_SD, SN_SD, DEFAULT_THETA_SAMPLES);
        let entry = CanvasEntry {
            args,
            theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 84.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let doc = CanvasDocument { version: "1.0".into(), canvas_size: (84, 84), entries: vec![entry.clone(), entry.clone()] };

        let mut meta1 = LayerMeta::new("layer-1", "Layer 1");
        let mut t1 = TraceState::default();
        t1.theta_start = -1.0;
        t1.theta_end = 1.0;
        meta1.traces = vec![t1];
        meta1.fx_chain = vec![FxBoxState::Replicator { k: 2, ghost: false, bypass: false }];

        let mut meta2 = LayerMeta::new("layer-2", "Layer 2");
        let mut t2a = TraceState::default();
        t2a.theta_start = 2.0;
        t2a.theta_end = 3.0;
        let mut t2b = TraceState::default();
        t2b.theta_start = 4.0;
        t2b.theta_end = 5.0;
        meta2.traces = vec![t2a, t2b];
        meta2.fx_chain = vec![FxBoxState::Replicator { k: 2, ghost: false, bypass: false }];

        let entries = apply_activations_and_visibility(&doc, &[meta1, meta2], &[1.0], &[false]);
        let starts: Vec<f64> = entries.entries.iter().map(|e| e.theta.start).collect();
        assert_eq!(starts, vec![-1.0, -1.0, 2.0, 2.0, 4.0, 4.0]);
    }

    #[test]
    fn document_hash_changes_on_style_change() {
        let mut p1 = base_payload();
        let mut p2 = p1.clone();
        if let Some(entry) = p2.doc.entries.first_mut() {
            entry.style.blend_mode = BlendMode::Screen;
        }
        let h1 = hash_render_payload(&p1).expect("hash ok");
        let h2 = hash_render_payload(&p2).expect("hash ok");
        assert_ne!(h1, h2, "full payload hash should change when style changes");
    }

    #[test]
    fn serialization_round_trip_preserves_order() {
        let args = PfSynthArgs::with_v(vec![1.0]);
        let theta = ThetaSpec::path(-SN_SD, SN_SD, DEFAULT_THETA_SAMPLES);
        let entry = CanvasEntry {
            args,
            theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 90.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let doc = CanvasDocument { version: "1.0".into(), canvas_size: (90, 90), entries: vec![entry] };

        let mut meta = LayerMeta::new("layer-1", "Layer 1");
        let mut t1 = TraceState::default();
        t1.theta_start = -2.0;
        t1.theta_end = -1.0;
        let mut t2 = TraceState::default();
        t2.theta_start = 0.5;
        t2.theta_end = 1.5;
        meta.traces = vec![t1, t2];
        meta.fx_chain = vec![FxBoxState::Replicator { k: 2, ghost: false, bypass: false }];

        let expanded = apply_activations_and_visibility(&doc, &[meta], &[1.0], &[false]);
        let starts_before: Vec<f64> = expanded.entries.iter().map(|e| e.theta.start).collect();

        let serialized = serde_json::to_string(&expanded).expect("serialize doc");
        let round_trip: CanvasDocument = serde_json::from_str(&serialized).expect("deserialize doc");
        let starts_after: Vec<f64> = round_trip.entries.iter().map(|e| e.theta.start).collect();

        assert_eq!(starts_before, starts_after, "entry ordering must survive serde round-trip");
    }

    #[test]
    fn theta_window_prefers_entries() {
        let args = PfSynthArgs::with_v(vec![1.0]);
        let entry_a = CanvasEntry {
            args: args.clone(),
            theta: ThetaSpec::path(-2.5, -1.0, DEFAULT_THETA_SAMPLES),
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 100.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let entry_b = CanvasEntry {
            args,
            theta: ThetaSpec::points(0.25, 0.75, DEFAULT_THETA_SAMPLES),
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 100.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let doc = CanvasDocument { version: "1.0".into(), canvas_size: (100, 100), entries: vec![entry_a, entry_b] };

        let mode = crate::core::DomainMode::Custom { min: -crate::core::SD, max: crate::core::SD };
        let (tmin, tmax) = theta_window_from_entries(&doc, &mode);
        assert!((tmin + 2.5).abs() < 1e-6, "theta_min should come from smallest entry start");
        assert!((tmax - 0.75).abs() < 1e-6, "theta_max should come from largest entry end");
    }

    #[test]
    fn theta_window_falls_back_when_empty() {
        let doc = CanvasDocument { version: "1.0".into(), canvas_size: (64, 64), entries: vec![] };
        let mode = crate::core::DomainMode::Preset { segment: crate::model::trace::TraceThetaPreset::A };
        let expected = crate::core::domain_to_window(&mode);
        let window = theta_window_from_entries(&doc, &mode);
        assert_eq!(window, expected, "empty docs should defer to domain mode window");
    }

    #[test]
    fn discontinuous_theta_traces_are_preserved() {
        let args = PfSynthArgs::with_v(vec![1.0]);
        let base_entry = CanvasEntry {
            args,
            theta: ThetaSpec::path(-SN_SD, SN_SD, DEFAULT_THETA_SAMPLES),
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 200.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let doc = CanvasDocument { version: "1.0".into(), canvas_size: (200, 200), entries: vec![base_entry] };

        let mut meta = LayerMeta::new("layer-1", "Layer 1");
        // Two traces covering disjoint halves: [-SD/2, 0] and [SD/2, SD]
        let mut left = TraceState::default();
        left.theta_start = -SN_SD * 0.5;
        left.theta_end = 0.0;
        let mut right = TraceState::default();
        right.theta_start = SN_SD * 0.5;
        right.theta_end = SN_SD;
        meta.traces = vec![left, right];

        let expanded = apply_activations_and_visibility(&doc, &[meta], &[1.0], &[false]);
        assert_eq!(expanded.entries.len(), 2, "each trace should become its own entry");
        let windows: Vec<(f64, f64)> = expanded.entries.iter().map(|e| (e.theta.start, e.theta.end)).collect();
        assert!((windows[0].0 + SN_SD * 0.5).abs() < 1e-6 && (windows[0].1 - 0.0).abs() < 1e-6, "left trace theta preserved");
        assert!((windows[1].0 - SN_SD * 0.5).abs() < 1e-6 && (windows[1].1 - SN_SD).abs() < 1e-6, "right trace theta preserved");
    }
}
