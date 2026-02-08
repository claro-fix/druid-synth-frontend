# 95-growth-panel-splitout — Split Growth panel into Evolution / Yarn / Sizing
Status: in-progress
Milestone: R1
Owner: claro-fix (implementation: agentic-llm)

## Purpose
Split the current single "Growth"/"PF Synth Parameters" UI into three separate sidebar panels:
- **Evolution** (vertical α/β sliders)
- **Yarn** (horizontal Ω/Σ sliders)
- **Sizing** (zoom/scale control)

This work is additive: leave the existing combined panel in-place until the three new panels are fully implemented and verified, then remove the original.

## Scope
- In-scope: frontend Yew components under `src/components/` for the three new panels, CSS changes for vertical sliders, wiring state/props and render scheduling to match existing behavior.
- Out-of-scope: backend changes, persistence shape changes, deep refactors of activation grid or render orchestrator.

## Assumptions & constraints
- Preserve existing debounced render scheduling semantics (250ms debounce via gloo timers).
- Preserve validation ranges: evolution values in [0.0, 1.0], yarn values in [0.0, 2.0]
- For zoom, scale validated via `render_scale_section` rules.
- Migration must be additive: do not delete or change `PfSynthParamsPanel` until new panels are confirmed.

## Key Findings (investigation)

- Combined params panel
  - `src/components/pfsynth_params_panel.rs` is the current single parameters panel. It contains the inputs and logic we will split out:
    - Range inputs with ids: `p-e-a`, `p-e-b`, `p-y-a`, `p-y-b` and numeric inputs `p-c` and `p-scale`.
    - Core helpers inside: `schedule_render` (debounced render trigger) and `set_pair` (updates `preset.evolution` or `preset.yarn` with validation).
    - Labels already use Eα/Eβ and Yα/Yβ in the markup.

- Sidebar mounting point
  - `src/components/split_layout.rs` composes the left rail and mounts `PfSynthControlsPanel` inside the "Synthesizer Controls" rail. `SplitLayout` holds authoritative state for `preset`, `scale_px_state`, `width_px_state`, `height_px_state`, `r_scale_px`, `c_state`, `grid_resolution`, `activations`, `muted`, and `render_trigger`.
  - The `PfSynthControlsPanel` is the logical host to mount the three new panels (or to forward props into them) because `SplitLayout` already passes the required state/handles down to it.

- ControlsPanel shell
  - `src/components/pf_synth_controls_panel.rs` currently renders the activations grid inside the rail. This is the place to add new panels (render them in the same rail-card stack or additional rail-cards for parity).

- Existing sizing control
  - `src/components/render_scale_section.rs` implements the size/scale selector and validation (good candidate to reuse for the new `Sizing` panel rather than reimplementing scale logic).

- Render wiring / touchpoints
  - `src/render_dispatcher.rs` defines `RenderRequest` and `use_render_dispatcher()`; `SplitLayout` contains the `dispatch_render` closure used to send `RenderRequest`s when params change.
  - `src/render_orchestrator.rs` exposes `use_render_orchestrator()` for orchestrator hooks (snapshot, set_radius_params, set_size). Preserve calls to these rather than bypassing them.

- Styling
  - `style/evolyarn.css` exists and contains rules for `.param-row`, `.param-slider`, etc., but there is no vertical-slider rule yet. Evolution vertical sliders will require new CSS (vertical track, stacked controls, labels underneath).

- Exports / module registry
  - New components must be added to `src/components/mod.rs` so they can be imported/used by `PfSynthControlsPanel` and `SplitLayout`.

## Touchpoints (files to edit or consult)
- `src/components/pfsynth_params_panel.rs` — source of truth for existing UI and logic (`schedule_render`, `set_pair`); keep unchanged during initial work.
- `src/components/pf_synth_controls_panel.rs` — mount place for the new `EvolutionPanel`, `YarnPanel`, `SizingPanel`.
- `src/components/mod.rs` — export new components.
- `src/components/render_scale_section.rs` — reuse for `Sizing` panel.
- `src/components/*` — add
  - `src/components/evolution_panel.rs` (new)
  - `src/components/yarn_panel.rs` (new)
  - `src/components/sizing_panel.rs` (thin wrapper around `RenderScaleSection` or simple mount)
- `src/components/pfsynth_params_panel.rs` — leave as-is until migration complete; keep data-testids for tests.
- `src/components/pf_synth_controls_panel.rs` — add mounting code, forward props (see Props list below).
- `src/components/..` styling: update `style/evolyarn.css` (add vertical slider rules) and ensure consistent spacing with existing tokenized styles.
- `src/components/mod.rs` — update exports.
- `src/components/*` tests and `tests_wasm/*` — add/adjust tests to reference new data-testids and ensure behaviour parity.

## Props / state that must be forwarded into new panels
- `preset: UseStateHandle<pf_synth_shared::PfSynthPreset>` — read/write `preset.evolution` and `preset.yarn`.
- `render_trigger: Callback<crate::render_dispatcher::RenderRequest>` — panels must call a debounced schedule (reuse `schedule_render` pattern).
- `r_scale_px` / `scale_px_state` / `width_px_state` / `height_px_state` / `c_state` — `Sizing` panel needs `scale_px_state` (or reuse `RenderScaleSection` API).

## Implementation plan (incremental / additive)
1. Create component skeletons: `EvolutionPanel`, `YarnPanel`, `SizingPanel` under `src/components/` and export them from `src/components/mod.rs`.
2. Copy/encapsulate the existing `set_pair` + `schedule_render` logic from `pfsynth_params_panel.rs` into a small helper or into `PfSynthControlsPanel` so the new panels can call into a shared updater rather than duplicating orchestration logic.
3. Implement `EvolutionPanel` first (vertical sliders):
   - Two vertical range controls (alpha, beta), values [0..=1], step 0.001.
   - Lowercase `α` label under left slider and `β` under right slider per spec.
   - Accessibility: `<label for=...>` + `aria-describedby` where appropriate.
   - Emit updates via shared setter + `schedule_render`.
4. Add `EvolutionPanel` mount into `PfSynthControlsPanel` while leaving `PfSynthParamsPanel` untouched. Use a temporary feature flag or class to show both if helpful for QA.
5. Implement `YarnPanel` (horizontal sliders):
   - Two horizontal range controls, values [0..=1], step 0.001.
   - Uppercase `Ω` to the left of the first slider, `Σ` to the left of the second slider.
   - Wire updates to the same shared setter.
6. Implement `SizingPanel` by reusing `RenderScaleSection` (wrap if needed to match panel chrome).
7. Add CSS: vertical slider styles in `style/evolyarn.css` and ensure consistent spacing with existing tokenized styles.
8. Tests: add unit/wasm tests for the new panels that check DOM mounting, data-testids, slider values, and that changes trigger debounced render requests (via mock dispatcher or observing `render_dispatcher` snapshot).
9. Once all three panels are validated and approved, remove the original `PfSynthParamsPanel` and replace any mounts with the new panels in `PfSynthControlsPanel` / `SplitLayout`.

## Acceptance criteria
- All three panels visible in the Synthesizer Controls rail and accept input matching existing validation rules.
- Evolution sliders are vertical with lowercase `α` and `β` labels under left/right sliders.
- Yarn sliders are horizontal with uppercase `Ω` and `Σ` labels to the left of each slider.
- `Sizing` matches current `RenderScaleSection` behaviour and validation.
- All updates trigger the same debounced render behaviour (250ms) and preserve existing orchestrator interactions (`set_radius_params`, `set_size`, dispatch logic).
- During migration the original `PfSynthParamsPanel` remains available (untouched) until the new panels fully replace it.

## Next steps
- Create branch `95-growth-panel-splitout` and attach this task file.
- Implement `EvolutionPanel` (first) and mount it to `PfSynthControlsPanel` while keeping `PfSynthParamsPanel` intact.
- Add vertical slider CSS and wasm tests for `EvolutionPanel` behavior.

---
Created by investigation on 2026-02-07. Summary and touchpoints are intentionally prescriptive to make the split incremental and low-risk.

## Validation & Construction reference
The following functions/modules are authoritative for validation and for constructing render params from `preset` + scale. Developers implementing the split should consult and reuse these rather than duplicating logic.

- `src/validation.rs`
  - `validate_c(c: u32) -> Result<u32, &'static str>` — enforces `1..=12` for intensity `C`.
  - `validate_scale_px(scale: f64) -> Result<f64, &'static str>` — enforces finite and `>= 12.0` for `r_scale_px`.
  - `validate_theta_domain(minv: Option<f32>, maxv: Option<f32>)` — theta domain structural validation.

- `src/scale_validation.rs`
  - `validate_scale(input: &str, min: u32, max: u32) -> Result<u32, ScaleValidationError>` — used by `RenderScaleSection` for the custom-size input. Constants: `SCALE_MIN`, `SCALE_MAX`.

- `src/components/pfsynth_params_panel.rs`
  - `set_pair` closure: current in-place updater for `preset.evolution` / `preset.yarn`. It performs inline range checks `(0.0..=1.0).contains(&value)` and then updates `preset` and schedules a debounced render via `schedule_render`.
  - Range inputs already use `min="0" max="1" step="0.001"` — copy these attributes for parity.

- `src/components/discrete_number_slider.rs`
  - `quantize_value(value,min,max,d_step)` + `percent_for_index(index,d_step)` — pure helpers for discretizing slider positions; `DiscreteNumberSlider` emits `on_commit(quantized_value)` only. Reuse for evolution/yarn if commit-only discrete behavior desired.

- `src/components/render_scale_section.rs`
  - `RenderScaleSection` — UI glue that uses `scale_validation::validate_scale`, manages custom-mode input, and schedules `RenderRequest::SizeChanged` via a debounced `schedule_render` (250ms). Good candidate to reuse for the `Sizing` panel mount.

- `src/render_orchestrator/payload.rs`
  - `build_canvas_document(preset, activations, muted, domain_mode, r_bias_px, r_scale_px, size)` — canonical construction of `CanvasDocument` and `PfSynthArgs` from `preset`. This is where `y_alpha`, `y_beta`, `e_alpha`, `e_beta`, and `r_scale_px` are read into the args used for hashing and dispatch.
  - `params_from_document(doc)` / `assemble_payload(doc,size,include_label)` — helpers used during dispatch.
  - `apply_activations_and_visibility(...)` — expands traces and applies trace-level theta overrides before render.

- `src/render_orchestrator/service.rs`
  - `OrchestratorService::set_radius_params(r_bias_px, r_scale_px)` and `set_size(RenderSize)` — the UI should call these to keep the orchestrator in sync (see `SplitLayout` usage).

- `src/core.rs`
  - `build_params_from_v(...)` and `render_request_params_payload(...)` — helpers to build request payloads.
  - `R_BIAS_PX` constant and `SD`, `THETA_SEGMENT_WIDTH` — canonical domain constants.
  - `StructuralSkeleton::unit_validator()` and `unit_rectifier()` — helpers that test/rectify `e_alpha/e_beta/y_alpha/y_beta` into unit form (wrap via `rem_euclid(1.0)`). Useful if implementing normalized/wrap behaviour for evolution/yarn inputs.

- `src/components/split_layout.rs`
  - `dispatch_render` / `render_trigger` wiring: canonical location where UI changes are translated into `RenderRequest` + `RenderPayload` and sent to the `RenderDispatcher` / Orchestrator. `SplitLayout` also syncs `r_scale_px` → `Orchestrator::set_radius_params` and `scale_px_state` → `set_size`.

Use these references when implementing input validation, commit semantics, and when converting `preset` + scale into the render payload. The goal is reuse (and test coverage) rather than copy/paste logic.
