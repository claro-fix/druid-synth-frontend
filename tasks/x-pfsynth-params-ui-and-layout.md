# X — PF Synth Params UI & Layout
Status: planned (high-priority impromptu)
Milestone: R1 (core authoring)
Owner: claro-fix (implementation: agentic-llm)
Related: IMPLEMENTATION.md → 11, 12, 14; src/components/{pfsynth_params_panel.rs,activations_grid.rs,split_layout.rs}
Depends on: SplitLayout shell; Toast/Status; Orchestrator debounce/policy

Branch: x-pfsynth-params-ui-and-layout
Task file: tasks/x-pfsynth-params-ui-and-layout.md
Outcome file (on completion): task-outcomes/x-pfsynth-params-ui-and-layout.md
Next:
- Implement aggregate PF Synth Parameters panel and bind to orchestrator

## Purpose
Design and implement a unified, accessible UI for PF Synth user-facing parameters (Intensity, Evolution, Yarn, Scale, Bias) and the Activation Grid within the SplitLayout. Ensure strict validation (no clamping), debounced rendering, and clear data/ARIA semantics.

## Scope
- Left column (Args):
  - PF Synth Parameters panel (Intensity, Eα/Eβ, Yα/Yβ, Scale px, Bias=0)
  - Activation Grid (primes incl. 1), virtualized for large sets
- Right column (Workspace):
  - Runtime header, Primary Canvas Row, History Strip

## UI/Components
- Split shell: `SplitLayout`, `PipNav`
- Left:
  - `PfSynthParamsPanel` (new):
    - Intensity (C): integer 1..12, default 1; reject out-of-range
    - Evolution: Eα/Eβ sliders [0,1], step 0.001; default 1.0; reject out-of-range
    - Yarn: Yα/Yβ sliders [0,1], step 0.001; default 1.0; reject out-of-range
    - Scale (px): number ≥ 12; reject non-finite or <12
    - Bias (px): read-only 0.0
    - Shared 250 ms debounce across all controls (SettingsChanged)
  - `ActivationsGrid` (existing):
    - States: Inactive/Active/Muted
    - Batch ops toolbar, filters (optional), virtualization, A11y keyboard
- Right:
  - `EaselRuntimeHeader`, `PrimaryCanvasRow`, `HistoryStrip`

## DOM/CSS
- Panels: `.panel` wrappers
- Params grid: `display:grid; grid-template-columns: 1fr 1fr; gap: 12px; align-items:center;`
- Right pane variant: `right-pane--current-only|right-pane--with-recent`
- Buttons: `.btn`; metrics: `.metrics`

## A11y
- Labels: `<label for>` on all inputs
- Sliders: `aria-valuemin/max/now`, `aria-label`
- Grid: `role="grid"`; cells with appropriate roles and indices
- History strip: `role="listbox"` with options
- Live regions: `StatusAnnouncer` + toasts

## Error policy
- No clamping; reject invalid input with error toast; state unchanged.
- Coalesce edits into a single 250 ms debounced render.

## Data flow → Request mapping
- v: Activation Grid values with mute-applied zeroing (client-side)
- Intensity → c (integer)
- Eα/Eβ/Yα/Yβ → evolution/yarn scalars
- Scale → r_scale_px; Bias → r_bias_px (0.0)
- Orchestrator builds params payload; policy governs triggering

## Acceptance
- Single Params panel surfaces all six fields with strict validation
- Activation Grid present; large sets remain smooth via virtualization
- Edits across fields/grid coalesce into single debounced renders
- Accessible labels, roles, and keyboard navigation

## Tests
- Unit: validation helpers for Intensity and Scale
- Wasm: slider + number inputs coalesce into single render (via metrics/spy), invalid inputs show toast, grid keyboard nav smoke

## Quality gates
- Build: cargo check — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Render floods during slider drags → shared debounce + max-wait already in place
- Large activation sets → virtualization and filtered ops

## Rollback / roll‑forward
- Rollback: keep existing split panels; disable aggregate panel
- Roll‑forward: bind C param into params payload; add precise numeric inputs alongside sliders

## Docs impact
- README: Add “PF Synth Parameters” section
- CHANGELOG: Unreleased entry for X task
