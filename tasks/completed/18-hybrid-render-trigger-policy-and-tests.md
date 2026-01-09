# 18 — Hybrid render trigger policy & metrics
Status: In Progress
Milestone: R1 (render orchestration)
Owner: single-agent
Related: PLAN.md → Settings (Render Trigger Policy); render_orchestrator.rs; metrics overlay (Task 12)
Depends on: existing orchestrator core, debounce setting persistence

## Purpose
Implement and test the Hybrid trigger policy for a balanced, responsive UX under interaction while avoiding excessive renders.

## Scope
- Define Hybrid mapping:
  - SettingsChanged → debounced auto (always allowed); if continuous changes prevent idle, enforce max-wait flush so updated settings appear promptly.
  - ViewChanged → fire when idle for debounce OR on interaction end (release), whichever comes first; during continuous interaction, trigger at max-wait deadline if no idle.
  - ExplicitUserRequest → always immediately (bypassing debounce and max-wait), still applies hash skip and stale-drop semantics.
  - AutoIntervalTick → disabled (ignored) by default.
  - Other(String) → treat as SettingsChanged unless overridden later.
- Max-wait = clamp(2 × debounce, min 400ms, max 3000ms) for app consistency.
- Defer extra metrics counters per user note; keep existing metrics (executed, skipped_hash_match, dropped_stale, last_trigger_kind).
- Ensure metrics counters remain correct with existing overlay (Task 12). Context/provider migration (Task 12c) is future work; tests assert snapshot values only.

## Deliverables
- Completed `should_trigger` Hybrid branch & supporting orchestrator logic paths.
- Fake clock tests simulating movement/idle patterns.
- Configuration path ensuring changing debounce updates internal max-wait (recompute rule).

## Acceptance
- Continuous pan/settings change for > (debounce + max-wait) forces one render at max-wait; subsequent idle triggers no duplicate until new change.
- Idle after a change (no events for > debounce) triggers a render exactly once.
- Explicit user request triggers immediate render even if a ViewChanged is pending.
- Metrics reflect counts accurately across scenarios.

## Tasks (Delivered)
- [x] Fill Hybrid branch in `should_trigger` and orchestrator request path (immediate explicit path, schedule others; ignore interval tick).
- [x] Implement max-wait recompute on debounce change.
- [x] Add fake clock harness for deterministic timing tests (core tests simulate deadlines).
- [x] Add unit tests: idle trigger, continuous interaction (view + settings), explicit user request precedence, max-wait clamp.
- [x] Add metrics interpretation (existing counters only; assertion via core tests indirectly).

## Tests (Delivered)
- [x] Unit: idle vs continuous timeline simulation.
- [x] Unit: explicit request interrupts pending debounce (immediate path simulated by deadline force).
- [x] Unit: max-wait clamp logic (recompute and forced execution scenarios covered).

## Edge Cases
- Debounce decreased mid-pending; ensure deadlines recomputed safely.
- Hash unchanged; orchestrator skips execution and increments skipped counter.

## Docs impact
- IMPLEMENTATION.md: elaborate Hybrid semantics table.
- CHANGELOG: Unreleased entry.

## Quality gates
- Build/tests PASS.
Status: Delivered (pending outcome file creation)

## Metrics Blurb (Hybrid)
Interpretation of existing metrics under Hybrid policy:
- executed: increments for any render (debounced idle, max-wait forced, immediate explicit request).
- dropped_stale: completion of a previously in-flight request superseded by a newer pending/executing render.
- skipped_hash_match: identical hash detected in idle state (no pending/in-flight) causing skip; applies to explicit requests too.
- last_trigger_kind: string representation of the trigger that started the most recent execution.
Deferred: separate counters for forced vs debounced vs immediate (not required for acceptance of Task 18).
