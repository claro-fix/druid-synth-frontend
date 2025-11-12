# Outcome — 08 Render trigger policy & user controls

Status: implemented (merged to branch 08-render-trigger-policy-and-user-controls)
Owner: single-agent
Date: 2025-11-09

## Summary
Implemented configurable render trigger policy system allowing users to choose when automatic renders occur. Added enum `RenderTriggerPolicy` with variants: `AutoOnChange`, `AutoDebounced` (alias), `Manual`, `Hybrid`. Persisted selection via existing persistence module (feature gated). Integrated gating into orchestrator triggers replacing direct unconditional refresh calls. Added a UI dropdown component `RenderPolicyControl` displaying current policy and enabling changes; manual render button now conditionally enabled/disabled.

## Changes
- Added `RenderTriggerPolicy` enum and helper methods (string codes, fallback handling) in `src/persistence.rs`.
- Added gating helper `should_trigger(policy, trigger)` and `RenderTrigger` enum in `src/render_orchestrator.rs`.
- Refactored existing refresh emission points in `src/lib.rs` to route through a `policy_allows` callback producing specific `RenderTrigger` kinds.
- Introduced `components/render_policy_control.rs` (exported in `components/mod.rs`) and mounted in header UI.
- Disabled manual Render button for auto policies (AutoOnChange, AutoDebounced) while active for Manual/Hybrid.
- Added unit tests: enum code round-trip, `should_trigger` matrix, orchestrator core invariants (debounce, maxWait, hash skip, latency metrics).
- Added wasm test scaffold validating Manual policy persistence (full render count integration deferred to metrics overlay task 12).

## Acceptance Coverage
- Persistence across reload: verified via unit + wasm test for stored code retrieval.
- Manual policy: suppresses automatic triggers; user must click Render button (button enabled only in Manual/Hybrid).
- Hybrid policy: initial mapping classifies view changes as light (auto) and structural preset changes as heavy (manual required); documented stub prepared for expansion.
- UI indicates current policy (dropdown selection) and disables manual render button when not applicable.
- Fallback: Unknown persisted string returns default `AutoDebounced` with console warning (covered in unit test).

## Notes & Follow-ups
- Hybrid classification table to be expanded in `IMPLEMENTATION.md`/spec (stub added; detail can grow under Task 12 metrics overlay where richer diagnostics will aid user understanding).
- Integration test asserting zero renders under Manual pending a lightweight metrics tap (will leverage overlay once implemented in Task 12).
- Consider exposing orchestrator metrics (latency, skip counts) alongside policy for immediate feedback (Task 12).
 - Clarified payload mute handling: backend remains mute-agnostic; activations are pre-masked (zeroed) client-side before hash generation and request emission (see Task 16 update). This avoids sending a separate muted vector field.

## Risk & Rollback
Low risk; changes are additive and gated via persistence. Rollback: revert enum + UI component; restore unconditional refresh emissions.

## Files Touched (high-level)
- src/render_orchestrator.rs (policy gating + metrics)
- src/persistence.rs (enum + persistence helpers)
- src/components/render_policy_control.rs (new)
- src/components/mod.rs (export)
- src/lib.rs (trigger wiring)
- tests/* (policy + orchestrator core + wasm scaffold)
- README.md / IMPLEMENTATION.md (orchestrator and policy notes)

## Next
- Proceed to Task 09 (viewbox zoom/pan enhancements) or Task 10 depending on priority alignment.
- Add metrics overlay (Task 12) to enable deeper integration testing of policy effects.
