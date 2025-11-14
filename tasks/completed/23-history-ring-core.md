# 23 — History ring core
Status: planned
Milestone: R1 (iteration loop)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → 23; src/history_ring.rs; src/render_orchestrator.rs
See also (completed): tasks/completed/23-keyboard-shortcuts-and-region-nav.md — selection navigation patterns; tasks/completed/24-settings-panel-ui.md — K and cap semantics
Depends on: 16-history-cap-and-eviction

Branch: 23-history-ring-core
Task file: tasks/23-history-ring-core.md
Outcome file (on completion): task-outcomes/23-history-ring-core.md
Next:
- Implement a fixed-capacity ring buffer for render history with selection cursor

## Purpose
Provide a robust, allocation-light ring buffer to back the history strip and keyboard navigation.

## Scope
- In-scope:
  - Fixed-capacity ring with indices for head/tail and a selection cursor
  - APIs: push(render), select_prev/next, get_visible(K)
  - Object URL lifecycle: revoke on overwrite
- Out-of-scope:
  - Disk persistence

## Assumptions & constraints
- Assumption: Capacity obtained from settings; K window from UI
- Constraint: No reallocations; indices wrap around with modulo arithmetic

## Invariants & contracts
- Determinism: Push and selection semantics stable
- Performance budget: O(1) operations; no heap on hot path
- Public API surface: `HistoryRing` struct with methods

## Deliverables
- Code: `history_ring.rs` with unit tests
- Tests: unit for wrap-around and selection
- Docs: README History internals

## Acceptance (verifier checklist)
- [ ] Ring handles wrap-around correctly; overwrites revoke URLs
- [ ] Selection prev/next bounded and deterministic
- [ ] get_visible(K) returns ordered slice for rendering

## Tasks
- [ ] Implement ring buffer and tests
- [ ] Integrate with orchestrator on render completion
- [ ] Docs

## Tests
- Unit: `wraps_and_overwrites_with_revocation`, `selection_prev_next_bounds`

## Edge cases
- Capacity 1: always overwrites; selection stays at 0

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- URL leak on overwrite: ensure revoke path on all cases

## Rollback / roll‑forward
- Rollback: keep vector-based list temporarily
- Roll‑forward: add iterators and snapshots

## Docs impact
- README.md — History data structure
- CHANGELOG.md — Unreleased: “History ring buffer foundational API”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored

## Cross-links
- Task 23 — Keyboard shortcuts & region navigation: Selection cursor movement contract.
- Task 24 — Settings Panel UI: History K/cap semantics expected by the ring.
