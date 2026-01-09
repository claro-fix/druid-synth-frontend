# Outcome – Task 18: Hybrid render trigger policy & metrics

## Summary
Refined the `Hybrid` render trigger policy to balance responsiveness and render restraint:
- `SettingsChanged` and `ViewChanged` now both schedule renders with trailing debounce and a max-wait flush for continuous interaction (ensuring settings visibility without excessive renders).
- Added immediate execution path for `ExplicitUserRequest` (bypasses debounce/max-wait) while preserving hash-skip and stale-drop semantics.
- Ignored `AutoIntervalTick` under Hybrid (deferred for future opt-in).
- Implemented max-wait recompute rule: `max_wait_ms = clamp(2 * debounce_ms, 400, 3000)` and added `set_debounce_ms` API.
- Added policy tests & core state machine tests for Hybrid scenarios (idle vs continuous interaction, explicit precedence, forced flush).
- Updated CHANGELOG, task file, and IMPLEMENTATION with Hybrid semantics and metrics interpretation.

## Changes
- `render_orchestrator.rs`: refined `should_trigger`, immediate path in `request`, recompute method `recompute_max_wait`, `set_debounce_ms` API, Hybrid unit tests.
- `tests/policy.rs`: updated expectations for Hybrid (SettingsChanged allowed).
- `tasks/18-hybrid-render-trigger-policy-and-tests.md`: marked tasks/tests delivered; added metrics blurb.
- `IMPLEMENTATION.md`: appended metrics notes for Hybrid.
- `CHANGELOG.md`: added Unreleased entry for Task 18 (Hybrid refinement).

## Verification
- All editor crate tests pass (`cargo test -p pf-synth-preset-editor --quiet`): 56 library tests + policy tests + new Hybrid tests successful.
- Build warnings unchanged (no new warnings introduced).
- Core tests confirm:
  - Single execution after debounce for rapid view changes.
  - Settings changes execute without waiting beyond max-wait (debounce path exercised).
  - Immediate explicit request executes at once (simulated by forcing deadlines in core test).
  - Latency window logic unaffected.
  - Policy matrix updated and passes.

## Metrics Interpretation (current scope)
- executed: counts any successful render (debounced, forced, or immediate).
- dropped_stale: stale completions arriving after a more recent request.
- skipped_hash_match: identical hash skip while idle (applies to explicit).
- last_trigger_kind: trigger string for latest execution.
Deferred: richer counters separating forced vs debounced vs immediate.

## Deferred / Follow-ups
- Additional metrics counters (forced vs debounced vs immediate).
- Interval tick semantics under Hybrid (policy extension).
- UI overlay enhancements to distinguish execution mode.
- Potential FakeClock integration for full orchestrator (beyond core tests) in wasm/browser harness.

## Acceptance Criteria Met
- Idle triggers single render after debounce.
- Continuous interaction flushes at (debounce or max-wait) without duplicate until new change.
- Explicit requests always trigger immediately (unless identical hash skip).
- Metrics remain accurate for existing counters.

## Risk & Rollback
Low risk; changes confined to orchestrator logic and tests. Rollback would revert `render_orchestrator.rs` modifications and remove Hybrid entries from docs/CHANGELOG.

## Completion Signal
Task file marked delivered; this outcome recorded. Ready to proceed to next task.
