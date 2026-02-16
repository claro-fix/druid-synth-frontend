# 95b-growth-panel-splitout-evolution — Evolution panel: vertical α/β sliders (parity-only)
Status: in-progress
Milestone: R1
Owner: claro-fix (implementation: agentic-llm)
Related: tasks/95-growth-panel-splitout.md
Depends on: 95-growth-panel-splitout
Branch: 95-growth-panel-splitout
Task file: tasks/95b-growth-panel-splitout-evolution.md
Outcome file (on completion): task-outcomes/95b-growth-panel-splitout-evolution.md
Next: Implement component skeleton → Wire into controls → Add tests → QA

## Purpose
Provide a focused, parity-preserving UI panel that exposes the two Evolution parameters (α and β) as vertical sliders. This task defines the exact UI contract, test hooks, and acceptance criteria so the implementation is low-risk and reversible.

## Scope
- In-scope: implement a new `EvolutionPanel` Yew component under `src/components/`, panel chrome/CSS tokens for vertical sliders, unit/wasm tests, and wiring into `PfSynthControlsPanel`.
- Out-of-scope: changing `PfSynthPreset` shape, backend changes, persistence keys, telemetry, or introducing new controls or behaviours beyond parity.

## Assumptions & constraints
- Preserve existing debounced render scheduling semantics (250ms) and use the shared `set_pair` + `schedule_render` updater from `src/components/pfsynth_params_panel.rs`.
- Preserve test hooks and `id` attributes used by existing tests (notably `p-e-a` and `p-e-b`).
- Numeric domains: evolution values in `[0.0, 1.0]`, quantization subdivides the range by the Steps dropdown (defaults to 4 ⇒ 0.25 increments) with visible readouts formatted to 3 decimals.
- Visual placement: `α` (lowercase alpha) is shown beneath the left vertical slider; `β` (lowercase beta) beneath the right vertical slider.

## Invariants & contracts
- Debounce interval: 250 ms (use existing `schedule_render`).
- IDs: `p-e-a`, `p-e-b` must remain stable.
- Data-testids: `panel-evolution`, `panel-evolution-e-a-slider`, `panel-evolution-e-b-slider`, and value/label testids must be present.

## Deliverables
- `src/components/evolution_panel.rs` implementing `EvolutionPanel`.
- Export entry in `src/components/mod.rs`.
- CSS tokens/classes in `style/components/growth_panel.css`: `.evolution-panel`, `.evolution-column`, `.vertical-slider`, `.evolution-label`, `.evolution-value`.
- Unit + WASM tests that cover DOM mount, keyboard accessibility, value formatting, commit behavior, and debounce scheduling.
- Short PR with visual QA screenshots and review notes.

## Acceptance (verifier checklist)
- [ ] `data-testid="panel-evolution"` mounts and contains two vertical sliders with ids `p-e-a` and `p-e-b`.
- [ ] Visible glyphs are lowercase `α` (left) and `β` (right) placed underneath each vertical slider and carry `data-testid` labels.
- [ ] Numeric outputs display values to 3 decimals and reflect `preset.evolution.alpha` / `preset.evolution.beta` on mount.
- [ ] Committing a value (change/blur) calls the shared `set_pair("evolution", ...)` updater and results in a debounced `schedule_render` call.
- [ ] Rapid drags do not immediately bypass the 250ms debounce (scheduler fires after debounce period).

## Tasks
- [ ] Add `src/components/evolution_panel.rs` skeleton and export it from `src/components/mod.rs`.
- [ ] Copy/align vertical slider markup from `src/components/pfsynth_params_panel.rs` preserving `id`/`data-testid`.
- [ ] Wire `EvolutionPanel` to receive `preset: UseStateHandle<pf_synth_shared::PfSynthPreset>` and the shared updater.
- [ ] Add vertical-slider CSS tokens and request a small visual QA pass confirming label placement beneath sliders.
- [ ] Add unit + wasm tests and run `cargo test` / wasm checks.

## Implementation details (contract)

- Panel chrome & placement
  - Render as a sidebar panel in the Synthesizer Controls rail; add `data-testid="panel-evolution"` and `role="region"` with `aria-label="Evolution"`.
  - Use existing panel heading style with visible text "Evolution" and matching rail-card chrome.

- Layout & classes
  - Two-column layout: left and right columns each contain a vertically-oriented slider.
  - Column classes: `.evolution-column` (left / right) and a shared `.vertical-slider` wrapper for the actual `input[type=range]`.
  - Place the lowercase glyphs underneath each slider inside `.evolution-label` elements (left column: `α`, right column: `β`).

- IDs & test hooks
  - Preserve `id="p-e-a"` and `id="p-e-b"` on the `input[type=range]` elements.
  - Add `data-testid` attributes: `panel-evolution-e-a-slider`, `panel-evolution-e-b-slider`, `panel-evolution-e-a-value`, `panel-evolution-e-b-value`, `panel-evolution-e-a-label`, `panel-evolution-e-b-label`.

- Slider attributes & formatting
  - `min="0"`, `max="1"`, and `step` derived from the selected Steps subdivision count (N buckets across the domain, default N=4).
  - Visible numeric `output` formatted to 3 decimal places.
  - Include `aria-orientation="vertical"` on the slider for assistive tech clarity.

- Labels & typography
  - Glyphs: lowercase `α` and `β` placed beneath each slider.
  - Font-family: `EB Garamond` (registered in `style/fonts.css`) with `font-weight: 700` (700/800 preferred) to ensure visual consistency with other Greek labels.

- Accessibility
  - Use `<label for=...>` and/or `aria-labelledby` referencing a visually-hidden descriptive span (e.g., `Evolution alpha` and `Evolution beta`).
  - Panel container uses `role="region"` + `aria-label="Evolution"`.
  - Ensure `input[type=range]` remains keyboard operable; include `aria-orientation="vertical"`.

- Behavior & data flow
  - Read initial values from `preset.evolution.alpha` / `preset.evolution.beta` on mount and set the sliders accordingly.
  - `oninput`: update the visible `output` immediately (3-decimal precision) so users see live feedback while dragging.
  - `onchange` / `onblur`: commit via the shared `set_pair("evolution", ...)` updater so validation and `schedule_render` are centralized.
  - Validation: rely on `set_pair` to enforce `[0.0, 1.0]` range and surface toast messages on invalid input (mirrors current behavior).
  - Scheduling: do not dispatch renders directly from the panel; rely on the shared debounced `schedule_render` (250ms) to trigger `RenderRequest`s.

## Tests & verification
- Unit tests (Rust / Yew harness): mount `EvolutionPanel`, assert DOM testids and initial values, assert label glyphs and placement.
- WASM tests: simulate keyboard + drag interactions, assert `set_pair` invoked and `schedule_render` scheduled after 250ms (use mocked dispatcher pattern from existing panel tests).

## Reused functions & structs (Evolution)

- `src/components/discrete_number_slider.rs`
  - `quantize_value(value: f64, min: f64, max: f64, d_step: usize) -> (usize, f64)`
  - `percent_for_index(index: usize, d_step: usize) -> f32`
  - `DiscreteNumberSlider` — prefer this commit-only slider molecule for the vertical evolution sliders so the component remains testable and consistent with other sliders.

- `src/components/pfsynth_params_panel.rs`
  - `set_pair` closure: canonical updater for `preset.evolution` / `preset.yarn`. Use `set_pair("evolution", Some(a), None)` on commit.
  - `schedule_render`: shared 250ms debounced scheduler — do not bypass this path.

- `src/render_orchestrator/payload.rs`
  - `build_canvas_document(...)`, `params_from_document(...)`, `assemble_payload(...)`, `apply_activations_and_visibility(...)` — canonical render assembly helpers for validation.

- `src/render_orchestrator/service.rs`
  - `OrchestratorService::set_radius_params` and `set_size` — keep orchestrator sync through shared updaters.

- `src/core.rs`
  - `StructuralSkeleton::unit_validator()`, `unit_rectifier()` — use to normalize/wrap alpha/beta values when parity requires wrapping behavior.

- `src/validation.rs`
  - `validate_theta_domain(...)`, `validate_scale_px(...)`, `validate_c(...)` — authoritative validators.

- `src/components/mod.rs`
  - Export entry for `evolution_panel`.

Implementation notes (Evolution)

- Use `DiscreteNumberSlider` configured for the evolution domain (`min=0`, `max=1`) and commit-only behavior. Present sliders in a two-column vertical layout with `aria-orientation="vertical"` and place lowercase `α` and `β` labels beneath each slider.
- Quantization follows the Steps dropdown: use `d_step = selected_n` subdivisions across `[0.0, 1.0]` (default 4) and keep the visible readout at 3 decimals; call `quantize_value()` with the active `d_step` when handling `oninput`/`on_commit`.
- `oninput` may update a visual `output` for live feedback but commits should go through `set_pair` (preserves central validation and `schedule_render`).

## Edge cases & constraints
- Do not change `PfSynthPreset` or other persistent shapes.
- Do not add persistence keys, telemetry, or unrelated UI features.

## Quality gates
- Build: `cargo check` — PASS
- Tests: `cargo test` — PASS
- WASM tests: run locally if available — PASS

## Rollback / roll-forward
- Rollback: revert `src/components/evolution_panel.rs` and restore `PfSynthParamsPanel` references.
- Roll-forward: small follow-ups for spacing or aria tweaks if QA requests.

## Definition of Done
- [ ] Code added and exported in `src/components/mod.rs`.
- [ ] Tests added and green.
- [ ] PR created with visual QA notes.
- [ ] Task outcome file authored under `task-outcomes/`.
