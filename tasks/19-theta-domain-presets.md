# 19 — Theta domain presets
Status: planned
Milestone: R1 (math domain)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → 19; south_north bridge TBD; src/settings.rs; src/components/settings_panel.rs
See also (completed): tasks/completed/24-settings-panel-ui.md — theta presets, custom bounds, and swap/clamp validation with toasts
Depends on: 24-settings-panel-ui

Branch: 19-theta-domain-presets
Task file: tasks/19-theta-domain-presets.md
Outcome file (on completion): task-outcomes/19-theta-domain-presets.md
Next:
- Add convenient theta window presets plus custom min/max with validation

## Purpose
Expose user-friendly presets for the theta domain window along with custom bounds, ensuring deterministic math mapping and validation.

## Scope
- In-scope:
  - Presets enum (e.g., Full, Half, Quarter, Custom)
  - Custom min/max with swap-on-min>max and clamping
  - Settings persistence and panel integration
- Out-of-scope:
  - Live math engine hookup (placeholder until bridge lands)

## Assumptions & constraints
- Assumption: SettingsPanel fields present; persistence flat keys available
- Constraint: Validation runs on blur; toasts on auto-correction

## Invariants & contracts
- Determinism: Presets map to stable numeric ranges
- Performance budget: trivial
- Public API surface: `ThetaWindow` enum in settings

## Deliverables
- Code: `ThetaWindow` typed settings; parsing/formatting
- Tests: unit for swap/clamp; wasm for UI corrections
- Docs: README Settings

## Acceptance (verifier checklist)
- [ ] Presets selectable; custom validated and persisted
- [ ] Auto-corrections toast once per session

## Tasks
- [ ] Implement enum and getters/setters
- [ ] Wire UI and validation
- [ ] Tests (unit + wasm)
- [ ] Docs

## Tests
- Unit: `theta_bounds_swap_and_clamp`
- Integration/WASM: `ui_swaps_min_max_and_toasts`

## Edge cases
- NaN inputs: fall back to defaults

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Confusion around units: add concise help text

## Rollback / roll‑forward
- Rollback: keep presets hidden
- Roll‑forward: hook into math engine

## Docs impact
- README.md — Theta window
- CHANGELOG.md — Unreleased: “Theta domain presets and custom bounds”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored

## Cross-links
- Task 24 — Settings Panel UI: Presets and custom bounds validation, swap/clamp logic, and toasts.
