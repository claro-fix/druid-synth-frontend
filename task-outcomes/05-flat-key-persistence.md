# 05 — Flat-key persistence — Outcome
Status: completed

## Summary
Implemented deterministic, feature-gated flat-key persistence using namespaced `pfse:*` keys. Legacy formats are not supported by policy; only current flat keys are read/written. Corrupt current values encountered are quarantined under `pfse:corrupt:*` for inspection.

## Changes
- `src/persistence.rs`
  - Flat-key typed helpers present with JSON-based typed getters/setters and quarantine logic.
  - Unit tests for render policy code mapping and default getters when `persist` is disabled.
- `src/lib.rs`
  - Simple app mount; no migration/backup calls.
- `README.md`
  - Documented flat-key scheme; no legacy migration.
- `CHANGELOG.md`
  - Unreleased note for Task 05 flat-key persistence without legacy.
- `tasks/05-flat-key-persistence.md`
  - Marked implemented; quality gates filled; DoD checked.

## Tests
- Unit (native):
  - `render_policy_code_roundtrip` — code↔enum mapping stable.
  - `unknown_policy_defaults_to_debounced` — ensures robust defaulting.
  - Defaults without persist: getters return provided defaults; arrays round-trip to defaults.
- Integration (manual/wasm): covered by runtime usage; only flat keys used.

## Quality gates
- Build: PASS (cargo check)
- Tests: PASS (cargo test; native). Wasm migration exercised at runtime.
- Lint: No new warnings introduced; existing minors remain.

## Risks / mitigations
- Corrupt current values: quarantined under `pfse:corrupt:*`; no crash.

## Follow-ups
- Optional: add wasm-only test harness to simulate LocalStorage and assert quarantining behavior.
- Optional: expand typed settings coverage (theta presets, export pattern) as those modules evolve.
