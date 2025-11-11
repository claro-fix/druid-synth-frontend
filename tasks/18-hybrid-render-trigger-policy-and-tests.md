# 18 — Hybrid render trigger policy & metrics
Status: planned
Milestone: R1 (render orchestration)
Owner: single-agent
Related: PLAN.md → Settings (Render Trigger Policy); render_orchestrator.rs; metrics overlay (Task 12)
Depends on: existing orchestrator core, debounce setting persistence

## Purpose
Implement and test the Hybrid trigger policy for a balanced, responsive UX under interaction while avoiding excessive renders.

## Scope
- Define Hybrid mapping:
  - SettingsChanged → debounced auto (always allowed).
  - ViewChanged → fire when idle for debounce OR on interaction end (release), whichever comes first; continuous interaction triggers at max-wait deadline if no idle.
  - ExplicitUserRequest → always immediately (bypassing debounce, still updates metrics).
  - AutoIntervalTick → disabled (ignored) by default.
  - Other(String) → treat as SettingsChanged unless overridden later.
- Max-wait default = 2 × debounce (clamped: min 400ms, max 3000ms).
- Integrate metrics increments: executed, skipped_hash_match, dropped_stale, last_trigger_kind.
- Ensure metrics counters remain correct with existing overlay (Task 12). Context/provider migration (Task 12c) is future work; tests assert snapshot values only.

## Deliverables
- Completed `should_trigger` Hybrid branch & supporting orchestrator logic paths.
- Fake clock tests simulating movement/idle patterns.
- Configuration path ensuring changing debounce updates internal max-wait (recompute rule).

## Acceptance
- Continuous pan for > (debounce + max-wait) forces one render at max-wait; subsequent idle triggers no duplicate until new change.
- Idle after a change (no events for > debounce) triggers a render exactly once.
- Explicit user request triggers immediate render even if a ViewChanged is pending.
- Metrics reflect counts accurately across scenarios.

## Tasks
- [ ] Fill Hybrid branch in `should_trigger` and orchestrator request path.
- [ ] Implement max-wait recompute on debounce change.
- [ ] Add fake clock harness for deterministic timing tests.
- [ ] Add unit tests: idle trigger, continuous interaction, explicit user request precedence.
- [ ] Add metrics assertion tests.

## Tests
- [ ] Unit: idle vs continuous timeline simulation.
- [ ] Unit: explicit request interrupts pending debounce.
- [ ] Unit: max-wait clamp logic when debounce extremes set.

## Edge Cases
- Debounce decreased mid-pending; ensure deadlines recomputed safely.
- Hash unchanged; orchestrator skips execution and increments skipped counter.

## Docs impact
- IMPLEMENTATION.md: elaborate Hybrid semantics table.
- CHANGELOG: Unreleased entry.

## Quality gates
- Build/tests PASS.
