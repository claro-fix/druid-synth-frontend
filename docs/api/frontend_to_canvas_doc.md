Frontend → CanvasDocument Transform
==================================

Purpose
-------
Define how the frontend’s maximal authoring state (activations, layers, traces, toolchain metadata) is deterministically transformed into the backend render surface used by south_north (`CanvasDocument`). This is the contract an eventual `/api/render_doc` endpoint will consume.

Scope
-----
- Inputs: current UI state — `CanvasDocument` (placement/size), `LayerMeta` (traces + fx_chain), activations/muted, render size, include_label flag.
- Output: a fully expanded `CanvasDocument` whose entries carry exact `PfSynthArgs`, `ThetaSpec`, `StyleSpec`, and `PlacementSpec`, ready for south_north canvas rendering.
- Out of scope: persistence, south_north renderer internals, non-canvas payloads.

Source structures (frontend)
----------------------------
- `CanvasDocument` (pf_synth_shared): entries with `args`, `theta`, `style`, `placement`, `canvas_size`, `version`.
- `LayerMeta`: UI-only per entry: `visible`, `traces: Vec<TraceState>`, `fx_chain: Vec<FxBoxState>`, `blend_mode`, `id`, `name`.
- `TraceState`: `theta_start`/`theta_end`, `theta_preset`, `render_mode` (`Stroke` | `Points`), `shading` (`None` | `Soft` | `Hard`), `fill` flag, `stroke_color`, `stroke_width`, `fill_color`, `fill_alpha`, optional `blend_mode` override.
- Toolchain (MVP): `FxBoxState::Replicator { k, ghost }` at head; other FX boxes are placeholders for now.
- Activations: `Vec<f32>` plus `muted: Vec<bool>`.

Target structures (backend)
---------------------------
- `CanvasDocument` (pf_synth_shared) — same shape on both sides.
- `CanvasEntry` fields to preserve:
  - `args: PfSynthArgs` (v, l, c, y_alpha, y_beta, e_alpha, e_beta, r_bias_px, r_scale_px)
  - `theta: ThetaSpec` (`path` or `points` with explicit sample count)
  - `style: StyleSpec` (`stroke`, `fill`, `blend_mode`, joins/caps)
  - `placement: PlacementSpec` (`output_size`, `offset_x`, `offset_y`, `rotation_deg`)
- Canvas size and version pass through unchanged.

Transform algorithm (deterministic)
-----------------------------------
1) **Apply activations**: clone the input document; replace every entry’s `args.v` with muted activations (f32 → f64). Other `args` fields remain.
2) **Filter visibility**: drop entries whose `LayerMeta.visible` is false.
3) **Expand traces**: for each remaining layer entry, for each `TraceState`:
   - `theta`: `TraceRenderMode::Stroke` → `ThetaSpec::path(start, end, samples)`; `Points` → `ThetaSpec::points(start, end, samples)`, where `samples` reuses the source entry’s `theta.samples`.
   - `style.stroke`: set `Some(Stroke::new(stroke_width, stroke_color))` when `stroke_width > 0`; else `None`.
   - `style.fill`: `Points` → `CanvasFill::flat_with_alpha(stroke_color, 1.0)`; `Stroke` with `fill=true` → `CanvasFill::flat_with_alpha(fill_color, fill_alpha)`; otherwise `CanvasFill::Stroke`.
   - `style.path_join`/`line_cap`: `Soft` → Round/Round; `Hard` → Bevel/Square; `None` → Miter/Butt.
   - `style.blend_mode`: `trace.blend_mode.unwrap_or(layer.blend_mode)`.
   - Preserve `placement` from the source entry.
   - Preserve `args` (already activation-mutated).
   - Push resulting `CanvasEntry` to the output list.
4) **Apply toolchain (MVP)**: process the layer’s `fx_chain` in order; currently only Replicator is active:
    - If `FxBoxState::Replicator { k, ghost, bypass }` is present and not bypassed: clamp `k` to at least 1. When `ghost` is true and `k > 1`, drop the fundamental (replica 0) but keep copies (1..k-1). When `k == 1`, force `ghost = false` so the document never empties. If bypassed or missing, treat as identity (`k = 1`, `ghost = false`). Future FX boxes are passthrough until implemented.
5) **Ordering**: final entries are ordered by original layer index (top-to-bottom as stored), then trace index within the layer, then replica index. Sorting is explicit to remain stable across future refactors.
6) **Assemble document**: `CanvasDocument { version: input.version, canvas_size: input.canvas_size, entries: expanded_entries }`.
7) **Wrap for render**: `RenderPayload { doc, size: RenderSize, include_label }` and send to a document-aware backend endpoint.

Pseudo-code (Rust-ish)
----------------------
```
fn build_canvas_doc(doc: &CanvasDocument, metas: &[LayerMeta], acts: &[f32], muted: &[bool]) -> CanvasDocument {
    let v_eff: Vec<f64> = apply_mute(acts, muted).into_iter().map(|x| x as f64).collect();
    let mut out = Vec::new();
    for (layer_idx, (entry, meta)) in doc.entries.iter().zip(metas).enumerate() {
        if !meta.visible { continue; }
        for (trace_idx, trace) in meta.traces.iter().enumerate() {
            let mut e = entry.clone();
            e.args.v = v_eff.clone();
            e.theta = match trace.render_mode {
                TraceRenderMode::Stroke => ThetaSpec::path(trace.theta_start, trace.theta_end, e.theta.samples),
                TraceRenderMode::Points => ThetaSpec::points(trace.theta_start, trace.theta_end, e.theta.samples),
            };
            e.style.stroke = (trace.stroke_width > 0.0).then(|| Stroke::new(trace.stroke_width, trace.stroke_color));
            e.style.fill = match trace.render_mode {
                TraceRenderMode::Points => CanvasFill::flat_with_alpha(trace.stroke_color, 1.0),
                TraceRenderMode::Stroke if trace.fill => CanvasFill::flat_with_alpha(trace.fill_color, trace.fill_alpha),
                _ => CanvasFill::Stroke,
            };
            match trace.shading {
                ShadingPreset::Soft => { e.style.path_join = PathJoin::Round; e.style.line_cap = PathCap::Round; }
                ShadingPreset::Hard => { e.style.path_join = PathJoin::Bevel; e.style.line_cap = PathCap::Square; }
                ShadingPreset::None => { e.style.path_join = PathJoin::Miter; e.style.line_cap = PathCap::Butt; }
            }
            e.style.blend_mode = trace.blend_mode.unwrap_or(meta.blend_mode);
            out.push((layer_idx, trace_idx, 0, e));
        }
    }
    // Replicator pass (MVP)
    let mut replicated = Vec::new();
    for (layer_idx, meta) in metas.iter().enumerate() {
        let (k, ghost) = meta
            .fx_chain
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
            .unwrap_or((1, false));

        for (l, t, _, e) in out.iter().filter(|(l, _, _, _)| *l == layer_idx) {
            for r in 0..k {
                if ghost && r == 0 { continue; }
                let mut e2 = e.clone();
                replicated.push((*l, *t, r, e2));
            }
        }
    }
    replicated.sort_by_key(|(l, t, r, _)| (*l, *t, *r));
    let entries = replicated.into_iter().map(|(_, _, _, e)| e).collect();
    CanvasDocument { version: doc.version.clone(), canvas_size: doc.canvas_size, entries }
}
```

Field mapping summary
---------------------
- Activations → `args.v` (all entries)
- Trace theta → `ThetaSpec::{path|points}`
- Trace render mode: chooses theta kind and default fill policy for points
- Stroke/fill colors → `StyleSpec.stroke` / `StyleSpec.fill`
- Shading → `StyleSpec.path_join` / `StyleSpec.line_cap`
- Blend → `StyleSpec.blend_mode` (trace override else layer)
- Placement → unchanged from source entry
- Replicator → entry duplication with optional ghost drop (ghost only when `k > 1`, `k` clamped to `>= 1`)
- Canvas size/version → passthrough

Render ordering
---------------
Layer index (ascending) → trace index (ascending) → replica index (ascending). This order is stable and deterministic for hashing and caching.

Validation and determinism
---------------------------
- Reject empty output (no entries) or surface it as a user-facing error.
- Clamp `fill_alpha` to [0,1]; sanitize `stroke_width` to `>=0` before Stroke creation (drop stroke if 0); points mode fills from stroke color with alpha=1 when fill is unset.
- Apply activations/mute and visibility before expansion; invisible layers skip all traces.
- Keep sample counts explicit; no adaptive sampling.
- Hashes: geometry hash covers args/theta/placement; style hash covers style; cache key combines both hashes with render size and `include_label` to invalidate on style or placement changes.
- Serialization: serde round-trips must preserve entry ordering (layer → trace → replica) and field values.

Backend contract (planned)
--------------------------
- Endpoint: `/api/render_doc` (name TBD) accepts `CanvasDocument` JSON and `size_px`, `include_label`, optional `theta_min/max` if needed for global overrides.
- Backend renders entries in provided order, honoring style, placement, and blend, then returns PNG bytes.

Open questions
--------------
- How to surface FX beyond Replicator (translate, rotate, color mod)?
- Do we need per-trace z-index overrides, or is authoring order sufficient?
- Label rendering: keep as separate entry or post-process on the server?
