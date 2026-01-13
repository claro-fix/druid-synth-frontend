# Shader, Fill, and Compositing Plan

Status: Draft
Owner: Frontend + Render Orchestration
Related: `AGENTS.md`, `UI_LAYOUT_SPEC.md`, `south_north` `StyleSpec`, backend `/api/render` style payload

## Objectives
- Bring trace sidebar parity back: stroke + fill color, HSL/OKLCH editing, per-trace toggles.
- Plumb style/shading data into render requests via `CanvasDocument` + `StyleSpec` (frontend → orchestrator → backend → south_north).
- Support layer-level blend/compost controls, including k-index–varying compose modes (“compost mode”).
- Keep deterministic outputs; avoid non-deterministic seeds or time-based effects.

## Current State (summary)
- UI: Trace tabs exist; shading UI limited to presets + fill toggle; no color picker per trace; inputs not keyed to selection.
- Model: `TraceState` has theta, render mode, shading preset, fill flag; no color fields.
- Orchestrator: Uses params-only payload; discards trace/style data; hashes payload without style.
- Backend: `/api/render` already accepts `style` (stroke_hex, stroke_width, fill_hex, fill_alpha, background) but frontend never sends it.
- south_north: `CanvasEntry` + `StyleSpec` supports stroke, flat/radial fill, blend mode, z. No explicit “trace” concept needed.

## Requirements
- Per-trace: stroke color, stroke width, fill color/alpha, render mode (stroke/points), theta window/preset, shading preset (map to style/raster params), fill enabled/disabled, keyed inputs so tab switch refreshes values.
- Per-layer: blend/compost mode selection (maps to `BlendMode`); traces inherit layer blend by default. Compost sequencing per-k is out of scope for now.
- Payload: include full `CanvasDocument` with per-trace `CanvasEntry` + `StyleSpec`; hash must include style + theta + blend.
- Feature gates: respect persist flag; deterministic rendering; no time-based variation.

## Proposed Approach (phased)
1) **Sidebar parity + model extensions**
   - Add per-trace color fields to `TraceState` (stroke_color, fill_color, fill_alpha, stroke_width) and optional render-mode modifiers.
   - Key trace settings container by trace id so inputs refresh on selection.
   - Show `ColorPanel` for stroke/fill (hide fill when render_mode=Points).
   - Keep shading preset as placeholder mapping to style variants.
   - Add per-layer blend mode field; expose the value in state and apply to all traces by default. Optionally store per-trace blend for future UI, but UI can remain layer-only for now.

2) **Render payload switch to documents**
   - Build `CanvasDocument` from traces: each trace → `CanvasEntry` with `ThetaSpec` (path/points), `StyleSpec` (stroke/fill/blend), placement from layer.
   - Hash render payload using doc hash + size + include_label.
   - Backend call: send serialized `CanvasDocument` (or derive `StyleBody` until doc path is ready).
   - WASM path: same doc → south_north renderer for parity.

3) **Blend/compost controls**
   - Add layer-level blend selector (maps to `BlendMode` in `StyleSpec`).
   - Apply layer blend to all traces unless a per-trace override is set (no UI yet).
   - Compost sequencing per-k is deferred; traces render in array order (lowest index back, highest top). Add left/right controls to reorder traces and rely on order as z-index.

4) **Shading/fill semantics**
   - Map `ShadingPreset` to concrete style choices (e.g., soft/hard via stroke width/alpha/join) and to south_north PathStyle knobs if exposed; document defaults.
   - Fill: use `CanvasFill::Flat` (and optionally `Radial` later) with explicit alpha.

5) **Backend compatibility**
   - Short-term: continue using `/api/render` params path but populate `style` (stroke_hex, stroke_width, fill_hex, fill_alpha, background).
   - Mid-term: add `/api/render_doc` that accepts `CanvasDocument` to preserve multi-trace + blend; backend routes to south_north `render::Renderer` with `StyleSpec` per entry.

## Open Questions
- Compost mode policy surface: minimal enum or user-editable sequence? (deferred)
- Do we need z-index overrides per trace, or rely on authoring order? (currently order only, with reorder UI)

## Acceptance to exit phase 2
- Trace UI shows stroke/fill color pickers that switch with tab selection.
- Render payload includes stroke and fill colors; backend renders colored contour/fill.
- Blend mode selectable per layer and applied in renders.
- Hashing includes style so cache invalidates on color/blend change.

## Follow-ups
- Radial fills and per-trace gradients.
- Full “shader” surface (noise, ramps) if south_north exposes them.
- Compost-mode UX (preview chips) and keyboard shortcuts.
- Persist style fields under `pfse:` keys when `persist` feature is enabled.
