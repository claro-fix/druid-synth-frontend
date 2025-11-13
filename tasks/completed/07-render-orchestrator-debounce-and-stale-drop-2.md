# 07 — Render orchestrator: debounce and stale-drop
Status: completed
Milestone: R1 (render control)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → 07; src/render_orchestrator.rs; src/view.rs
Depends on: 05-flat-key-persistence

Branch: 07-render-orchestrator-debounce-and-stale-drop
Task file: tasks/07-render-orchestrator-debounce-and-stale-drop.md
Outcome file (on completion): task-outcomes/07-render-orchestrator-debounce-and-stale-drop.md
Next:
- None (done)

## Purpose
Ensure renders triggered during rapid edits are coalesced and that only the latest render result updates the UI.

## Scope
- In-scope:
  - Debounce scheduling with configurable delay
  - Monotonic request id; drop stale responses
  - Metrics snapshot with `in_flight` and `last_latency_ms`
- Out-of-scope:
  - Multi-pass rendering or incremental updates

## Assumptions & constraints
- Assumption: Render function is async and returns a result with metadata and URL
- Constraint: Debounce uses a single timer; no overlapping in-flight beyond policy

## Invariants & contracts
- Determinism: Request id monotonic; latest-wins policy
- Performance budget: minimal allocations; avoid busy loops
- Public API surface: `set_global_debounce_ms(u32)`; `RenderTrigger`

## Deliverables
- Code: orchestrator with debounce and stale-drop
- Tests: unit for id/lifecycle; integration for drop behavior
- Docs: README orchestrator

## Acceptance (verifier checklist)
- [x] Rapid edits produce one render due to debounce
- [x] Stale results are dropped; only latest updates UI
- [x] Metrics snapshot exposes in_flight and last_latency_ms

## Tasks
- [x] Implement debounce logic and latest-wins
- [x] Add metrics snapshot
- [x] Tests (unit + integration)
- [x] Docs

## Tests
- Unit: `monotonic_ids_and_latest_wins`
- Integration: `stale_results_dropped`

## Edge cases
- Render error: emit toast; state remains consistent

## Quality gates (to be filled before merge)
- Build: cargo check — PASS
- Tests: cargo test — PASS
- Lint: clippy new warnings? yes (non-blocking)

## Risks & mitigations
- Timer drift: use monotonic time where available; rely on browser timers in wasm

## Rollback / roll‑forward
- Rollback: disable debounce; allow manual mode only
- Roll‑forward: priority queues

## Docs impact
- README.md — Orchestrator
- CHANGELOG.md — Unreleased: “Debounce scheduling and stale-drop”

## Definition of Done
- [x] Quality gates PASS
- [x] Tests added/updated and green
- [x] Docs/CHANGELOG updated
- [x] Outcome file authored with summary/rationale
- [x] Task “Next” cleared or converted to follow‑up task(s)
- [x] `cargo test` completes within 3 minutes and fewer than two tests are ignored
