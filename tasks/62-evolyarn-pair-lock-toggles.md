# 62 — Evol/Yarn Pair Lock Toggles
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: README.md → Evol/Yarn panel; AGENTS.md → frontend tasks
Depends on: 61 (granularity logic helpful but not required)

Branch: 62-evolyarn-pair-lock-toggles
Task file: tasks/62-evolyarn-pair-lock-toggles.md
Outcome file (on completion): task-outcomes/62-evolyarn-pair-lock-toggles.md
Next:
- Define lock state & persistence (optional) for evolution and yarn pairs
- Implement lock buttons with average-on-activate logic
- Wire slider updates to propagate mirrored changes when locked
- Add accessible labels and status text

## Purpose
Enable synchronized adjustment of Evolution (Eα/Eβ) and Yarn (Yα/Yβ) parameter pairs via lock toggles that average values on activation and mirror updates while locked.

## Scope
- In-scope: Lock button components, averaging logic, mirrored slider update, inline status tagline, optional persistence of lock state, tests, docs.
- Out-of-scope: Granularity (separate task), manual override (task 61), backend changes.

## Assumptions & constraints
- Activation sets both pair values to their average ( (a+b)/2 ).
- While locked, moving either slider updates both to the same new value (after any snapping from 61 if present).
- Unlock preserves current values (no re-averaging).
- Persistence optional; if implemented, feature-gated under `persist`.

## Invariants & contracts
- Determinism: Average computed via (a+b)/2 f32; formatting via `format_compact_f32`.
- Mirroring occurs only on user-driven slider events (pointerup/change/blur), not during programmatic updates.
- Error handling: None beyond validating [0,1]; values outside rejected upstream by existing validation.
- Public API: Internal UI only; no new external surface unless needed for testing (test hooks/data-testids).

## Deliverables
- Code: updates to `evolyarn_panel.rs` (+ optional `pair_lock.rs` helper).
- Tests: unit (average function), wasm (lock activation, mirrored drag, unlock behavior).
- Docs: README lock subsection; CHANGELOG entry.

## Acceptance (verifier checklist)
- [ ] Lock buttons render with data-testids: `evol-lock-btn`, `yarn-lock-btn`.
- [ ] Clicking lock button when unlocked averages values and sets status “Locked”.
- [ ] Dragging one slider while locked updates both displays & values.
- [ ] Unlock leaves current values unchanged and status “Free”.
- [ ] Keyboard Enter on focused lock button toggles state.
- [ ] ARIA: lock buttons have `aria-pressed` reflecting state.
- [ ] No console errors.

## Tasks
- [ ] Implement lock state (UseState) & average helper
- [ ] Add buttons with status text and aria-pressed
- [ ] Hook into slider change/blur events to mirror when locked
- [ ] Optional persistence key(s) `pfse:evol_lock`, `pfse:yarn_lock`
- [ ] Unit tests (average idempotence when values equal)
- [ ] WASM tests (activate average, drag mirror, unlock persistence if added)
- [ ] Docs & CHANGELOG update
- [ ] Outcome file

## Tests
- Unit:
  - `average_lock_activation` — given (0.2,0.8) lock sets both to 0.5
  - `average_lock_equal_values` — given (0.3,0.3) lock leaves both at 0.3
- WASM:
  - `pair_lock_activate_wasm`
  - `pair_lock_drag_mirror_wasm`
  - `pair_lock_unlock_wasm`

## Edge cases
- Activation when already equal values
- Rapid toggling (no intermediate renders lost)
- Drag while lock toggled mid-drag (apply at pointerup only)

## Quality gates
- Build: cargo check PASS
- Tests: cargo test PASS
- Lint: clippy no new warnings (or justified)

## Risks & mitigations
- Unexpected mid-drag value jumps → apply mirroring at end events (pointerup/blur) + optional immediate preview
- User confusion about average vs snap order → clarify tagline: “Lock: averaged then mirrored on change.”

## Rollback / roll-forward
- Rollback: remove lock code paths & persistence keys
- Roll-forward: add partial lock (mirror only one direction) or ratio lock

## Docs impact
- README.md — add Lock subsection
- CHANGELOG.md — Unreleased: “Evolution/Yarn panel: pair lock toggles for α/β.”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests green
- [ ] Docs updated
- [ ] Outcome file added
- [ ] Next cleared or follow-ups created
