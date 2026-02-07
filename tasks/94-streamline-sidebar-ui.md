94-streamline-sidebar-ui — Streamline sidebar UI (growth knobs + traces)
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm)
Branch: 94-streamline-sidebar-ui
Task file: tasks/94-streamline-sidebar-ui.md
Outcome file (on completion): task-outcomes/94-streamline-sidebar-ui.md
Next:
- Create branch `94-streamline-sidebar-ui` and attach this task file.
- Convert Growth Knobs (`LayerArgsSection`) to uniform full-width rows.
- Convert Tracing & Shading panel (`LayerInspector`) to a per-trace row table.
- Add minimal CSS for row layout and update tests/data-testids.

## Purpose
Rework the sidebar presentation for the active layer to improve consistency and density without changing any behavior. The UI changes are purely structural and visual — no new features, no change to state shape, and no changes to persistence or rendering semantics.

## Scope
- In-scope: Frontend layout and markup for the Growth Knobs card and the Tracing & Shading card within the active layer sidebar. CSS updates to implement row/table presentation. Tests and docs updates required for the new structure.
- Out-of-scope: Source Channels (Activations grid), backend APIs, render logic, or any change to persisted data shapes.

## Assumptions & constraints
- Functional parity must be preserved: existing callbacks, validators and side-effects must remain unchanged.
- Accessibility (ARIA, keyboard) must be preserved; any new DOM structure must maintain semantics and existing test hooks where practical.
- Styling must use existing design tokens and spacing rhythm (8px). New CSS should be minimal and feature-gated by classnames only.

## Invariants & contracts
- The five Growth Knobs remain: Yarn α, Yarn β, Evolution α, Evolution β, Zoom Factor (r_scale_px). They must be visible at all times and commit through the existing `on_commit`/`on_change` paths.
- The Steps dropdown remains a single transient control in the Growth Knobs header and continues to drive `d_step` choices for the sliders.
- Traces: all traces must be visible simultaneously as rows; add/duplicate/delete must append/remove rows to/from the table in the same order as the underlying `meta.traces` array.
- Theta preset: when `Custom` is selected the numeric start/end inputs must be visible inline for that row; otherwise numeric inputs are hidden and display follows the preset selection. Space is allocated for hidden values such that elements which are constantly visible do not shift position when hidden elements are toggeled from view.
- Render mode conditional fields: `Stroke` mode shows Fill controls; `Points` mode shows point/sample density and stroke color inputs. Stroke width and shading preset remain present as appropriate.

## Deliverables
- Code: updates to `src/components/layer_inspector.rs` (primary), optional small CSS file `style/components/sidebar-rows.css` (or add to existing sidebar CSS), minor markup tweaks in related components if necessary (keep `DiscreteNumberSlider` API unchanged).
- Tests: update component-level tests / add WASM UI test(s) that assert rows render and add/dup/del behave correctly.
- Docs: update `task-outcomes/94-streamline-sidebar-ui.md` on completion and update `docs/UX` notes if helpful.

## Acceptance (verifier checklist)
- [ ] Growth Knobs: `panel-growth-knobs` renders five uniform full-width rows (data-testid preserved or mapped). Each row has a stable data-testid (e.g. `growth-knob-row-yarn-alpha`).
- [ ] Steps dropdown unchanged and still present in Growth Knobs header.
- [ ] Tracing & Shading: `trace-shading-card` presents one row per trace (data-testid `trace-row-<id>`), showing fields left→right in this order: Theta preset, Stroke Color, Stroke width, Render mode (Points or Stroke), mode-specific controls (Fill color for Stroke; Samples/Point density + Stroke color for Points), Theta start (visible only if `Custom`), Theta end (if `Custom`), Shading preset.
- [ ] Adding/duplicating a trace appends a new row and selects it; deleting removes the row and selects the next logical index (preserve existing selection behavior).
- [ ] No change in underlying behavior: updates still use `update_trace_at(...)`, `on_change` callbacks, and `CanvasStore` commits as before.
- [ ] Accessibility: role/aria-label preserved; keyboard flow intact (tab order, focus, Enter to commit number inputs where applicable).
- [ ] `cargo check` for workspace passes and UI unit tests (and existing relevant tests) updated/green.
- [ ] Traces are ordered z-index ascending: Topmost entry has lowest z index, bottommost highest. Must preserve ability to use the 'left/right' buttons (now up/down buttons) to change a trace's position.

## Tasks
1. Prepare branch: create `94-streamline-sidebar-ui` and push this task file.
2. Growth Knobs markup: in `src/components/layer_inspector.rs::LayerArgsSection`:
   - Keep the `Steps` `<select>` unchanged.
   - Replace the current `rail-form-grid` layout for the five sliders with a uniform row layout: each slider should render inside a container with a shared class (e.g. `growth-knob-row`) that spans full width and aligns label and `DiscreteNumberSlider` consistently.
   - Add `data-testid` attributes on each row for testability.
3. Tracing & Shading markup: in `src/components/layer_inspector.rs::LayerInspector`:
   - Replace the single `trace-shade-editor` boxed panel with a `div` that maps `meta.traces.iter().enumerate()` to a sequence of `.trace-row` elements (render all traces simultaneously).
   - For each trace row, render the controls left→right: Theta preset `<select>`, numeric start/end inputs (conditionally visible for Custom), Render mode toggle, then the mode-conditional controls (Fill color card OR Samples/Point density + Stroke color), Stroke width input, Shading preset select.
   - Reuse existing handlers (`update_trace_at`, `on_add_trace`, `on_duplicate_trace`, `on_delete_trace`, move left/right) for behavior; only change markup.
   - Ensure `key` on each row uses the trace `id` to keep stable DOM ordering.
4. Styles: add minimal CSS rules (prefer `style/components/sidebar-rows.css` or append to existing CSS) to make `.growth-knob-row` and `.trace-row` horizontally compact, responsive to the panel width, and consistent with tokenized spacing.
5. Tests: update existing tests that expected the boxed trace editor and add new tests asserting row rendering and basic interactions (add/duplicate/delete produces a new row with correct structure).
6. Docs: author `task-outcomes/94-streamline-sidebar-ui.md` when complete describing changes and rationales.

## Files / touch points
- Primary: `src/components/layer_inspector.rs` — `LayerArgsSection`, `LayerInspector`, trace row rendering.
- Helpers: `src/components/discrete_number_slider.rs` — (no API change; visual layout only).
- Theta control: `src/components/theta_window_section.rs` — re-used inline in trace rows (no API change).
- Color helpers: `src/components/color_chip.rs`, `src/components/color_picker.rs` — reused in row layout.
- Panel wrapper: `src/components/layer_inspector.rs::LayerInspectorPanel` — wrapper card remains.
- Optional CSS: `style/components/sidebar-rows.css` (new) or update existing sidebar CSS file.

## Edge cases
- Large number of traces: ensure row layout remains scrollable within the inspector region; do not attempt virtualization in this task.
- Custom theta numeric validation must remain identical and commit on blur/Enter as before.
- Preserve selection behavior: selecting a row must update the `selected_trace` state consistently.

## Quality gates
- Build: `cargo check` — PASS.
- Tests: `cargo test` for frontend crate — PASS (update tests as necessary).
- Lint/format: `cargo fmt` and resolve Clippy warnings if they arise from the edits.

## Risks & mitigations
- Risk: changing DOM structure may break CSS or tests — mitigate by keeping `data-testid` hooks and ARIA attributes, and by adding small adapters in CSS rather than global rewrites.
- Risk: unintentionally changing behavior — mitigate by reusing the existing `update_trace_at` mutator and `on_change` callbacks (no business logic changes).

## Rollback / roll‑forward
- Rollback: revert the commit(s) affecting `src/components/layer_inspector.rs` and the CSS file; outcome file will record the minimal changes.
- Roll‑forward: small follow-ups for spacing tweaks, accessibility tweaks, or minor test adjustments.

## Definition of Done
- [ ] Growth Knobs rows implemented and visually aligned.
- [ ] Tracing & Shading shows all traces as rows with correct conditional controls.
- [ ] All existing functionality preserved; tests updated and passing.
- [ ] `task-outcomes/94-streamline-sidebar-ui.md` authored with before/after screenshots (or notes) and rationale.

## Implementation Details (explicit)

Note: this project does not use wasm/wasm-bindgen for tests; all automated verification must be native Rust tests runnable with `cargo test` (frontend crate `pf-synth-preset-editor`). UI rendering changes are in Yew, but the measurable/verified outcomes below are scoped to DOM-stable hooks, mutation helpers, and pure functions that can be unit-tested natively.

1) Data-testids and CSS class names (authoritative list)
- Growth knobs (preserve `Steps` select):
   - `growth-knobs-steps` (existing select)
   - `growth-knob-row-yarn-alpha`
   - `growth-knob-row-yarn-beta`
   - `growth-knob-row-evolution-alpha`
   - `growth-knob-row-evolution-beta`
   - `growth-knob-row-r-scale-px`

- Trace rows (per-trace `id` placeholder `<id>`; use stringified trace.id):
   - Row container: `trace-row-<id>`
   - Theta preset select: `trace-theta-preset-<id>`
   - Theta start input: `trace-theta-start-<id>` (visible only when preset == Custom)
   - Theta end input: `trace-theta-end-<id>` (visible only when preset == Custom)
   - Render mode group: `trace-render-mode-<id>`
      - Stroke button: `trace-mode-stroke-<id>`
      - Points button: `trace-mode-points-<id>`
   - Stroke color chip: `trace-stroke-color-<id>`
   - Stroke width input: `trace-stroke-width-<id>`
   - Samples / point density input: `trace-samples-<id>` (visible only in Points mode)
   - Shading preset select: `trace-shading-preset-<id>`
   - Row actions: `trace-move-up-<id>`, `trace-move-down-<id>`, `trace-duplicate-<id>`, `trace-delete-<id>`

- CSS classes to add/use:
   - `.growth-knob-row` (full-width horizontal row)
   - `.growth-knob-label` (left column)
   - `.growth-knob-control` (right column, slider)
   - `.trace-rows` (container for rows)
   - `.trace-row` (individual row)
   - `.trace-row__left` / `__center` / `__right` (optional column helpers)
   - `.trace-row__actions` (action buttons group)
   - Back-compat shim: `.trace-shade-editor { display:block; }` → add rule mapping to avoid breaking selectors used elsewhere while migrating.

2) Reserved widths and spacing rules (non‑reflow behavior)
- Numeric inputs (theta start/end, stroke width, samples): reserve 120px each.
- Color chip: reserve 56px (chip square + small padding).
- Action buttons block: reserve min-width 88px.
- When hiding conditional controls (e.g., theta start/end when not Custom), hide content via `visibility:hidden` or render an empty spacer of the reserved width rather than removing the element from the flow (so adjacent controls do not shift horizontally).
- Use design tokens for spacing and heights: prefer `var(--pfse-spacing-3)` / `var(--pfse-control-height-md)` and color tokens from `style/design_tokens.css`.

3) Markup mapping (what to change in code)
- File: `src/components/layer_inspector.rs` — functions and symbols to edit in place (no API signature changes required):
   - `LayerArgsSection` — replace `rail-form-grid` slider cells with a uniform set of `.growth-knob-row` rows. Keep `selected_n` and the `DiscreteNumberSlider` usage; ensure `DiscreteNumberSlider` props remain identical. Add `data-testid` attributes on the container rows using the names above.
   - `LayerInspector` (trace area) — replace the boxed `trace-shade-editor` region with a mapped sequence of rows built from `meta.traces.iter().enumerate()`. Each row must use `key={format!("trace-{}", trace.id)}` and render controls left→right per Acceptance.
   - Reuse existing handlers and mutators: `update_trace_at`, `on_add_trace`, `on_duplicate_trace`, `on_delete_trace`, `on_move_trace_left`, `on_move_trace_right`, `on_select_trace`. Do NOT change their semantics; wire the UI controls and events to call them as before.
   - Row click: call `on_select_trace(t_idx)` to set `selected_trace` so keyboard focus and selection semantics remain.

4) Behavioral invariants (precise semantics to keep)
- Add trace: append new trace to `meta.traces`, set `selected_trace` to appended index.
- Duplicate trace: insert clone at `cur + 1`, set `selected_trace` to the newly inserted index.
- Delete trace: only allowed if `meta.traces.len() > 1`; after delete select index `min(cur, meta.traces.len() - 1)` (i.e., next item or previous if last removed).
- Move trace up/down: map UI `trace-move-up-<id>` to the existing `on_move_trace_left`, and `trace-move-down-<id>` to `on_move_trace_right` (or vice versa depending on current ordering). Preserve that swapping updates `metas` in-place and adjust `selected_trace` accordingly.
- Z-order invariant: traces are presented in z-index ascending order (topmost lowest index). Up/down buttons must preserve that ordering contract.

5) Pure helpers & unit-test targets (native tests)
These functions are reachable in `src/components/layer_inspector.rs` and related modules; add native tests (no wasm) exercising their logic. Preferred locations: add `#[cfg(test)] mod tests { ... }` inside `layer_inspector.rs` and small integration tests under `tests/` that exercise `metas` mutation behavior.

Suggested test names (add under `src/components/layer_inspector.rs` tests module):
- `test_update_trace_at_creates_when_empty` — assert `update_trace_at` ensures a trace exists and clamps selected index.
- `test_add_trace_appends_and_selects` — emulate `on_add_trace` mutation and assert `meta.traces.len()` increased and `selected_trace` updated.
- `test_duplicate_trace_inserts_and_selects` — emulate `on_duplicate_trace` and assert inserted position and id uniqueness.
- `test_delete_trace_removes_and_selects_next` — emulate `on_delete_trace` with >1 traces; assert behavior.
- `test_move_trace_left_right_swaps` — build a `meta.traces` vector, run swap logic, assert ordering.
- `test_display_theta_preset_matching` — call `display_theta_preset` and `trace_preset_window` with representative input values and assert expected presets/windows.

Integration-style native tests under `tests/` (crate-level):
- `tests/layer_inspector_mutations.rs` — build a minimal `LayerMeta` object, call the published mutation callbacks (or replicate their core logic), and assert invariants after sequences of add/dup/move/delete operations. Use plain Rust objects; do not attempt to instantiate Yew components.

6) Test harness and commands
- Run locally for verification:
   - `cargo check`
   - `cargo test -p pf-synth-preset-editor`
   - (Optional lint/format) `cargo fmt` and `cargo clippy -p pf-synth-preset-editor`

7) Accessibility & ARIA
- Each `trace-row-<id>` should include `role="listitem"` and the container `role="list"` or an appropriate region role. Ensure interactive controls retain `aria-label`/`aria-pressed`/`aria-disabled` as used today.

8) Backwards-compatibility shims
- Add a CSS shim that maps `.trace-shade-editor` to `.trace-rows` behavior to avoid transient breakage of selectors in other styles during rollout. Keep old `layer-trace-tabs` UI code paths intact until migration is complete; remove after outcome validated.

9) Implementation steps for principal engineer (ordered)
- Branch: create `94-streamline-sidebar-ui` and commit the task file (already created).
- Implement `LayerArgsSection` rows and add `data-testid`s.
- Implement `trace-rows` mapping inside `LayerInspector` backing events to existing mutators.
- Add CSS file `style/components/sidebar-rows.css` (or append to existing CSS) and include via the site's stylesheet index.
- Add native unit tests described above and run `cargo test -p pf-synth-preset-editor` until green.
- When tests pass and visual spot-checks are good, author `task-outcomes/94-streamline-sidebar-ui.md` with test logs and notes.

If you want, I can now add the concrete `data-testid` list and suggested unit-test stubs (test names + brief asserts) to this task file — shall I proceed to apply those exact literals as well?
