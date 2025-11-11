# 16 — Activations filters & Binary/Counts mode
Status: planned
Milestone: R1 (editing ergonomics)
Owner: single-agent
Related: Frontend spec → Activation Coefficient Panel; PLAN.md resolution/mute rules
Depends on: selection model, undo hybrid (Task 15), render orchestrator, SplitLayout Easel panel

## Purpose
Provide conventional filtering (value range, prime index/magnitude) and binary/counts mode switching with clear destructive transform semantics and selection coherence.

## Scope
- Filters: `value_min`, `value_max`, `prime_min`, `prime_max` (inclusive). Apply to visibility only; hidden cells removed from selection automatically (SplitLayout panel updates selection deterministically).
- “Select All” applies to visible cells only.
- Binary mode: space toggles 0↔1; counts mode: Enter edits numeric value (>=0). Shift+Click zero works in both.
- Counts→Binary transform: non-zero→1, zero→0 (destructive); toast with Undo action.
- No automatic restoration when returning to counts (manual undo only).
- Resolution resize: maintain mute vector; downsizing mutes out-of-range entries; upsizing keeps them muted until user reactivates.
- Always send activations + muted vectors in render payload.

## Deliverables
- Filter state struct and application pipeline (pure function) producing visible indices.
- Mode switch logic with destructive transform + toast + Undo hook.
- Mutation handlers updating selection upon filters change.

## Acceptance
- Applying filters hides cells; selection shrinks deterministically; batch operations never affect hidden cells.
- Counts→Binary transform emits toast and is undoable (per-cell histories updated).
- Mode switch triggers a render only if values actually change (hash delta); binary→counts with no hash change should not trigger.
- Resolution downsizing preserves values of muted-out cells but excludes them from render.

## Tasks
- [ ] Implement filter state & pure visibility function.
- [ ] Integrate filters UI controls (minimal inputs) into Easel panel.
- [ ] Mode switch logic with toast + Undo.
- [ ] Update render payload construction to always include muted vector.
- [ ] Tests for selection shrink and destructive transform.

## Tests
- [ ] Unit: visibility function edge cases (empty range, full range, min>max fallback).
- [ ] Unit: counts→binary transform mapping.
- [ ] Wasm: apply filters, perform batch edit, ensure hidden cells unaffected.
- [ ] Wasm: mode switch toast appears & Undo restores prior counts.

## Edge Cases
- Invalid numeric input (negative counts) blocked client-side.
- value_min > value_max or prime_min > prime_max → treat as no filter.

## Docs impact
- README: Filter & mode section.
- IMPLEMENTATION.md: filter pipeline description.
- CHANGELOG: Unreleased entry.

## Quality gates
- Build & tests PASS.
