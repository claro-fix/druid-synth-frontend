# Outcome — 10 Activations grid evolution & lightweight history

Date: 2025-11-09
Branch: 10-activations-grid-evolution-and-lightweight-history
Status: partial (core selection/history implemented; tests/docs follow-ups pending)

## What changed
- Multi-selection in activations grid:
  - Click to select single, Ctrl/Cmd-click to toggle membership, Shift-click to select an inclusive range using the last anchor.
  - Visual selection outline via `.cell--selected`.
- Cell state model and visuals:
  - Introduced `CellState` (Inactive, Active, Muted, SoloCandidate [visual-only]).
  - Mapped to CSS classes: `.cell--inactive`, `.cell--active`, `.cell--muted`, `.cell--solo`.
- Batch operations and lightweight history:
  - Toolbar buttons: Activate, Deactivate, Toggle.
  - History stacks: Undo/Redo with keyboard shortcuts (Ctrl+Z, Ctrl+Shift+Z).
  - Single orchestrator trigger per batch (coalesced) to avoid N renders.
- Tests & orchestrator alignment:
  - Added unit tests for selection helpers (range expansion and toggle logic).
  - Fixed `orchestrator_core` debounce + stale completion behavior to match Task 07 spec/tests (deadline set once per burst; stale completion increments metric when a newer request is pending).

## Files touched
- `src/components/activations_grid.rs` — selection model, batch ops, undo/redo, toolbar, shortcuts.
- `style/components.css` — new cell classes and selected outline.
- `src/render_orchestrator.rs` — debounce semantics and stale completion handling (align to Task 07 outcome/tests).
- `src/lib.rs` — minor wiring; public re-export for test helper.
- `tests/sanitize_label_tests.rs` — import path adjusted to crate root.

## Acceptance coverage
- Selection range expansion and additive toggling — PASS (unit tests).
- Undo/Redo mechanics — implemented; dedicated unit tests planned next.
- Single render per batch — implemented via single `on_change` emission; wasm integration test pending.
- SoloCandidate state — present as visual-only class (no audio/render semantics yet).

## Notes & follow-ups
- Add unit tests for batch diff application and undo/redo stack transitions.
- Add wasm integration tests:
  - Perform three batch ops → undo twice → redo twice, verify final grid state.
  - Verify single render per batch via orchestrator metrics.
- Documentation:
  - Update `IMPLEMENTATION.md` with history diff rationale and future generalization.
  - Update README/spec with gestures and shortcuts.
  - CHANGELOG Unreleased entry.
- Optional: history cap (e.g., 100 entries) — low effort if needed.

## No regressions
- Full test suite is green for editor, shared, and backend crates.
- Orchestrator behavior matches Task 07 outcome and its unit tests.
