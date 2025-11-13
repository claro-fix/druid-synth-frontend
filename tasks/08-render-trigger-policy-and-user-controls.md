# 08 — Render trigger policy and user controls
Status: planned
Milestone: R1 (render control)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → 08; src/render_orchestrator.rs; src/components/{easel_runtime_header.rs,settings_panel.rs}
Depends on: 07-render-orchestrator-debounce-and-stale-drop

Branch: 08-render-trigger-policy-and-user-controls
Task file: tasks/08-render-trigger-policy-and-user-controls.md
Outcome file (on completion): task-outcomes/08-render-trigger-policy-and-user-controls.md
Next:
- Add policy enum and controls; wire immediate effects to orchestrator

## Purpose
Define how renders are triggered (Manual, Debounced, Hybrid) and expose user-facing controls to switch policy and adjust debounce.

## Scope
- In-scope:
  - Policy enum and mapping to orchestrator triggers
  - Debounce duration setting; immediate application
  - UI controls in Easel header and Settings panel
- Out-of-scope:
  - Multi-stage render pipelines

## Assumptions & constraints
- Assumption: Orchestrator supports manual trigger and debounced scheduling
- Constraint: Debounce in [30, 2000] ms; clamp on blur

## Invariants & contracts
- Determinism: Policy selection deterministically changes behavior
- Performance budget: avoid extra timers; reuse orchestrator debounce
- Public API surface: `RenderPolicy` enum

## Deliverables
- Code: policy enum, settings, orchestrator wiring; UI controls
- Tests: unit for mapping; wasm for immediate effect from UI change
- Docs: README Settings

## Acceptance (verifier checklist)
- [ ] Policy toggles map to orchestrator behavior immediately
- [ ] Debounce applies instantly and persists
- [ ] Manual policy disables auto renders

## Tasks
- [ ] Implement `RenderPolicy` and setter/getter
- [ ] Wire orchestrator to respect policy and debounce
- [ ] Add controls in Easel header and Settings panel
- [ ] Tests (unit + wasm)
- [ ] Docs

## Tests
- Unit: `policy_to_trigger_mapping`
- Integration/WASM: `policy_applies_immediately_from_ui`

## Edge cases
- Invalid values in storage: reset to defaults

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Confusion switching policies: add concise helper text

## Rollback / roll‑forward
- Rollback: force Manual; UI reflects disabled state
- Roll‑forward: per-action policies later

## Docs impact
- README.md — Render policy
- CHANGELOG.md — Unreleased: “Render trigger policies and user controls”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored
