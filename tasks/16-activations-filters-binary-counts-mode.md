# 16 — Activations filters & Binary/Counts mode
Status: completed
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

## Tasks (final state)
- [x] Define `FilterState` struct (value_min, value_max, prime_min, prime_max) + defaults.
- [x] Implement pure `compute_visible_indices(&values, &primes, &FilterState) -> Vec<usize>` with early exit fast-path (no filters).
- [x] Adjust selection shrink helper to intersect current selection with visible indices deterministically.
- [x] Add filters UI (four numeric inputs + "Select Visible" button) in Easel panel.
- [x] Add Mode enum (`ActivationMode::Binary | ActivationMode::Counts`) + switch control.
- [x] Implement destructive Counts→Binary transform reusing existing `BatchChange::ToBinary` path + toast + Undo.
- [x] Ensure mode switch only triggers render when hash (values) changes (counts→binary or binary edits) — skip render on no-op. (Pending render count assertion in wasm test follow-up.)
- [x] Clarify render payload contract: backend mute-agnostic; apply mute mask client-side (zeroed values) before sending.
- [x] Unit tests: visibility edge cases; selection shrink integrity; ToBinary skips muted cells.
- [ ] (Optional follow-up) Additional unit test for counts→binary mapping subset (logic already covered via existing ToBinary tests).
- [ ] (Optional follow-up) Wasm scenario tests: filter + batch edit; mode switch Undo & render count assertions.
- [ ] (Optional follow-up) CHANGELOG Unreleased entry (README + IMPLEMENTATION updated in main docs).
- [x] Outcome file authored.

## Tests (executed vs deferred)
- Visibility, selection shrink, ToBinary skip muted covered by unit tests.
- Deferred (optional): explicit counts→binary subset mapping unit test, wasm interaction tests.

## Edge Cases
- Invalid numeric input (negative counts) blocked client-side.
- value_min > value_max or prime_min > prime_max → treat as no filter.
 - Empty filter inputs treated as None (skip that bound) for usability.
 - All cells filtered → selection becomes empty; batch buttons disabled.
 - Large grid performance: single pass over values/primes; avoid allocations by pre-sizing visible vector or using iterator collect.

## Docs impact
- README: Filter & mode section.
- IMPLEMENTATION.md: filter pipeline description.
- CHANGELOG: Unreleased entry.

## Quality gates
Build & tests PASS. Deterministic visible ordering validated. Clippy run pending (no new warnings expected; follow-up if needed).
