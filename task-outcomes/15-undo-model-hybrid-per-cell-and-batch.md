# Outcome — Task 15: Undo model (hybrid per-cell + batch)

Scope
- Add hybrid undo model to Activations Grid combining per-cell circular history (depth 16) with batch history (cap 64).
- Route shortcuts (Ctrl/Cmd+Z, Ctrl/Cmd+Shift+Z, Ctrl/Cmd+Y) based on last change kind and current selection size.

What changed
- `src/components/activations_grid.rs`:
  - Added `CellHistory` with bounded undo/redo and tests.
  - Added `BatchDiff` semantics including toggle handling via `to_value.is_nan()` sentinel.
  - Implemented toolbar + keyboard routing to per-cell vs batch undo/redo.
  - Capped batch stack to 64; cleared redo on new entry.
  - Fixed persistence on Clear to use `persistence::set_json` for values.
- Docs:
  - README: brief note on hybrid undo.
  - IMPLEMENTATION.md: detailed Undo model section (goals, structures, routing, tests).
  - CHANGELOG: Unreleased entry for Task 15.
- Tasks: Updated `tasks/15-undo-model-hybrid-per-cell-and-batch.md` to in-progress with remaining items (toasts + wasm tests).

Tests
- Unit: selection helpers; batch apply/undo/redo (including toggles, multi-batch sequences); per-cell history push/undo/redo and cap eviction.
- All existing editor tests pass locally; wasm DOM tests for routing/render counts are planned next.

Notes
- Undo/redo not persisted by design. Batch operations trigger exactly one orchestrated refresh; per-cell edits remain debounced.
- Future: Counts→Binary toast with Undo; wasm tests for mixed precedence and render count metrics.
