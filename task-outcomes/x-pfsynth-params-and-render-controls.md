# Outcome: Parameters & Render Controls consolidation, snapshots, and accessibility

Date: 2025-11-16

Scope
- Consolidate Parameters & Render Controls, add Intensity C with strict validation and debounce.
- Introduce StatusAnnouncer polite aria-live announcements.
- Consolidate snapshots into directory module; add baseline capture/apply helper.
- Fix Yew onclick typing/braces; orchestrator clears in_flight on error.

Changes
- Frontend
  - snapshots: canonical module now `src/snapshots/mod.rs` with `baseline.rs`; removed legacy `src/snapshots.rs` to prevent drift.
  - StatusAnnouncer: root-mounted aria-live region announcing render lifecycle.
  - Parameters panel: Intensity C input added; corrected onclick mapping and html braces.
  - Orchestrator: ensure completion path is signaled on error (clears in_flight).
  - SplitLayout tokens: normalized usage and minor cleanup.
- Tests
  - Added wasm tests: `tests_wasm/status_announcer_wasm.rs` and `tests_wasm/activations_reset.rs`.
  - Added unit test for baseline JSON roundtrip.

Quality gates
- Build: PASS
- Tests: PASS (frontend suite including wasm tests)
- Lint/Typecheck: PASS (one backend dead_code warning acknowledged)

Determinism & hygiene
- No wall-clock usage added; baseline JSON stable; request ids monotonic per session.
- Object URL lifecycle unchanged; no leaks introduced.

Notes / Next
- Optional: further docs polish around snapshots; consider adding a tiny example snippet showing baseline apply.
- Optional: add compile-time gate to silence the backend example struct warning or wire fields.
