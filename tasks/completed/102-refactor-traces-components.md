# 102-refactor-traces-components — Extract Traces into Controlled Components
Status: done
Milestone: R2
Owner: claro-fix (implementation: agentic-llm)

Branch: 102-refactor-traces-components
Task file: tasks/102-refactor-traces-components.md
Outcome file (on completion): task-outcomes/102-refactor-traces-components.md

Purpose
-------
Split the large `LayerInspector`/`layer_inspector.rs` traces-related logic into a small set of focused, controlled Yew function components. The goal is strictly structural: improve testability and reduce file size by extracting presentational components that receive props and emit callbacks. No behaviour, data-shape, or persistence changes are allowed — this must be a pure refactor.

Motivation
----------
- The `layer_inspector.rs` file is a god file with both presentation and mutation logic for traces; splitting increases readability.
- Controlled components (props + callbacks only) make unit testing and later reuse easier and enforce determinism (parent owns state).

Scope
-----
In-scope:
- Add new module `src/components/traces/` containing small function components that mirror the current trace UI: `TraceList`, `TraceRow`, `TraceControls` (slider, mode buttons, color chips, fill alpha), and any tiny helpers that are pure.
- Add unit tests for pure helpers and a test file that verifies props/callbacks wiring for the new components (see Tests below).
- Replace the inline trace markup in `layer_inspector.rs` with imports & usage of the new components. The parent (`LayerInspector`) remains the single owner of state and will pass callbacks such as `on_update_trace_field(...)` that call `update_trace_at_idx` (or reuse existing closures).

Out-of-scope:
- No change to the underlying models (`LayerMeta`, `TraceState`, `CanvasEntry`, etc.).
- No new data persistence, no changing of test IDs, ARIA attributes, or semantics.
- No UI behaviour changes (keyboard handling, ordering, selection logic must remain identical).

Invariants & Contracts
----------------------
- Controlled components only: no component must own mutable app state (UseStateHandle) — only `Props` + `Callback`.
- Preserve all `data-testid` attributes and ARIA attributes exactly as present now.
- `LayerInspector` remains the source of truth for `metas_state`, `selected_trace`, and `entry` updates. New components call callbacks reported in props; parent executes `update_trace_at_idx`/`update_trace_at` as before.
- Keep performance characteristics: avoid cloning large vectors; prefer passing small values (index, primitive payloads) and keep heavy memoization in the parent.

Deliverables
------------
- New module: `src/components/traces/mod.rs` with public submodules:
  - `trace_list.rs` — maps `meta.traces` → list of `TraceRow` components; builds per-row callbacks.
  - `trace_row.rs` — presentational row, renders layout areas (`a-left`, `a-center`, `a-right`, `b-*`, `c-*`) and receives props for labels/values and callbacks for each action.
  - `trace_controls.rs` — small leaf components (e.g., `StrokeWidthSlider`, `RenderModeToggle`, `FillControls`) used by `TraceRow`.
  - `helpers.rs` — small pure helpers extracted from `layer_inspector.rs` (e.g., `display_theta_preset_for_trace`, `trace_preset_window_wrapper`) and unit-tested.
- New tests: `tests/traces_components_split.rs` (or `src/components/traces/tests.rs`) with unit tests for helpers and simple controlled-component wiring tests.
- Update `src/components/layer_inspector.rs` to import and use the new components, replacing the trace-row markup with `TraceList` usage.

Acceptance Criteria
-------------------
- `cargo check` and `cargo test` pass with no changes to existing tests failing.
- New unit tests for extracted helpers pass.
- All `data-testid` values referenced by tests remain present (e.g., `trace-stroke-width-{id}`, `trace-mode-stroke-{id}`, etc.).
- Behavior verified: updating a control in a row results in the same `metas` mutation via `update_trace_at_idx` as before (covered by existing layer_inspector mutation tests).

Implementation Steps (linear, refactor-safe)
------------------------------------------
1. Create module skeleton
   - Add `src/components/traces/mod.rs` with `pub mod trace_list; pub mod trace_row; pub mod trace_controls; pub mod helpers;` and `pub use` exports.

2. Extract small pure helpers first (safe, testable)
   - From `layer_inspector.rs`, identify and move pure fns used only by the traces UI into `helpers.rs`.
   - Add unit tests in `src/components/traces/helpers.rs` or in `tests/traces_components_split.rs` covering numeric formatting and preset window lookup.

3. Implement presentational leaf components
   - `trace_controls.rs` provides small, focused components for the slider, render-mode buttons, color chip + picker triggers, and fill alpha numeric input.
   - Each component must be controlled: receive value props and emit `Callback<...>` on user action. For example:
     - `StrokeWidthSliderProps { value: f64, min: f64, max: f64, step: f64, on_commit: Callback<f64>, id: Option<String>, aria_label: Option<String> }`
     - `RenderModeToggleProps { mode: TraceRenderMode, on_change: Callback<TraceRenderMode> }`
     - `ColorChipProps { color: Color, on_open_picker: Callback<()> }`
   - Do not call `update_trace_at_idx` directly inside leaf components — parent wires them.

4. Implement `TraceRow` (presentational)
   - Accept props: `layer_idx: usize`, `trace_idx: usize`, `trace: TraceState` (or flattened primitives where helpful), `on_update_stroke_width: Callback<f64>`, `on_change_render_mode: Callback<TraceRenderMode>`, `on_toggle_fill: Callback<bool>`, `on_open_stroke_picker: Callback<()>`, etc.
   - Render the same grid areas and markup as the current `trace-row` (preserve `data-testid` and `aria-label` values). Copy class names and layout tokens identically for visual parity.

5. Implement `TraceList` container
   - Receives: `layer_idx: usize`, `traces: &[TraceState]` (or `Vec<TraceState>` clone), and the parent-level mutation callbacks (or a small adapter that transforms `(trace_idx, value)` → `update_trace_at_idx` calls). `TraceList` builds per-row callbacks and passes them to `TraceRow`.

6. Wire `LayerInspector`
   - Replace the inline `for meta.traces.iter().enumerate().map(|(t_idx, trace)| { ... })` block with `<TraceList layer_idx={idx} traces={meta.traces.clone()} ... />`.
   - Ensure callbacks constructed in `LayerInspector` re-use `metas_state.clone()` and call `update_trace_at_idx(metas.clone(), layer_idx, t_idx, |t| ...)` exactly as current closures do.

7. Tests & CI
   - Add `src/components/traces/helpers.rs` tests for pure helpers.
   - Add `tests/traces_components_split.rs` containing small unit tests that create minimal props and assert that callbacks are invoked: (e.g., create a `TraceRowProps` with closures that flip booleans, call the component's callbacks directly, and assert side effects). Keep tests native (non-wasm) where possible.
   - Run `cargo test` and fix minor borrow/prop-type issues.

8. Manual visual QA
   - Launch `trunk serve` (or local dev server) and check trace rows: controls, keyboard arrows, PageUp/PageDown, color pickers and title alignment.

Files to Add / Edit (exact locations)
-----------------------------------
- Add: `src/components/traces/mod.rs`
- Add: `src/components/traces/helpers.rs` (pure functions + tests)
- Add: `src/components/traces/trace_controls.rs`
- Add: `src/components/traces/trace_row.rs`
- Add: `src/components/traces/trace_list.rs`
- Edit: `src/components/layer_inspector.rs` — replace the big `trace-row` rendering with `TraceList` import & usage (preserve test ids & ARIA).
- Add tests: `tests/traces_components_split.rs`

Tests (recommended)
-------------------
- `helpers` unit tests (pure): formatting, preset-window mapping.
- `wiring` tests (native): create a `TraceRowProps`-like struct and assert handler invocation when you call the handlers — these tests don't require mounting the full Yew component and validate that the callbacks and props signatures are correct.
- Keep existing `layer_inspector_mutations.rs` tests unchanged; they should continue to pass and validate behavior.

Accessibility & Test Hooks
--------------------------
- Preserve `data-testid` attributes exactly as they exist now (`trace-stroke-width-{id}`, `trace-mode-stroke-{id}`, etc.). Tests rely on these strings.
- Preserve `role`, `aria-label`, and other aria attributes unchanged in the extracted markup.

Risks & Mitigations
--------------------
- Risk: accidental behavior change in selection or mutation logic while migrating closures. Mitigation: extract helpers first and add unit tests; ensure `LayerInspector` still owns all mutations.
- Risk: performance regressions from cloning large vectors. Mitigation: keep heavy cloning in parent and pass small values/indices down to children; prefer `Rc<Vec<T>>` or `UseStateHandle` in parent where necessary.
- Risk: CSS/visual regressions. Mitigation: preserve class names and `data-*` attributes; run manual visual QA.

Rollback / Roll-forward
----------------------
- Rollback: revert the feature branch. Keep commits small and atomic: (1) helpers, (2) leaf components, (3) TraceList, (4) wire LayerInspector.
- Roll-forward: if additional small UI tweaks required (spacing, responsive wrapping) do separate cosmetic-only PRs.

Estimate
--------
- 4–8 hours: helpers + leaf components + tests + wiring + QA (depends on small borrow-fix churn and test harness work).

Definition of Done
------------------
- Build: `cargo check` — PASS
- Tests: `cargo test` — PASS (existing + new tests)
- Visual: trace rows render and behave identically after the change
- Docs: `task-outcomes/102-refactor-traces-components.md` added summarizing what changed and why

Next
----
- None (task complete; see outcome file under task-outcomes/).

Implementation Plan (high resolution)
------------------------------------
- Batch 1: Skeleton + pure helpers
   - Touch: add `src/components/traces/mod.rs` exporting submodules; add `src/components/traces/helpers.rs` with `display_theta_preset_for_entry`, `display_theta_preset`, `trace_preset_window`, `trace_preset_label`, `format_percent` extracted from [src/components/layer_inspector.rs](src/components/layer_inspector.rs#L18-L154) and covered by unit tests.
   - Deliverable: helpers compile + native unit tests in `helpers.rs` (or `tests/traces_components_split.rs`) passing; no behaviour change.

- Batch 2: Leaf controls (purely presentational/controlled)
   - Touch: add `src/components/traces/trace_controls.rs` defining `StrokeWidthSlider`, `RenderModeToggle`, `FillToggle`, `ThetaPresetSelect`, `ThetaWindowInputs`, `StrokeColorPickerTrigger`, `FillControls`, `SamplesInput`, `ShadingPresetSelect`. Props carry values + callbacks only; no state handles inside. Map props to the current markup and `data-testid`/ARIA from [src/components/layer_inspector.rs](src/components/layer_inspector.rs#L1078-L1440).
   - Deliverable: components render-equivalent markup with the same class/test hooks; minimal unit tests verifying callback signatures (invoke props callbacks directly) in `tests/traces_components_split.rs`.

- Batch 3: TraceRow presentational wrapper
   - Touch: add `src/components/traces/trace_row.rs` assembling the grid (`trace-row__cell--a-left` etc.) using leaf controls; consolidate the duplicated stroke-width slider into one controlled prop surface. Props include `trace`, `is_active`, `display_preset`, `display_min/max`, and callbacks for stroke width, mode toggle, fill toggle, theta preset/custom window, stroke/fill colors, fill alpha, samples, shading, picker open/close, and row selection.
   - Deliverable: `TraceRow` matches the existing DOM/class structure and preserves all `data-testid` values; no state ownership.

- Batch 4: TraceList adapter
   - Touch: add `src/components/traces/trace_list.rs` that maps `meta.traces` to `TraceRow` instances, builds per-row closures that call `update_trace_at_idx` and selection handlers (reusing `LayerInspector` callbacks), and passes `display_preset`/window values via helpers.
   - Deliverable: `TraceList` compiles and is purely controlled; no new state. Light wiring tests call the constructed callbacks to ensure signatures.

- Batch 5: LayerInspector wiring swap
   - Touch: edit [src/components/layer_inspector.rs](src/components/layer_inspector.rs#L787-L1440) to remove inline trace-row markup and render `<TraceList ...>`; keep existing selection/add/move/duplicate/delete callbacks, picker open states, and `ensure_traces` logic. Import new module path from `crate::components::traces`.
   - Deliverable: build + tests green; UI parity maintained; no ARIA/test-id regressions; no extra clones beyond current behaviour.

- Batch 6: Clean-up + outcomes
   - Touch: ensure `mod.rs` exports are used; remove any now-dead private helpers from `layer_inspector.rs`; add/update `tests/traces_components_split.rs` as needed; add `task-outcomes/102-refactor-traces-components.md` summarizing changes.
   - Deliverable: `cargo fmt`, `cargo check`, `cargo test` pass; task outcome file written; ready for review.
