# 10 — Activations grid evolution & lightweight history
Status: planned
Milestone: R1 (preset editing ergonomics)
Owner: single-agent
Related: PLAN.md → Activations & Preset Evolution; IMPLEMENTATION.md → 10
Depends on: baseline grid (implicit from earlier scaffold), 05 persistence, 07 orchestrator (for render triggers), future Task view-state-history (not yet implemented)

## Purpose
Improve the activations grid with clearer interaction affordances, batch edit helpers, and a lightweight in-memory change history (undo/redo for grid only) paving the way for a generalized view/preset history (later task).

## Scope
- Introduce explicit cell states: {Inactive, Active, Muted, SoloCandidate} (enum) with Display & color classes.
- Provide multi-cell selection (Shift + click range, Ctrl/Cmd + click additive) stored transiently.
- Batch operations: Activate selection, Deactivate selection, Toggle selection.
- Lightweight history stack for grid operations only (vector of diffs) with undo/redo buttons & shortcuts (Ctrl+Z / Ctrl+Shift+Z).
- Render triggers: modifications route through orchestrator respecting policy.
- Persistence: NOT persisting history (ephemeral); cell states persist only if already part of preset core data.

## Deliverables
- Updated `components/activations_grid.rs` (or new module) implementing selection & history.
- Enum for cell state + CSS classes additions (extend `components.css`).
- Toolbar buttons: Activate, Deactivate, Toggle, Undo, Redo.
- Integration with orchestrator (explicit triggers for batch operations).

## Acceptance
- Selecting a range with Shift modifies selection set deterministically (inclusive bounds).
- Undo/Redo correctly revert/apply last batch operation (≥3 ops in test scenario).
- Batch activate triggers a single orchestrated render (debounced) not N individual renders.
- SoloCandidate state (if applied) just visual highlight (no audio/render semantics yet) documented as forward stub.

## Tasks
- [ ] Define `CellState` enum + mapping to CSS classes.
- [ ] Implement selection model storing ordered set of indices.
- [ ] Implement batch operation functions returning a diff struct `{ indices: Vec<usize>, from: CellState, to: CellState }`.
- [ ] Add history stacks: `undo_stack`, `redo_stack` with push/pop logic; clear redo on new operation.
- [ ] Wire undo/redo buttons & shortcuts; disable when stack empty.
- [ ] Integrate orchestrator trigger after batch apply (single trigger).
- [ ] Extend CSS for states (e.g., muted dimmed, soloCandidate outline).
- [ ] Update IMPLEMENTATION.md with history diff rationale & future generalization notes.

## Tests
- [ ] Unit: selection expansion (Shift) and additive (Ctrl) logic.
- [ ] Unit: batch diff generation & application correctness.
- [ ] Unit: undo/redo stack transitions.
- [ ] Integration (wasm): perform three operations then undo twice then redo twice; final grid matches expected pattern.
- [ ] Integration: confirm only one render executed for a batch (metrics executed count increments by 1).

## Edge Cases
- Empty selection: batch operations no-op (no history entry).
- Overlapping diffs (two consecutive toggles): each creates separate history entry enabling correct reversal.
- Large selection performance: ensure diff apply uses slice iteration (document; micro-opt not mandatory now).

## Dependencies
- Orchestrator (07) for batch render trigger.
- Persistence (05) only for underlying preset data (not history).

## Rollback
- Remove selection & history; revert to per-cell activation only.

## Notes
- Keep history bounded? (Optional: cap at 100 entries; drop oldest.) Document decision; implement if trivial.

## Docs impact
- README.md: Add brief "Activations grid batch operations & undo" subsection.
- pf_synth_preset_editor_spec.md: Detail cell states and selection gestures.
- CHANGELOG.md: Unreleased: "Added activations grid multi-selection, batch operations, and lightweight undo/redo history." 
