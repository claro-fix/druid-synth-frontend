# Yew Component Design — Monolith → Function Components

This document describes a monotonic methodology to decompose a large Yew component ("monolith") into small, testable function components with predictable contracts. It captures the approach used to refactor `activations_grid.rs` and should guide future contributors and LLM agents to apply similar patterns consistently.

## Design principles

- Single responsibility: Each component does one thing (render a card, show a pager, etc.).
- Data flows down, events bubble up: Parents own state; children receive props and emit callbacks.
- Contracts first: Define inputs/outputs (props/callbacks) before moving code.
- Determinism: Avoid time-based behavior in UI logic unless required; prefer pure helpers.
- Minimal props: Pass only what’s needed; group related props into structs when >6.
- Cheap comparisons: Derive `Properties, PartialEq` so Yew can skip re-render when props are equal.
- Memoize derived values: Use `use_memo` for computed slices, counts, and min/max.
- Accessibility preserved: Maintain roles/ARIA/live regions exactly; test hooks remain stable.
- Small, composable helpers: Extract non-UI logic into pure functions (unit-testable).

## Component contracts (IO)

Define a tiny contract per component before extracting it:
- Inputs (Props): shapes, types, and expectations (e.g., 1-based labels vs 0-based indexes).
- Outputs (Callbacks): events with minimal payloads (e.g., index or parsed value).
- Error handling: parse failures, clamps, and no-ops must be deterministic and documented.

Example (ActivationCard):
- Inputs: id, class, role, labels, indices, prime, value string, flags (muted/selected/focused), mode, global min/max.
- Outputs: on_click (select/toggle), on_keydown (Enter to commit), on_input/on_blur (update edit value), on_inc/on_dec/mute/clear.

## State ownership and data flow

- Parent orchestrates: selection, paging, filters, undo/redo stacks, modes, and live regions.
- Children render: presentational UI and local DOM events only; no global state mutation.
- Stable references: Parent passes closures built outside `html!` to avoid re-allocation churn.
- Persistence boundaries: Only parent (or dedicated service) writes to persistence.

## Memoization and performance

- `use_memo` for:
  - Visible indices from filters
  - Page windows (row/col → indices subset)
  - Global min/max for Counts mode
- Recompute on minimal tuples of dependencies to reduce spurious updates.

## Accessibility (A11y) invariants

- Grid/rowgroup semantics: Viewport wraps grid (role="grid") and inner rowgroup.
- Card roles: `checkbox` for Binary, `spinbutton` for Counts with `aria-valuemin/max/now/text`.
- Live regions: Keep polite regions for render/zoom/page announcements; avoid duplicates.
- Keyboard: Preserve arrow/Home/End/PageUp/PageDown and Ctrl+Z/Y behavior; Space toggles in Binary.

## Testing approach

- Unit tests (native): Cover pure helpers and batch semantics.
- WASM tests (follow-up recommended):
  - Pager announcements and blur clamp
  - Selection live region updates
  - Viewport ARIA and rendered count equals page slice

## Extraction workflow (repeatable)

1) Baseline
- Ensure green build/tests. Note current behavior and ARIA attributes.

2) Helpers first
- Extract pure helpers for slices, counts, and class names.
- Add unit tests to lock semantics.

3) Card extraction
- Move per-item markup into `<ActivationCard />` with Props and callbacks.
- Keep ARIA and data-test hooks unchanged.

4) Toolbar & Filters
- Extract filter inputs and batch actions to dedicated components.
- Children only emit events; parent updates state.

5) Pager
- Extract prev/next and page input; clamp to bounds on blur.
- Parent handles announcement throttling.

6) Viewport wrapper
- Wrap grid with `ActivationGridViewport` that sets ARIA rowcount and provides a rowgroup container.

7) Cleanup & docs
- Remove dead imports; ensure all new components derive `Properties, PartialEq`.
- Add brief Rustdoc to new components and update design docs.

Green-before-advance rule: After each step, run cargo check/tests; fix regressions immediately.

## Checklist (per component)

- [ ] Define Props struct with minimal fields; derive `Properties, PartialEq, Clone` as needed.
- [ ] Avoid cloning large collections; pass scalars or indices; memoize in parent if heavy.
- [ ] Callback shapes: use `Callback<T>` with lean payloads (index/value);
- [ ] ARIA and test hooks preserved.
- [ ] No persistence writes; let parent orchestrate.
- [ ] Rustdoc header with responsibilities and invariants.

## Anti-patterns to avoid

- Passing entire parent state handles through many layers — prefer targeted props.
- Mutating global state from children — keep side effects centralized.
- Inline massive `html!` with many closures — extract and move closures outside.
- Hidden throttles/timers inside children — parent owns scheduling and metrics.

## Example module layout

```
src/components/
  activations_grid.rs               # Orchestrator (parent)
  activation_card.rs               # Per-cell UI
  activation_filters_panel.rs      # Filters UI
  activation_pager.rs              # Pager controls
  activation_mode_toggle.rs        # Mode switch (Binary/Counts)
  activation_batch_actions.rs      # Batch ops
  undo_redo_controls.rs            # Undo/redo buttons
  activation_grid_viewport.rs      # Grid wrapper with ARIA
  activations_grid_helpers.rs      # Pure helpers + unit tests
```

## Naming and stability

- Prefer clear, non-abbreviated names for components and props.
- Keep public semantics stable; if you change behavior, update docs and tests together.

## Commit discipline and governance

- Branch name must match a task file under `tasks/`.
- Keep outcome summaries under `task-outcomes/`.
- Document non-visual refactors in docs; ensure determinism and accessibility invariants.
