# Data Model and I/O Strategy

Status: Draft (aligns to current code)
Related: `docs/ui_canvas_render_spec.md`, `pf-synth-shared/src/canvas_document.rs`, `src/render_orchestrator/payload.rs`

## Overview
Source of truth for renders is `CanvasDocument` from `pf-synth-shared`. UI-only layer metadata (id, label, visibility) lives alongside it in `LayerMeta` and must be applied before render/export. This doc pins the exact JSON we use today (v1.0), how LayerMeta maps in/out, and the forward-looking rules for adding fields. There is no migration plan because there is no existing user data; only the current schema is accepted.

## 1. Core Data Structures (current, v1.0)
Defined in `pf-synth-shared/src/canvas_document.rs` and consumed by both frontend and backend.

### CanvasDocument
```rust
pub struct CanvasDocument {
    pub version: String,      // fixed to "1.0" today
    pub canvas_size: (u32,u32),
    pub entries: Vec<CanvasEntry>,
}
```

Facts and requirements:
- `canvas_size` must mirror the render target size (width_px,height_px) set in UI.
- Entries are ordered back-to-front; index 0 is bottom.
- Palette/meta are not part of v1.0. Adding them would require a version bump (see Versioning).

Default canvas size: 1400×1400 px unless the device viewport is smaller; store the actual size used in state under `canvas_size` and propagate to exports.

### CanvasEntry (from `south_north::canvas`)
```rust
pub struct CanvasEntry {
    pub args: PfSynthArgs,
    pub theta: ThetaSpec,
    pub style: StyleSpec,
    pub placement: PlacementSpec,
}
```

Facts and requirements:
- No id/label/visible fields exist in the shared type. UI keeps those in `LayerMeta`; before render/export, filter entries by `LayerMeta.visible` and preserve ordering.
- `theta` comes from the domain selection; do not mutate theta inside the renderer.
- `placement.output_size` must match the intended layer size in pixels (often min(width,height)).
- `style` must include blend/z if used; hash/render caching must consider style.
- FX chains live in UI-only models; the exported `CanvasEntry` must contain the already-expanded traces/args (single Replicator at head) reflected in `args/style/theta/placement`. Do not persist fx rail config separately in v1.0.

### Style & Placement
- Use the `south_north` types directly (`StyleSpec`, `PlacementSpec`). No mirroring in frontend.
- Z-order comes from array index, not from `style.z`; if `style.z` is used, keep it consistent but still respect array order for stacking.
- Any UI-only affordances (selection, hover) stay outside the serialized document.

## 2. Audio Stub (out of scope now)
- Future audio would use `CanvasEntry` as the unit; no audio fields are stored in v1.0 JSON.
- No placeholders are carried in the schema.

## 3. Compatibility & Versioning
- CURRENT_VERSION = "1.0". Imports must match exactly "1.0"; other versions are rejected.
- Added fields (palette, meta, fx rail) would require a future version bump; until then, only v1.0 is valid.
- Optional helper: `CanvasDocument::from_preset` can wrap a `PfSynthPreset` into a single-entry document when a preset file is provided.

## 4. I/O Workflows (Frontend)

### Import (Upload/Drag-and-Drop)
1) Parse JSON into `CanvasDocument` v1.0. Reject any other version.
2) Validate fields: canvas_size > 0, entries non-empty, args ranges sane.
3) Build `LayerMeta` list from context (ids/names/visible) if present elsewhere; otherwise synthesize defaults (visible=true, name "Layer N").
4) Replace CanvasStore state: doc + metas; ensure `placement.output_size` matches min(width,height) or entry-specific value.

### Export (Download)
1) Serialize `CanvasDocument` v1.0 exactly (version, canvas_size, entries with args/theta/style/placement).
2) LayerMeta (id/label/visible) is not part of v1.0 JSON; keep it in UI-only storage.
3) Trigger download `<canvas_label>.json`.

### Snapshotting (Render + Meta)
- Decision: keep separate downloads: "Download JSON" (doc only) and "Download PNG" (render result). No bundle/zip in this batch.

## 5. Backend Parity
- Backend accepts the same `CanvasDocument` JSON at `/render_canvas`.
- It must render entries in order using `south_north::canvas::Canvas`, respecting placement/style/theta as provided (no extra mutation).
- Guarantees WYSIWYG across WASM preview and backend render.
