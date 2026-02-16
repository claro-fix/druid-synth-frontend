# 95a-growth-panel-splitout-yarn — Yarn panel: horizontal Ω/Σ sliders (parity-only)
Status: in-progress
Milestone: R1
Owner: claro-fix (implementation: agentic-llm)
Related: tasks/95-growth-panel-splitout.md
Depends on: 95-growth-panel-splitout
Branch: 95-growth-panel-splitout
Task file: tasks/95a-growth-panel-splitout-yarn.md
Outcome file (on completion): task-outcomes/95a-growth-panel-splitout-yarn.md
Next: Implement component skeleton → Wire into controls → Add tests → QA

## Purpose
Provide a focused, parity-preserving UI panel that exposes the two Yarn parameters (A and B) as horizontal sliders. This task formalizes the UI contract, test hooks, and acceptance criteria so the implementation is low-risk and reversible.

## Scope
- In-scope: implement a new `YarnPanel` Yew component under `src/components/`, panel chrome/CSS tokens, unit tests, and wiring into `PfSynthControlsPanel`.
- Out-of-scope: changing `PfSynthPreset` shape, backend changes, persistence keys, telemetry, or introducing new controls or behaviours beyond parity.

## Assumptions & constraints
- Preserve existing debounced render scheduling semantics (250ms) and use the shared `set_pair` + `schedule_render` updater from `src/components/pfsynth_params_panel.rs`.
- Preserve test hooks and `id` attributes used by existing tests (notably `p-y-a` and `p-y-b`).
- Numeric domains: yarn values in `[0.0, 2.0]`, slider `step=0.001` and visible readouts formatted to 3 decimals.

## Invariants & contracts
- Debounce interval: 250 ms (use existing `schedule_render`).
- IDs: `p-y-a`, `p-y-b` must remain stable.
- Data-testids: `panel-yarn`, `panel-yarn-y-a-slider`, `panel-yarn-y-b-slider`, and value/label testids must be present.

## Deliverables
- `src/components/yarn_panel.rs` implementing `YarnPanel`.
- Export entry in `src/components/mod.rs`.
- CSS tokens/classes in `style/evolyarn.css`: `.yarn-panel`, `.yarn-row`, `.yarn-label`, `.yarn-slider`, `.yarn-value`.
- Unit tests that cover DOM mount, keyboard accessibility, value formatting, commit behavior, and debounce scheduling.
- Short PR with visual QA screenshots and review notes.

## Acceptance (verifier checklist)
- [ ] `data-testid="panel-yarn"` mounts and contains two sliders with ids `p-y-a` and `p-y-b`.
- [ ] Visible glyphs are `Ω` (Yarn A) and `Σ` (Yarn B) to the left of their sliders and carry `data-testid` labels.
- [ ] Numeric outputs display values to 3 decimals and reflect `preset.yarn.alpha` / `preset.yarn.beta` on mount.
- [ ] Committing a value (change/blur) calls the shared `set_pair("yarn", ...)` updater and results in a debounced `schedule_render` call.
- [ ] Rapid drags do not immediately bypass the 250ms debounce (scheduler fires after debounce period).

## Tasks
- [ ] Format this task file to match `TASK_TEMPLATE.md` (meta, fields, Next).
- [ ] Add `src/components/yarn_panel.rs` skeleton and export it.
- [ ] Copy/align horizontal slider markup from `src/components/pfsynth_params_panel.rs` preserving `id`/`data-testid`.
- [ ] Wire `YarnPanel` to receive `preset: UseStateHandle<pf_synth_shared::PfSynthPreset>` and the shared updater.
- [ ] Add CSS tokens and small visual QA pass to confirm typography/spacing.
- [ ] Add unit tests and run `cargo test` checks.

## Implementation details (contract)

- Panel chrome & placement
  - Render as a sidebar panel in the Synthesizer Controls rail; add `data-testid="panel-yarn"` and `role="region"` with `aria-label="Yarn"`.
  - Use existing panel heading style with visible text "Yarn".

- Layout & classes
  - Two stacked rows; each row contains:
    - `.yarn-label` — fixed-width left column containing the uppercase Greek glyph (`Ω` / `Σ`).
    - `.yarn-slider` — flexible column with `input[type=range]` and an inline numeric `output` to the right.

- IDs & test hooks
  - Preserve `id="p-y-a"` and `id="p-y-b"`.
  - Add `data-testid` attributes: `panel-yarn-y-a-slider`, `panel-yarn-y-b-slider`, `panel-yarn-y-a-value`, `panel-yarn-y-b-value`, `panel-yarn-y-a-label`, `panel-yarn-y-b-label`.

- Slider attributes & formatting
  - `min="0"` `max="2"` `step="0.001"`.
  - Visible numeric `output` formatted to 3 decimal places (fixed-width formatting).

- Labels & typography
  - Glyphs: `Ω` for Yarn A, `Σ` for Yarn B placed left of sliders.
  - Font-family: `EB Garamond` (registered in `style/fonts.css`) with `font-weight: 700` (700/800 preferred) to ensure contrast.

- Accessibility
  - Use `<label for=...>` and/or `aria-labelledby` referencing a visually-hidden descriptive span (e.g., `Yarn A (Omega)`).
  - Panel container uses `role="region"` + `aria-label="Yarn"`.

- Behavior & data flow
  - Read initial values from `preset.yarn.alpha`/`preset.yarn.beta` on mount.
  - `oninput`: update the visible `output` immediately (3-decimal precision).
  - `onchange` / `onblur`: commit via the shared `set_pair("yarn", ...)` updater so validation and `schedule_render` are centralized.
  - Do not add direct render dispatches; rely on the shared debounce path (250ms).

## Tests & verification
- Unit tests (Rust / Yew harness): mount `YarnPanel`, assert DOM testids and initial values, assert label glyphs.

## References
- `src/components/pfsynth_params_panel.rs` — source of truth for the current Yarn rows and the `set_pair` + `schedule_render` helpers.
- `src/components/discrete_number_slider.rs` — helpers if commit-only discretization is required.
- `src/render_orchestrator/payload.rs` — `build_canvas_document()` reads `preset.yarn.alpha` / `beta` into render args.
- `style/evolyarn.css` and `style/fonts.css` — tokens and typography registration (use EB Garamond bold/heavy for glyphs).

## Edge cases & constraints
- Do not change `PfSynthPreset` or other persistent shapes.
- Do not add new persistence keys, telemetry, or unrelated UI features.

## Quality gates
- Build: `cargo check`
- Tests: `cargo test` 


## Rollback / roll-forward
- Rollback: revert `src/components/yarn_panel.rs` and restore `PfSynthParamsPanel` references.
- Roll-forward: add small follow-up tasks to adjust spacing or aria labels if QA requests.

## Definition of Done
- [ ] Code added and exported in `src/components/mod.rs`.
- [ ] Tests added and green.
- [ ] PR created with visual QA notes.
- [ ] Task outcome file authored under `task-outcomes/`.


Purpose
- Provide a focused, parity-preserving UI panel that exposes the two Yarn parameters (A and B) as horizontal sliders. This panel replaces the Yarn rows currently embedded in `PfSynthParamsPanel` but must preserve behavior, ids, and test hooks during migration.

Scope (strict)
- Implement the Yarn UI surface only: two horizontal sliders with left-side uppercase Greek labels (`Ω` for Yarn A, `Σ` for Yarn B), numeric value display, and the same commit/validation semantics used today. Do not introduce new features, additional controls, or persistence changes.

Panel chrome & placement
- Container: render as a standard sidebar panel in the Synthesizer Controls rail; supply `data-testid="panel-yarn"` and `role="region"` with `aria-label="Yarn"`.
- Heading: use the existing panel heading style (an `<h3>` or `section` header) with visible text "Yarn". Keep markup/visual weight consistent with other panels in the rail.

Layout & classes (visual exactness)
- Panel-level classes: include `panel` + `panel--compact` (or project-equivalent); internal wrapper add `yarn-panel`.
- Per-row layout: two full-width rows stacked vertically. Each row uses classes:
  - `.yarn-row` — horizontal flex container.
  - `.yarn-label` — fixed-width left column for the Greek glyph (suggest 32px width or tokenized control width).
  - `.yarn-slider` — flexible column containing the native `input[type=range]` control and an inline numeric `output` to its right.

IDs and test hooks (backwards-compatible)
- Preserve the existing input ids for compatibility with tests and any external references: `p-y-a` (Yarn A slider) and `p-y-b` (Yarn B slider).
- Add stable data-testids for component tests:
  - `data-testid="panel-yarn"` — panel container
  - `data-testid="panel-yarn-y-a-slider"` — `input[type=range]` for Yarn A
  - `data-testid="panel-yarn-y-b-slider"` — `input[type=range]` for Yarn B
  - `data-testid="panel-yarn-y-a-value"` / `panel-yarn-y-b-value` — visible numeric output elements showing the value formatted to 3 decimals
  - `data-testid="panel-yarn-y-a-label"` / `panel-yarn-y-b-label` — the left Greek glyph elements

Slider attributes & formatting
- Use native range inputs with attributes to match existing behaviour and precision:
  - `min="0"` `max="2"` `step="0.001"` — numeric domain is `[0.0, 2.0]` (task-scoped constraint), step granularity 0.001.
  - Value formatting in the adjacent `output` must use 3-decimal fixed formatting so visible readouts match existing UI precision.

Labels (glyph placement & styling)
- Visible glyphs: use the uppercase Greek letters shown visually to the left of their sliders:
  - Yarn A label: `Ω` (uppercase Omega)
  - Yarn B label: `Σ` (uppercase Sigma)
- Typographic rules for the glyphs:
  - Font-family: `EB Garamond` (registered in `style/fonts.css`).
  - Font-weight: bold/heavy (prefer `700` or `800`) to ensure strong visual contrast — use the variable-weight face or static bold/extra-bold fallback.
  - Size: match the control token for labels used elsewhere (approx same cap-height as `.param-label`).
  - The glyph itself is visible text (not an icon). For screen-readers expose an accessible name (see A11y below).

Accessibility
- Each slider must be fully accessible via keyboard and assistive tech.
  - Prefer explicit `label` elements: `<label for="p-y-a">` wrapping the visible glyph, plus a visually-hidden text node or `aria-label` carrying the human-readable name — e.g., `aria-label="Yarn A (Omega)"` or a hidden `<span class="sr-only">Yarn A</span>` referenced by `aria-labelledby`.
  - Use `role="group"` or `role="region"` for the panel container with `aria-label="Yarn"` to provide a described region.
  - `input[type=range]` supports native keyboard step behavior; ensure `step="0.001"` is present.

Behavior & data flow (event contract)
- Read initial values from `preset.yarn.alpha` and `preset.yarn.beta` on mount and update inputs to reflect those values.
- On user interaction:
  - `oninput`: Update the visual `output` immediately to show live value to 3 decimals; do not commit state to the canonical `preset` on every pixel event unless the existing `set_pair` helper already handles in-place updates. Prefer the same behavior as the current combined panel (parity required).
  - `onchange` / `onblur` (commit): Call the shared updater (the existing `set_pair` closure in `src/components/pfsynth_params_panel.rs`) using the same API shape: `set_pair("yarn", Some(alpha_value), None)` for Yarn A, and `set_pair("yarn", None, Some(beta_value))` for Yarn B. This preserves the single-point validation and the `schedule_render` debounce behavior.
  - Validation: rely on `set_pair` to perform range-check semantics; `set_pair` should reject values outside `[0.0, 2.0]` (if it does not, add a guard in the shared helper). On invalid input surface a toast message exactly as the current panel does.
  - Scheduling: the commit must trigger the same debounced render path (250ms) currently implemented by `schedule_render` so no explicit render dispatch is added in the Yarn panel itself.

Integration points (exact references)
- Use the shared updater already present in `src/components/pfsynth_params_panel.rs` (the `set_pair` closure) with `which == "yarn"` so that updates mutate `preset.yarn` and then `preset.set(p)` before calling the debounced `schedule_render`.
- Preserve `data-testid` values and `id` attributes to minimize test churn.

Styling tokens & CSS guidance (non-code)
- Classes: `.yarn-panel`, `.yarn-row`, `.yarn-label`, `.yarn-slider`, `.yarn-value`.
- Label styling: `.yarn-label { font-family: "EB Garamond", serif; font-weight: 700; }` (implementation detail, not required here). Ensure spacing tokens match `.param-row` rhythm in `style/evolyarn.css`.

Tests & acceptance checks (explicit)
- Unit / integration tests should assert:
  1. The panel mounts with `data-testid="panel-yarn"` and the two sliders exist with ids `p-y-a` and `p-y-b`.
  2. The visible glyphs are `Ω` and `Σ` respectively and the glyph elements carry `data-testid` labels for DOM tests.
  3. Changing a slider's value commits via `set_pair("yarn", ...)` and results in a call to `schedule_render` (use the same mocked dispatcher pattern used in existing panel tests).
  4. Numeric output shows a 3-decimal value matching the underlying `preset.yarn.*` value.
  5. Rapid drags do not bypass the 250ms debounce (i.e., the scheduler is invoked after the debounce period).

Edge cases & constraints
- Do not change the `preset` shape or API. The Yarn panel must mutate `preset.yarn` only via the canonical updater.
- Do not add persistence keys, telemetry, or feature flags as part of this task.

Next steps for implementer
1. Copy the horizontal Yarn rows from `src/components/pfsynth_params_panel.rs` into the new `YarnPanel` component, preserving `id` and `data-testid` values.
2. Wire the component to receive `preset: UseStateHandle<pf_synth_shared::PfSynthPreset>` and `render_trigger: Callback<crate::render_dispatcher::RenderRequest>` (both already available to `PfSynthControlsPanel`).
3. Use the shared `set_pair` + `schedule_render` helper (or extract it into a small reusable function) so the Yarn panel does not duplicate validation or debouncing logic.
4. Add the `panel-yarn` CSS tokens and request a small visual QA pass verifying glyph weights (700/800) and horizontal alignment.

Acceptance (finish criteria)
- The Yarn panel visually matches the layout described above, uses uppercase `Ω`/`Σ` to the left of the sliders in EB Garamond bold/heavy, preserves `id`/`data-testid` hooks, and triggers the same debounced render pipeline on commit.

## Reused functions & structs (Yarn)

- `src/components/discrete_number_slider.rs`
  - `quantize_value(value: f64, min: f64, max: f64, d_step: f64) -> f64` — quantize a raw float to the nearest discrete step.
  - `percent_for_index(index: usize, d_step: f64) -> f64` — compute a percent position for an index (inverse mapping).
  - `DiscreteNumberSlider` — commit-only slider molecule used elsewhere; it exposes an `on_commit` callback which receives a quantized numeric value. Prefer this component for parity and testability.

- `src/components/pfsynth_params_panel.rs`
  - `set_pair` closure: the canonical updater for `preset.yarn` / `preset.evolution`. Use this single updater from the new `YarnPanel` on commit (e.g., `set_pair("yarn", Some(alpha), None)`).
  - `schedule_render`: the debounced 250ms render scheduler; do not bypass this path—call it indirectly via `set_pair` or the shared updater helper.

- `src/render_orchestrator/payload.rs`
  - `build_canvas_document(...)`, `params_from_document(...)`, `assemble_payload(...)`, `apply_activations_and_visibility(...)` — canonical render assembly helpers. Use these to validate end-to-end parity (new panel → same payload).

- `src/render_orchestrator/service.rs`
  - `OrchestratorService::set_radius_params(r_bias_px, r_scale_px)` and `set_size(RenderSize)` — orchestrator sync functions; keep wiring through `SplitLayout`/shared helpers.

- `src/core.rs`
  - `StructuralSkeleton::unit_validator()`, `unit_rectifier()` — helpers for normalizing/wrapping evolution/yarn values when necessary.

- `src/validation.rs`
  - `validate_theta_domain(...)`, `validate_scale_px(...)`, `validate_c(...)` — prefer these validators to ad-hoc checks.

- `src/scale_validation.rs`
  - `validate_scale(...)`, `SCALE_MIN`, `SCALE_MAX` — used by `RenderScaleSection` for custom-size inputs.

- `src/components/mod.rs`
  - Export entry for the new `yarn_panel` component.

- `src/components/pf_synth_controls_panel.rs`
  - Mount point for the new panels; `SplitLayout` passes authoritative state down to this component.

Implementation notes (Yarn)

- Use `DiscreteNumberSlider` as the primary slider molecule for Yarn rows. Configure commit-only semantics: display live feedback (3-decimal) during drag via the slider's live event, but only update `preset` on `on_commit`. If `DiscreteNumberSlider` exposes an index/step API, compute `d_step` so that quantization corresponds to `0.001` (e.g., `steps = ((max - min) / 0.001).round()`), or simply call `quantize_value()` inside `on_commit` to derive the exact 3-decimal value.
- Preserve ids `p-y-a` and `p-y-b`, and the `data-testid` hooks declared earlier.
- Tests should assert that `on_commit` triggers `set_pair("yarn", ...)` and that `schedule_render` is scheduled (mock dispatcher), and that numeric output shows 3-decimal values.

Use these references when implementing input validation, commit semantics, and when converting `preset` + scale into the render payload. The goal is reuse (and test coverage) rather than copy/paste logic.
