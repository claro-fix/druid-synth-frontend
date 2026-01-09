# Outcome — Task 07: Render orchestrator (debounce & stale-drop)

Date: 2025-11-13
Branch: 07-render-orchestrator-debounce-and-stale-drop

## Summary
Implemented a deterministic render orchestrator with trailing debounce, a max-wait safety cap, and latest-wins stale-drop semantics. The orchestrator computes a structural request hash, coalesces rapid triggers into a single execution, and ensures that only the newest completion updates the UI. It records metrics (in_flight flag and last_latency_ms rolling window), and integrates exponential backoff (2 retries) and decode-before-swap to avoid flicker.

## Files touched
- `src/render_orchestrator.rs` — OrchestratorCore, metrics, async completion path; added core unit tests for monotonic ids and stale completion dropping.
- `src/lib.rs` — re-exports intact; orchestrator remains public.
- `README.md` — orchestrator behavior already documented; aligned with implementation.
- `CHANGELOG.md` — Task 07 entry under Unreleased.

## Acceptance coverage
- Debounce coalescing — PASS (unit test via core burst simulation).
- Stale response drop — PASS (unit tests: stale completion is dropped when a newer request is pending).
- Metrics snapshot (in_flight, last_latency_ms) — PASS (core metrics and average helper).

## Quality gates
- Build: PASS (cargo check)
- Tests: PASS (cargo test -p pf-synth-preset-editor)
- Lint: pending

## Notes & follow-ups
- The timer wake-up currently leaves poll() invocation to the caller; a small follow-up can call poll() from the timeout closure via a Weak pointer to avoid any missed wakeups.
- Optional: add a FakeClock for a higher-level integration test that simulates time and verifies trailing debounce without relying on real timers.