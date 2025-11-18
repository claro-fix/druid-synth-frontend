# Task 26 – Activations Grid Functional Refactor

Status: Completed (Stages 1–6 complete). Outcome: task-outcomes/26-activations-grid-functional-refactor.md
Branch: 26-activations-grid-functional-refactor
Related prior tasks: `25-activations-grid-paging-card-redesign`, `n7-activations-grid-accessible-and-virtualized`

## Motivation
The `activations_grid.rs` component has grown very large ( >1300 LOC ) combining:
- Rendering logic (cards, toolbar, filters, pager, virtualization debug) inside a single `html!` macro
- State orchestration (selection, paging, filters, undo/redo stacks, activation modes)
- Accessibility live regions & announcements
- Per-cell editing logic & batch operations

Pain points:
1. Maintainability: Small changes (e.g. adding an ARIA attribute) risk introducing macro brace/mismatch errors.
2. Cognitive load: Hard to audit side effects (selection shrink, page clamping, undo state) due to interleaving UI markup.
3. Test ergonomics: Wasm tests must query through deep DOM with combined responsibilities; isolating pager/toolbar becomes harder.
4. Performance clarity: Difficult to measure re-render boundaries; everything rerenders when any state changes.
5. Accessibility iteration: Inline live region logic discourages targeted refactors.

Objectives:
- Introduce small, pure-ish function components with clear IO contracts.
- Centralize mutable data & side effects while minimizing prop drilling.
- Improve testability and reduce chance of syntax errors caused by large nested `html!` blocks.
- Preserve existing behavior (paging, keyboard shortcuts, selection scoping, throttle, undo/redo semantics) with zero regressions.
- Enable future expansions (e.g., hover affordances, batch metrics) without inflating one file.

## Proposed Component Decomposition

1. `ActivationCard`
   - Props: `index`, `prime`, `value`, `muted`, `selected`, `focused`, `mode`, `global_min`, `global_max`.
   - Callbacks: `on_toggle(idx)`, `on_set_value(idx, f32)`, `on_mute(idx, bool)`, `on_clear(idx)`, `on_focus(idx)`.
   - Responsibility: Render single card + action buttons; no list/global state mutation.
   - Invariants: If `mode == Binary`, value input disabled; spinbutton role only when `Counts`.

2. `ActivationFiltersPanel`
   - Props: `filters` (struct), `on_change(new_filters)`.
   - Responsibility: Controlled filter inputs, parse & emit sanitized numeric values.
   - Edge cases: Empty input -> `None`; invalid parse ignored.

3. `ActivationToolbarActions`
   - Props: `selection_total`, `selection_on_page`, `undo_available`, `redo_available`, `mode`, `on_activate`, `on_deactivate`, `on_toggle`, `on_convert_counts_to_binary`, `on_select_visible`, `on_mode_switch`, `on_undo`, `on_redo`.
   - Contains: Selection count live region (`#activation-selection-count`).
   - Invariants: Only page-subset selection count announced; undo/redo enablement mirrors existing logic.

4. `ActivationPager`
   - Props: `page_index`, `total_pages`, `filtered_len`, `raw_len`, `on_page_change(new_index)`, `announce_page(text)`.
   - Input sanitization: Blur handler clamps into `[0, total_pages-1]` (1-based display).
   - Throttle: `announce_page` already encapsulates suppression; component just calls it.

5. `ActivationGridViewport`
   - Props: `render_indices: &[usize]`, `columns`, `virtualization_meta (Option<VirtMeta>)`, `children` = cards fragment.
   - Responsibility: ARIA rowcount, optional virtualization diagnostic footer.

6. Support Helpers
   - `page_slice(visible: &[usize], page: usize, size: usize) -> &[usize]`
   - `derive_selection_on_page(selection: &[usize], slice: &[usize]) -> usize`
   - `build_card_classes(selected, focused, muted, state) -> String`

7. Context / Hooks
   - Introduce a lightweight `SelectionContext` only if prop drilling becomes too deep (defer until needed).
   - Memoize heavy computations: global min/max (`use_memo`), page slice, selection_on_page.

## State Ownership Plan
Keep orchestration in parent `ActivationsGrid`:
- Source of truth: activations, activations_edit, muted, selection, filters, page_index, undo/redo stacks, mode, throttle flag, focused_pos.
- Derived memoized: `visible_indices`, `page_indices`, `selection_on_page`, `global_min/max`.
- Passed down as props; child components emit callbacks returning minimal data (e.g., `idx`, or new filters struct).
- Batch operation callbacks remain in parent; children never mutate raw data directly.

### Data Flow (Simplified)
```
ActivationsGrid
  ├─ ActivationFiltersPanel (filters -> on_change -> new filters)
  ├─ ActivationToolbarActions (counts + callbacks -> emits batch ops)
  ├─ ActivationPager (page_index, total_pages -> on_page_change)
  └─ ActivationGridViewport
        └─ [ActivationCard]* (value/mute/toggle -> per-cell callbacks)
```

## Component IO Contracts

### ActivationCard
Inputs: `{ index: usize, prime: u32, value: f32, muted: bool, selected: bool, focused: bool, mode: ActivationMode, global_min: f32, global_max: f32 }`
Outputs: enum `CardMsg { Toggle(usize), SetValue(usize,f32), Mute(usize,bool), Clear(usize), Focus(usize) }`
Errors: Value parse fails -> ignore & retain previous value.

### ActivationFiltersPanel
Inputs: `Filters { value_min: Option<f32>, value_max: Option<f32>, prime_min: Option<u32>, prime_max: Option<u32> }`
Output: `Filters` (entire struct snapshot) via `on_change`.
Errors: Non-numeric entry -> no emission (or emission with unchanged field).

### ActivationToolbarActions
Inputs: counts, booleans, mode.
Outputs: discrete callbacks (no enum) for clarity.
Accessibility: Provides `#activation-selection-count` and sets `aria-describedby` on action buttons.

### ActivationPager
Inputs: page indices and lengths.
Outputs: `on_page_change(new_index)`.
Accessibility: Announces page changes through provided `announce_page` (parent controls throttle).

### ActivationGridViewport
Inputs: slice of indices + layout metadata.
Outputs: none; purely presentational (focus events bubble via cards).

## Phased Execution Plan

Phase 0 – Prep
- Extract `page_slice`, `derive_selection_on_page` helpers (pure functions).
- Replace inline selection count block with helper usage; verify build/tests.

Phase 1 – Card Extraction
- Create `activation_card.rs` component.
- Move card rendering loop logic; replace loop body with `<ActivationCard ... />` mapping.
- Introduce `CardMsg` callbacks; adapt parent to dispatch.
- Add minimal unit test (native) for `build_card_classes`.

Phase 2 – Toolbar & Filters
- Extract `ActivationFiltersPanel` and `ActivationToolbarActions`.
- Move selection count live region wholly inside toolbar component.
- Wasm test: ensure selection count node still present and updates after selecting page subset.

Phase 3 – Pager
- Extract `ActivationPager` using existing throttle function.
- Wasm test: page change announcements still fire & throttle works (simulate rapid clicks, assert single update in window).

Phase 4 – Viewport Wrapper
- Extract `ActivationGridViewport` (optional virtualization diagnostic area).
- Remove legacy virtualization rendering duplication (retain debug footer behind feature flag if necessary).

Phase 5 – Cleanup & Docs
- Remove any unused imports / dead code.
- Update `UI_LAYOUT_SPEC.md` and add new section to `a11y/` docs describing component boundaries.
- Task outcome file summarizing LOC delta and test additions.

## Acceptance Criteria
- Build & existing tests remain green each phase.
- New unit tests for helpers + wasm tests for pager & selection count integrated.
- LOC in `activations_grid.rs` reduced by ≥40% after Phase 4.
- No regression in keyboard shortcuts, selection scoping, undo/redo behavior.
- Page announcements remain throttled (manual inspection + wasm assertion).
- All new components derive `Properties, PartialEq` and avoid cloning large vectors internally.

## Risks & Mitigations
- Prop explosion: Use enums or grouped structs where >6 props appear (compose `ActivationCardProps`).
- Re-render overhead: Memoize derived values; prefer `Rc<Vec<_>>` if equality checks become expensive.
- Undo/Redo coupling: Keep stacks in parent; ensure per-cell callbacks set `last_change` consistently.
- Accessibility drift: Create a dedicated checklist referencing existing ARIA attributes before extraction.

## Rollback Strategy
If a phase introduces regressions:
1. Revert commits for that phase only (branch isolation). 
2. Re-run tests; if green revert leaves behavior intact, re-plan with smaller extraction.
3. Use git stash to temporarily hold partial extractions while restoring functioning base.

## Delivery Stages (governance-oriented)

Stage 0 — Open & Baseline
- Update this task file with the delivery stages and tests-first plan (this section).
- Create/switch branch: `26-activations-grid-functional-refactor` (exact basename match).
- Baseline: run cargo check/tests for the crate and note PASS/FAIL (no code changes yet).

Stage 1 — Prep (helpers extraction) — DONE
- Add `activations_grid_helpers.rs` with pure functions:
   - `page_slice(visible, page, size) -> &[usize]`
   - `derive_selection_on_page(selection, slice) -> usize`
   - `build_card_classes(selected, focused, muted, state) -> String`
- Replace inline selection/page/class logic in `activations_grid.rs` with helper calls only (no behavior change).

Stage 2 — ActivationCard extraction — DONE
- Create `activation_card.rs` with props and `CardMsg` callbacks.
- Replace grid loop body with `<ActivationCard .../>` mapping.
- Preserve ARIA + data-testids and behavior; no visual changes.

Stage 3 — Toolbar & Filters extraction — DONE
- Create `activation_filters_panel.rs` and `activation_toolbar_actions.rs`.
- Move selection count live region into toolbar; wire callbacks.

Stage 4 — Pager extraction — DONE
- Create `activation_pager.rs`; move page input + prev/next.
- Clamp on blur; call parent-provided `announce_page` (throttle remains in parent).

Stage 5 — Viewport wrapper — DONE
- Create `activation_grid_viewport.rs`; host ARIA row/col metadata and optional virtualization diagnostics (feature-gated).
- Remove any duplicated virtualization rendering.

Stage 6 — Cleanup & Docs — DONE
- Remove dead imports; ensure components derive `Properties, PartialEq` and avoid cloning large vectors.
- Update `docs/UI_LAYOUT_SPEC.md` + a11y docs to reflect component boundaries (non-visual change notes only).
- Prepare outcome file skeleton under `task-outcomes/` for completion.

## Tests-first Plan by Stage

- Stage 1 (Helpers — native unit tests)
   - `page_slice`: full page, last partial, empty visible, single-page.
   - `derive_selection_on_page`: overlapping and non-overlapping subsets.
   - `build_card_classes`: selected/focused/muted/state permutations.

- Stage 2 (Card — smoke)
   - Optional wasm smoke: presence of `data-testid="activation-card"` and child testids; ARIA roles unchanged (Counts vs Binary paths).

- Stage 3 (Toolbar & Filters — wasm)
   - Selection live region updates after selecting visible page; `aria-describedby` wiring intact on batch action buttons. [Planned]

- Stage 4 (Pager — wasm)
   - Rapid Next clicks produce a single “Page X of Y” announcement within throttle window; page input clamps on blur. [Planned]

- Stage 5 (Viewport — wasm/native)
   - `aria-colcount="6"` present; rowcount equals expected for fixed page size; visible cards equal computed page slice. [Planned]

- After each stage
   - Run cargo check + targeted tests, then quick full package tests. Keep green-before-advance discipline.

## Next
Immediate
 - Proceed with Stage 6: cleanup imports, ensure all components derive `Properties, PartialEq`, prefer docs over inline comments, and add concise component-level Rustdoc (done for new components).
 - Update UI docs to reflect component boundaries (non-visual behavior unchanged).
 - Prepare a task outcome summary (filename must match branch) once Stage 6 is complete.

