# PF Synth Still-Frame Layered UI – Gap Fill Plan

Purpose: define the concrete UI and data gaps to let the editor recreate south_north still-frame examples using stacked PF Synth layers with full control over shading, theta, placement, and sizing. Scope is static images (no timelines/ffmpeg), with transparent outputs that can be composited elsewhere.

## Scope and non-scope
- In: multi-layer CanvasEntry composition; per-layer PF args, style, theta, placement; canvas sizing; echo duplication helper; PNG + CanvasDocument JSON import/export; backward-compatible PfSynthPreset import.
- Out: animation/timelines/ffmpeg, lattice/photo/text layers, slideshow/panel baking, multi-stage framing.

## Invariants (from AGENTS)
- Determinism: renders depend only on data + size; no wall clock.
- Memory hygiene: revoke object URLs on swap/evict.
- View math: reuse existing pan/zoom helpers and bounds.
- Persistence gating: only under `persist` feature.

## Data model targets
- CanvasDocument { version, canvas_size (w,h), entries: [CanvasEntry] }.
- CanvasEntry { id, name, visible, args: PfSynthArgs, style: StyleSpec subset, placement: PlacementSpec subset, theta: ThetaSpec/arc }.
- PfSynthArgs in UI: activations, evol/yarn (range now [0, +∞), not [0,1]), r_scale_px, r_bias_px, c/angular intensity. Clamp only to numeric maxima.
- Style: stroke width, RGBA color/alpha, optional fill toggle, blend mode (Normal/Add/Multiply/Screen/Overlay baseline), join/cap when available.
- Placement: offset_x/y, rotation_deg, scale (uniform toggle, scale_x/y), anchor selection, coord-space if exposed.
- Theta: presets (Full SD, Half, Inner band), Custom start/end (radians), sampling policy (Auto vs segment count menu + custom).

### Type reuse (DRY with south_north)
- Import directly: south_north::pf_synth::core::PfSynthArgs; south_north::canvas::{CanvasEntry, StyleSpec, PlacementSpec, ThetaSpec, RenderMode, CanvasFill}; south_north::style::{Stroke, Color, BlendMode, PathJoin, PathCap}; south_north::theta::{SamplingPolicy, ThetaArc, ThetaDomain}; extend only with local UI metadata (id/name/visible) and view helpers.
- Serialization: use serde on the imported types for CanvasDocument JSON; avoid mirroring structs. Any extra view-only fields stay frontend-only and are stripped on export.
- Validation: honor same numeric semantics (e.g., evol/yarn ≥ 0, c ≥ 1, stroke widths > 0); do not re-define enums.
- Color harmony (optional panel): reuse south_north::color::harmony types for palette sampling and harmony generation — ImageView, DownsamplePolicy, PaletteParams/Method, PaletteEntry, HarmonyParams/Kind/Set, Oklch. Import Color/ColorSpec from south_north::style to keep conversions consistent. The UI can wrap these in a small palette picker (OKLCH sliders + preset harmonies) that feeds StyleSpec colors.

## Color panel plan (palettes & harmonies)
- Backing types: south_north::color::harmony::{ImageView, DownsamplePolicy, PaletteParams/Method/Entry, HarmonyParams/Kind/Set, Oklch} plus south_north::style::{Color, ColorSpec}.
- Controls:
	- OKLCH sliders: Lightness (L), Chroma (C), Hue (H°) + Alpha.
	- HSL-friendly knobs: H/S/L/Alpha inputs mirroring OKLCH values; hue slider shared; convert HSL→OKLCH under the hood so users can work in familiar terms while the engine stays OKLCH-native.
	- Harmony presets (HSL-style families mapped onto OKLCH hue): Complementary, Split-Complementary (spread slider), Triadic, Tetradic, Analogous (spread slider), Monochrome (light/dark variants). Use HarmonyKind to generate sets; allow spread degrees tweak where applicable.
	- Hue rotate slider: rotate all palette entries by ±180° (wrap) before applying to layers.
	- Seed + k for palette extraction (when sampling an image later), with deterministic DownsamplePolicy; optional for now.
- Output: selected Color/PaletteEntry/HarmonyEntry mapped directly into StyleSpec stroke/fill pickers; store palette as a small struct using harmony types for JSON export if needed.
- Validation: clamp C ≥ 0, alpha in [0,1], spreads > 0; deterministic seeds; no randomization.

## UI surface
- Layer list (left): add, duplicate, delete, reorder (drag), visibility toggle, rename. Echo helper (legacy): prefer the FX chain (Replicator + FX rail) for echoes; if shown, it should feed FX params (Replicator K, offset/scale/alpha mods) instead of duplicating layers.
- Canvas viewport (center): pan/zoom, transparent checkerboard toggle, preview badge when downsampled/previewed.
- Inspector (right): tabs/sections per selected layer:
	- Args: activations editor, evol/yarn inputs (new unbounded range UI), r_scale_px, r_bias_px, c.
	- Theta: presets + custom start/end, sampling policy, band color hook if available.
	- Style: stroke width, color RGBA slider, alpha, blend mode dropdown, fill toggle, join/cap.
	- Placement: position (x/y), rotation, scale (uniform toggle), anchor, reset/center/fit shortcuts.
- Canvas settings: size presets (1080/1400/2100/2800) + custom w/h, background: transparent vs solid preview.
- Render/export cluster: debounced preview, full render button, download PNG, download JSON, upload JSON (CanvasDocument; PfSynthPreset wraps as single layer).

## Control details and validation
- Evol/Yarn: accept any finite f32 ≥ 0; inline error on NaN/inf; no silent clamp except at numeric bounds.
- Activations: existing grid stays; allow large magnitudes but validate finite.
- Stroke width > 0; alpha 0..1; colors RGBA pickers.
- Blend modes: start with Normal/Add/Multiply/Screen/Overlay; keep deterministic names.
- Theta custom: require start < end; radians entry; show SD helper text; sampling: Auto or segment count (pow2 menu + custom positive int).
- Placement: offsets/rotation in f64; scale > 0; anchor dropdown (Center, TL, TR, BL, BR); quick buttons center/reset/fit.
- Canvas size: min 64px, max reasonable (e.g., 8000) with inline warning; square default 1400.
- Echo helper: superseded by the FX chain in Create mode (single Replicator + FX rail). If retained as a shortcut, it should set Replicator K and add FX (e.g., Cartesian Plane) rather than cloning layers.
- Errors: inline plus toast; no partial apply on failed import.

## Orchestration
- Debounced preview (250 ms) via WASM; full render on demand; latest-wins by monotonic req_id; drop stale responses; revoke old blob URLs.
- Badge when preview is scaled/downsampled vs target render size.
- Authoring vs render payload: UI builds traces + FX chain (single Replicator, effect[k][j]) and compiles to `CanvasDocument`/`south_north` types before orchestrator render and backend calls.

## Import/Export
- PNG download preserves transparency.
- JSON download of CanvasDocument; upload restores stack; if PfSynthPreset shape, wrap into single-layer CanvasDocument.
- Validation: strict schema; reject newer version with clear message; no partial state apply.

## Acceptance slices (must be achievable via UI)
- Single-layer contour with custom stroke width/color/alpha on arbitrary canvas size.
- Echo stack (≥3 layers) with offset/scale/alpha decay created from one base layer.
- Theta inner-band-only stroke with custom sampling and style.
- CanvasDocument export/import round-trips identically; render matches before/after.

## Open items to confirm
- Blend mode set: any need beyond baseline five?
- Expose fill style now or defer?
- r_bias_px default and whether to surface advanced toggle.

## Appendix: Delivery Plan (staged)

Stage 1 — Types & payloads
- Define CanvasDocument wrapper in shared/frontend using south_north types (PfSynthArgs, CanvasEntry, StyleSpec, PlacementSpec, ThetaSpec). Keep UI-only metadata (id/name/visible) separate.
- Wire render orchestrator to accept RenderPayload { doc, size } instead of pulling local state.
- Tests: unit test JSON round-trip for CanvasDocument; ensure PfSynthPreset import wraps into a single-layer doc.

**Code touch map**
- New shared file: `pf-synth-shared/src/canvas_document.rs` (CanvasDocument, legacy PfSynthPreset adapter). Re-export in `pf-synth-shared/src/lib.rs`.
- Frontend types: small wrapper for UI-only metadata (id/name/visible) under `src/model/layer_meta.rs` (new).
- Orchestrator: update `src/render_orchestrator/orchestrator.rs` to take `RenderPayload { doc, size }`; keep public facade in `src/render_orchestrator.rs` unchanged. Update `use_render_orchestrator` wiring if payload type changes.
- App boot: replace preset/v state seeds in `src/app_provider.rs` with a `use_state(CanvasDocument)` seed plus selected-layer state.

Stage 2 — Layer stack shell
- Layer list UI: add/duplicate/delete/reorder/rename/visibility; selected-layer context.
- Render hookup: debounced preview + full render, latest-wins req_id, drop stale responses. Bloom previews paint into a single persistent RGBA canvas surface (no data/Blob URLs); blob revocation remains for backend/history URLs. Ensure surface reuse per size and clear/yield on cancel/size change.
- Tests: interaction unit tests for add/dup/delete/reorder; wasm test to assert latest-wins render (optional smoke).

**Code touch map**
- New component: `src/components/layer_list.rs` (toolbar + list + reorder drag hooks).
- New context/store: `src/components/canvas_store.rs` providing doc + selected_layer_id + mutation APIs (add/dup/delete/reorder/rename/visibility). Consumed by App root.
- App provider: wrap children with `CanvasStoreProvider` after `SettingsProvider`; remove direct activation/muted handles passed to orchestrator.
- Orchestrator call sites: adjust to use CanvasDocument from store when requesting renders.

Stage 3 — Layer inspector tabs
- Args tab: activations grid, evol/yarn ≥0, r_scale_px, r_bias_px, c.
- Theta tab: presets + custom start/end, samples, mode (Path/Points).
- Style tab: stroke/fill/blend/join/cap, alpha.
- Placement tab: x/y, rotation, scale (uniform toggle), anchor, center/reset/fit.
- Tests: validation unit tests (evol/yarn finite ≥0; theta start<end; stroke width>0; scale>0). UI snapshot or wasm smoke for tab presence.

**Code touch map**
- Args tab: new `src/components/layer_args_section.rs`; may reuse logic from `src/components/pf_synth_params_panel.rs` but bound to selected CanvasEntry.args (PfSynthArgs).
- Theta tab: new `src/components/layer_theta_section.rs`; replace stub `ThetaWindowSection` usage in `pf_synth_controls_panel.rs`.
- Style tab: new `src/components/layer_style_section.rs` mapping to `StyleSpec` (stroke/fill/blend/join/cap/z/alpha).
- Placement tab: new `src/components/layer_placement_section.rs` mapping to `PlacementSpec`.
- Validation helpers: `src/validation/layer_fields.rs` (new) for numeric checks.
- Remove or retire PF-only wrapper `src/components/pf_synth_controls_panel.rs` once tabs exist; or keep as thin shell hosting new tabs.

Stage 4 — Canvas settings & export cluster
- Canvas size presets + custom w/h; transparent checkerboard toggle.
- Render/export cluster uses canvas size; download PNG; download/upload JSON.
- Tests: JSON import/export round-trip; PNG export triggered when blob exists (smoke/integration).

**Code touch map**
- Core size model: extend/replace `RenderSize` in `src/core.rs` to support arbitrary width/height. Update `RenderScaleSection` (file not shown; likely under `src/components/render_scale_section.rs`) to emit w/h.
- Canvas settings UI: new `src/components/canvas_settings_section.rs` with presets + custom w/h + checkerboard toggle.
- Export cluster: ensure JSON export uses CanvasDocument; PNG uses latest blob URL from orchestrator.

Stage 5 — Echo helper (optional, if kept)
- If kept, acts as a preset writer into the FX chain (sets Replicator K and inserts FX like Cartesian Plane/alpha decay) instead of generating duplicate layers.
- Tests: verify FX params written correctly; UI smoke: creating N echoes via FX chain values.

**Code touch map**
- New helper component `src/components/echo_helper.rs` invoked from layer list toolbar. Pure function to clone a `CanvasEntry` N times with offset delta, scale decay, alpha decay; returns Vec<CanvasEntry> for insertion.
- Style mutation: adjust `StyleSpec.stroke.color.a` when applying alpha decay.

Stage 6 — Color panel
- OKLCH sliders + HSL-friendly controls; harmony presets (Complementary, Split with spread, Triadic, Tetradic, Analogous with spread, Monochrome); hue-rotate slider.
- Map selected colors into StyleSpec stroke/fill; optional seed/k inputs for future sampling.
- Tests: pure functions for hue rotation and harmony generation glue; UI smoke to ensure applying a harmony updates StyleSpec.

**Code touch map**
- New module `src/components/color_panel.rs`: OKLCH + HSL-friendly controls, harmony presets (Complementary, Split with spread, Triadic, Tetradic, Analogous with spread, Monochrome), hue-rotate slider. Uses `south_north::color::harmony` types and `Color/ColorSpec` from `south_north::style`.
- Integration: expose palette selection outputs to `layer_style_section.rs` (stroke/fill pickers) via context or callbacks.
- Utility: `src/color_utils.rs` (new) for HSL↔OKLCH conversions and hue rotation helpers (thin wrappers over south_north functions).

Stage 7 — Polish & a11y
- ARIA labels on new controls; inline + toast errors; deterministic defaults; persistence guarded by feature.
- Tests: a11y attribute smoke (role/aria-label on panel controls); banned-words script clean.

**Code touch map**
- Ensure each new component defines aria-labels/roles consistent with existing norm (`docs/a11y/norm.md`).
- Wire persistence keys (if any) behind `cfg(feature = "persist")` in new settings/color panels.
- Update docs if UI labels/flows change (README, design docs).
