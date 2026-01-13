Webapp Frontend Render Types
======================================

Purpose
-------
Summarize the client-side structs that shape render payloads today. These wrap south_north types to reflect UI state; see `south_north.md` for the underlying render surface.

Primary structs
---------------
- **RenderPayload** — `{ doc: CanvasDocument, size: RenderSize, include_label: bool }`. Geometry/style hashes drive caching. `RenderSize` is a fixed enum (`Px512`, `Px700`, `Px2800`, `Px5600`, or `Custom(u32)` in pixels).
- **CanvasDocument (shared)** — Carries the layered entries the UI edits. The frontend mutates it but does not define it.
- **LayerMeta** — UI-only metadata per document entry: `id`, `name`, `visible`, `traces: Vec<TraceState>`, `fx_chain: Vec<FxBoxState>`, and `blend_mode` (defaults to `Normal`). A Replicator box is always kept at index 0 in `fx_chain` (identity by default).
- **TraceState** — Authoring-time trace slice: `theta_start`/`theta_end` radians, `theta_preset`, `render_mode` (`Stroke` or `Points`), `shading` (`None`/`Soft`/`Hard`), `fill` flag, `stroke_color` (default white), `stroke_width` (default 3.0), `fill_color` (default transparent white), `fill_alpha` (default 1.0), optional `blend_mode` override. Defaults cover the full Shadow Domain and stroke-only rendering.

How traces become renderable entries (today)
-------------------------------------------
- The UI holds a `CanvasDocument` plus parallel `LayerMeta` rows. `apply_activations_and_visibility` clones the document, overwrites every entry’s `args.v` with the current activations (muting applied), drops invisible layers, and fans each layer into one entry per trace.
- For each trace: `theta` is rebuilt as a `path` or `points` spec using the trace’s start/end; `style.stroke` is set when `stroke_width > 0`, `style.fill` is `CanvasFill::flat_with_alpha` when `fill` is true (or always for `Points`), and `style.path_join/cap` come from `shading` (Soft → round, Hard → bevel/square, None → miter/butt). `blend_mode` falls back to the layer blend when the trace doesn’t specify one. Placement from the source entry (output_size, offset_x/y, rotation_deg) is preserved.

Current backend handshake caveat
--------------------------------

Planned end-to-end CanvasDocument build (MVP goal)
--------------------------------------------------
- Source of truth: `CanvasStore.doc` (entries with placement/size) + `LayerMeta` (traces + fx_chain) + activations/muted + `RenderSize`/`include_label`.
- Step 1: apply activations/muting into every entry’s `args.v` (already exists).
- Step 2: expand visible layers into entries per trace (already exists) and attach trace-driven style/theta. Preserve placement.
- Step 3: apply toolchain: for now, honor the Replicator box only — replicate each trace-derived entry K times; if ghost/material is set, drop or keep the fundamental; future FX boxes stay no-op until implemented.
- Step 4: assemble a new `CanvasDocument { canvas_size, entries }` with the replicated entries in deterministic order (layer order, then trace order, then replica order).
- Step 5: wrap in `RenderPayload` and send the full document to a document-aware backend endpoint (planned) so stroke/fill/blend/placement survive to the render.

Acceptance for the user scenario
--------------------------------
- A sidebar session that adds two traces with different colors and opposing render modes (one Stroke, one Points) yields a `CanvasDocument` containing both entries with their distinct `theta`, stroke/fill, and colors. Offsets/rotation from the layer placement are preserved. The resulting backend render shows both styles in one image and is downloadable.

Coverage to add
---------------
- Pure unit: given a `CanvasDocument` + `LayerMeta` + activations/muted, assert the expanded/replicated entries match expected theta, stroke/fill colors, blend, and placement.
- Replicator unit: K>1 produces K entries; ghost/material toggle keeps or drops the fundamental; order is deterministic.
- Serialization: round-trip the assembled document to JSON to guarantee the payload shape sent to the backend.
- Integration/wasm: drive the orchestrator with two traces (stroke + points, distinct colors/theta) and assert the built document contains both entries before dispatch. Once backend endpoint exists, add a golden PNG/color-sample check.
- After traces are expanded, the orchestrator still collapses the document to the first entry’s params when calling `/api/render`; style and placement are not sent. As a result, selected colors/fills/offsets are not reflected in backend renders yet. This documents the status quo; the API surface above is what the UI exposes and expects.