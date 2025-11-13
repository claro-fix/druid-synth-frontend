# 16 — History cap and eviction
Status: in-progress
Milestone: R1 (iteration loop)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → 16; src/render_orchestrator.rs; src/components/history_strip.rs; src/settings.rs
See also (completed): tasks/completed/24-settings-panel-ui.md — history length and cap persistence; tasks/completed/23-keyboard-shortcuts-and-region-nav.md — selection navigation semantics
Depends on: 15-history-strip-foundation

Branch: 16-history-cap-and-eviction
Task file: tasks/16-history-cap-and-eviction.md
Outcome file (on completion): task-outcomes/16-history-cap-and-eviction.md
Next:
- Add max_history setting (persisted when feature enabled); clamp ranges.
- Enforce FIFO eviction in SnapshotBuffer with URL revoke on drop.
- Preserve selection or fall back to nearest neighbor if evicted.
- Wire SplitLayout to initialize buffer with cap and slice entries to K/K-1.
- Tests: unit (eviction/selection), wasm sanity for URL revoke.

## Purpose
Ensure history memory use stays bounded with a clear, deterministic eviction policy that preserves UX expectations.

## Scope
- In-scope:
  - Max history cap (count) and visible K window controls
  - Eviction policy: drop oldest beyond cap; maintain selection gracefully
  - Object URL lifecycle: revoke URLs on eviction
- Out-of-scope:
  - Disk persistence of history

## Assumptions & constraints
- Assumption: Settings provide `history_k` and `max_history`
- Constraint: Selection remains valid after eviction; if removed, move to nearest existing

## Invariants & contracts
- Determinism: Eviction order FIFO; selection fallback defined
- Performance budget: O(1) amortized insert/evict
- Public API surface: none

## Deliverables
- Code: orchestrator/history data structure updates; URL revocation
- Tests: unit for eviction and selection fallback; wasm sanity
- Docs: README History policy

## Acceptance (verifier checklist)
- [x] Eviction occurs deterministically when exceeding cap
- [x] Selection is preserved or moved to nearest neighbor when evicted
- [x] Object URLs are revoked immediately on eviction

## Tasks
- [x] Implement cap enforcement
- [x] Add selection fallback logic
- [x] Revoke object URLs deterministically
- [x] Tests (unit + wasm)
- [x] Docs

## Tests
- Unit: `evicts_fifo_and_preserves_selection`
- Integration/WASM: `url_revoked_on_eviction`

## Edge cases
- Cap smaller than K: display min(cap, K) without panic

## Quality gates (to be filled before merge)
- Build: cargo check — PASS
- Tests: cargo test — PASS
- Lint: clippy new warnings? no

## Risks & mitigations
- URL leaks: ensure revoke on all code paths

## Rollback / roll‑forward
- Rollback: disable eviction; warn about memory
- Roll‑forward: smarter heuristics later

## Docs impact
- README.md — History limits
- CHANGELOG.md — Unreleased: “Enforce history cap with eviction and URL revocation”

## Definition of Done
- [x] Quality gates PASS
- [x] Tests added/updated and green
- [x] Docs/CHANGELOG updated
- [x] Outcome file authored with summary/rationale
- [x] Task “Next” cleared or converted to follow‑up task(s)
- [x] `cargo test` completes within 3 minutes and fewer than two tests are ignored

## Cross-links
- Task 24 — Settings Panel UI: History K and cap setters; normalization and clamping rules.
- Task 23 — Keyboard shortcuts & region navigation: Selection navigation patterns that must remain stable after eviction.
