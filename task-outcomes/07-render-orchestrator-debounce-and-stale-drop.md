# Outcome — 07 Render orchestrator: debounce & stale-drop

Date: 2025-11-08
Branch: 07-render-orchestrator-debounce-and-stale-drop

## What changed
- Introduced `RenderOrchestrator` backed by a pure `OrchestratorCore` state machine.
- Implemented trailing debounce (250 ms) with maxWait (1200 ms) and latest-wins stale-drop.
- Added hash-based skip for redundant triggers.
- Surfaced basic metrics snapshot: total_requests, executed, dropped_stale, skipped_hash_match, last_latency_ms, last_trigger_kind, in_flight.
- Wired latency from async completion into `core.complete`.
- Kept image decode-before-swap and LRU blob cache; guarded object URL swap on stale results.

## Files touched
- `src/render_orchestrator.rs` — major refactor; added `OrchestratorCore`, metrics; async latency path.
- `src/lib.rs` — exposed `render_orchestrator` as `pub`.
- `tests/orchestrator_core.rs` — unit tests for debounce, maxWait, hash skip, stale completion.
- `tests/orchestrator.rs` — wasm test scaffold (placeholder for future integration tests).
- Docs: `IMPLEMENTATION.md` updated; README/spec/AGENTS/CHANGELOG touched.

## Acceptance coverage
- Debounce coalescing — PASS (unit test).
- MaxWait burst execution — PASS (unit test).
- Stale response drop — PASS (unit test + adapter guard).
- Hash skip — PASS (unit test).
- Latency recorded in metrics — PASS (via `core.complete`).

## Notes & follow-ups
- Metrics latency is recorded in core; UI exposure will come with Task 11/12.
- Consider migrating adapter timers to use the core’s deadlines for fewer setTimeouts; current polling is sufficient for R1.