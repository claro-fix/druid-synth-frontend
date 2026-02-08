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

## 95c-growth-panel-splitout-sizing — Sizing panel + `C` intensity
Status: in-progress
Milestone: R1
Owner: claro-fix (implementation: agentic-llm)
Related: tasks/95-growth-panel-splitout.md
Depends on: 95-growth-panel-splitout
Branch: 95-growth-panel-splitout
Task file: tasks/95c-growth-panel-splitout-sizing.md
Outcome file (on completion): task-outcomes/95c-growth-panel-splitout-sizing.md
Next: Implement component skeleton → Wire into controls → Add tests → QA

## Purpose
Recover and centralize the sizing (zoom/scale) controls and the `C` (intensity) control into a single `Sizing` panel. `C` (intensity) was present previously (`p-c`) but not included in the split; this task restores that control and specifies exact validation, wiring, and test hooks.

## Scope
- In-scope: implement `SizingPanel` under `src/components/` that mounts/uses `RenderScaleSection` for scale/zoom and adds an intensity control for `preset.c` (id `p-c`). Add CSS tokens if needed and tests.
- Out-of-scope: changing `PfSynthPreset` shape, backend changes, persistence keys, telemetry, or new UI features beyond parity and recovery of `C`.

## Assumptions & constraints
- Reuse `RenderScaleSection` (`src/components/render_scale_section.rs`) for the scale/zoom UI to preserve validation and orchestrator sync behaviour.
- `C` (intensity) domain: integer `1..=12` enforced by `validate_c` in `src/validation.rs`.
- Preserve debounced render scheduling semantics (250ms) for commits. `RenderScaleSection` already schedules size changes; `C` updates must trigger the same debounced path.

## Invariants & contracts
- Debounce interval: 250 ms.
- IDs: `p-scale` (existing) and `p-c` must remain stable for test/backwards compatibility.
- Data-testids: `panel-sizing`, `panel-sizing-scale`, `panel-sizing-scale-value`, `panel-sizing-c`, `panel-sizing-c-value` must be present.

## Deliverables
- `src/components/sizing_panel.rs` implementing `SizingPanel`.
- Export entry in `src/components/mod.rs`.
- Minimal CSS tokens/classes in `style/evolyarn.css` if necessary: `.sizing-panel`, `.sizing-row`, `.sizing-label`, `.sizing-control`.
- Unit + WASM tests covering mount, value formatting, validation, commit semantics, and debounce scheduling.

## Acceptance (verifier checklist)
- [ ] `data-testid="panel-sizing"` mounts and contains the scale control and a `C` intensity control with id `p-c`.
- [ ] Scale control behavior matches `RenderScaleSection` (validation, custom-size entry, and orchestrator sync via `set_size` / `set_radius_params`).
- [ ] `C` control validates integers 1..=12 using `validate_c` and displays an error/toast for invalid input.
- [ ] Committing `C` calls a shared setter (or extracted helper) that updates `preset.c`, calls `preset.set(p)`, and schedules a debounced render via the canonical `schedule_render`.
- [ ] All changes preserve existing orchestrator interactions and do not dispatch renders synchronously outside the shared debounce path.

## Tasks
- [ ] Add `src/components/sizing_panel.rs` skeleton and export it from `src/components/mod.rs`.
- [ ] Mount / wrap `RenderScaleSection` inside `SizingPanel` for scale UI (preserve `RenderScaleSection` API and data-testids).
- [ ] Add `C` intensity control (id `p-c`) — prefer a compact numeric stepper plus optional slider; ensure keyboard accessibility and integer-only validation.
- [ ] Wire `C` commits to a shared setter that uses `validate_c` and `schedule_render`.
- [ ] Add tests and run `cargo test` / wasm checks.

## Implementation details (contract)

- Panel chrome & placement
  - Render as a sidebar panel in the Synthesizer Controls rail; add `data-testid="panel-sizing"` and `role="region"` with `aria-label="Sizing"`.
  - Heading: visible text "Sizing" with the same rail-card chrome as other panels.

- Layout & classes
  - Two main rows inside the panel:
    1. Scale / Zoom row: contains the `RenderScaleSection` or a trimmed mount of it. Add `data-testid="panel-sizing-scale"` on the main scale container and `data-testid="panel-sizing-scale-value"` for any visible numeric readout.
    2. Intensity (`C`) row: left label (text "C" or hidden/readable label) and right control. Use classes `.sizing-row`, `.sizing-label`, `.sizing-control`.

- IDs & test hooks
  - Preserve `p-scale` and `p-c` ids if present in current markup; otherwise add `id="p-c"` on the intensity input.
  - Add stable data-testids: `panel-sizing`, `panel-sizing-scale`, `panel-sizing-scale-value`, `panel-sizing-c`, `panel-sizing-c-value`.

- Scale attributes & formatting
  - Let `RenderScaleSection` handle scale attributes, validation (`validate_scale`) and formatting. Do not duplicate its logic; wrap it.

- `C` (intensity) attributes & formatting
  - `type="number"` input or discrete slider with `min="1"` `max="12"` `step="1"`.
  - Visible numeric output should render as an integer (no decimals).

- Accessibility
  - `label` for the intensity input with `for="p-c"` and a visually-hidden descriptive span if needed (e.g., "Intensity (C)").
  - Panel container uses `role="region"` + `aria-label="Sizing"`.

- Behavior & data flow
  - Scale: mount `RenderScaleSection` which reads `scale_px_state` / `r_scale_px` and schedules `RenderRequest::SizeChanged` via its internal debounced path; `RenderScaleSection` should also call `OrchestratorService::set_radius_params` / `set_size` as necessary (reuse existing wiring).
  - `C` intensity:
    - On mount read `preset.c` and display it in the numeric control.
    - On `input` show live numeric feedback (no commit to `preset` until commit event).
    - On commit (`change`/`blur`/`enter`) perform `validate_c(value)` (import from `src/validation.rs`). If valid:
      1. Update a copy of `preset` with the new `c` value and call `preset.set(p)`.
      2. Call the shared `schedule_render` (the same debounced path used by `set_pair`).
    - If invalid: surface the same toast error message used elsewhere and do not update `preset`.

## Tests & verification
- Unit tests: mount `SizingPanel` and assert `panel-sizing` and controls exist, and initial values match `preset`.
- WASM tests: simulate changing `C` to a valid value and assert `preset.set` was called and `schedule_render` scheduled; simulate invalid value and assert a toast/error was shown and `preset` not updated.

## References
- `src/components/render_scale_section.rs` — reuse this component for scale/zoom UI and validation.
- `src/validation.rs::validate_c` — authoritative validator for `C` (1..=12).
- `src/components/pfsynth_params_panel.rs` — check existing `p-c` wiring and `schedule_render` usage for parity.
- `src/render_orchestrator/service.rs` — `OrchestratorService::set_radius_params` / `set_size` for orchestrator sync.

## Edge cases & constraints
- `C` must remain an integer in 1..=12; reject floats or out-of-range values.
- Do not change `PfSynthPreset` or add persistence/telemetry.

## Quality gates
- Build: `cargo check` — PASS
- Tests: `cargo test` — PASS
- WASM tests: run locally if available — PASS

## Rollback / roll-forward
- Rollback: revert `src/components/sizing_panel.rs` and restore any `PfSynthParamsPanel` references.
- Roll-forward: small follow-ups to refine spacing or replace numeric input with a discrete slider if QA prefers.

## Definition of Done
- [ ] Code added and exported in `src/components/mod.rs`.
- [ ] Tests added and green.
- [ ] PR created with visual QA notes.
- [ ] Task outcome file authored under `task-outcomes/`.

