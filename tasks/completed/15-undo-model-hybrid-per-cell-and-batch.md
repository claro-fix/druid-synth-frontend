# 15 — Undo model: hybrid per-cell + batch
Status: completed (enum refactor + toast infra + unit/wasm tests)
Milestone: R1 (editing ergonomics)
Owner: single-agent
Related: Frontend spec → Activation Panel Undo; IMPLEMENTATION.md → Task 10 notes
Depends on: activations grid (SplitLayout Easel panel), selection model, render orchestrator (single render per batch)

## Purpose
Unify the spec’s per-cell 16-depth undo with multi-select batch operations by adopting a conventional, low-surprise hybrid model and conventional shortcuts.

## Scope
- Per-cell circular history buffer (depth 16) for focused single-cell edits; Ctrl/Cmd+Z/Y operate here when selection size = 1.
- Batch history (depth 64) for coalesced multi-select operations (activate/deactivate/toggle/zero/fill), preserving “single render per batch”.
- Shortcut precedence: Ctrl/Cmd+Z targets batch history if the last change was a batch; otherwise targets focused-cell history.
- Redo via Ctrl+Shift+Z (preferred cross-platform) and also Ctrl+Y on Windows.
- Visual feedback: one-line toast for destructive transforms (Counts→Binary); optional tiny badge “Batch change” after batch operations.

## Deliverables
- Internal data structures for per-cell and batch histories, with deterministic serialization shapes for tests.
- Shortcut routing based on current selection and last-change kind.
- BatchChange enum replaces sentinel logic: `Set`, `Toggle`, `Scale`, `Add`, `Clamp {min,max}`, `ToBinary`.
- Counts→Binary destructive transform wired to a global toast with Undo.
- Global toast infrastructure (`ToastHost` + `ToastApi`).
- Unit and wasm tests for per-cell and batch undo/redo (toast path covered; batch metrics follow-up).

## Acceptance
- Single-cell edits: undo/redo cycles through that cell’s history only.
- Multi-select batch: a single undo reverts the entire batch; redo reapplies it; render fires once per undo/redo.
- Counts→Binary shows a toast “Converted counts to binary (original counts lost)” with an Undo action.
- No history corruption when filters change or virtualization hides cells.

## Tasks
- [x] Implement per-cell circular history (16) and batch stack (64) with clear types.
- [x] Route Ctrl/Cmd+Z/Y and Ctrl/Cmd+Shift+Z based on selection and last-change kind.
- [x] Integrate with orchestrator: still one render per batch; per-cell undo follows policy/debounce.
- [x] Add tests: focused vs multi-select precedence; redo; history cap behavior (unit level).
- [x] Add wasm integration tests (Counts→Binary toast + Undo) — file `tests/toast_wasm.rs` (feature-gated `force-webdriver`).
- [x] Add toasts for destructive transforms (Counts→Binary) with Undo action.
- [x] Refactor batch diff to `BatchChange` enum and unify `apply_change` helper.
- [x] Stabilize viewport wasm tests with async polling and CSS overrides.
	- [ ] Follow-up: shortcut routing & render count metrics (orchestrator) pending.

## Tests
- [x] Unit: per-cell push/pop; cap eviction; integrity when mixing with batches.
- [x] Unit: batch diff apply/undo/redo idempotency.
- [x] Wasm: Counts→Binary toast appears + Undo restores previous values & dismisses toast.
	- [ ] Wasm (follow-up): multi-select batch undo/redo & render count metric.

## Edge Cases
- Mixed-mode sequences (single edits followed by batch): precedence uses “last-change kind”.
- Filters hiding selected cells: selection shrinks to visible; history unaffected.

## Docs impact
- IMPLEMENTATION.md: finalize undo model section.
- README: brief “Undo model” note.
- CHANGELOG: Unreleased entry.

## Quality gates
- Build: PASS.
- Tests: PASS.
