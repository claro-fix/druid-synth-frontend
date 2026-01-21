73 — Fix theta presets and segment defaults
===========================================
Status: done
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: AGENTS.md → theta/view math; UI_LAYOUT_SPEC.md → Layer Inspector
Depends on: none

Branch: 73-fix-theta-presets
Task file: tasks/73-fix-theta-presets.md
Outcome file (on completion): task-outcomes/73-fix-theta-presets.md
Next:
- None (completed; multi-trace seeding deferred to task 75-layer-preset-picker).

## Purpose
Clean up theta preset UX and defaults: replace current Half/Full SD options with eight explicit segments across (-8π, 8π) and auto-seed new layers with one trace per segment using sensible colors/styles.

## Scope
- In-scope: Layer Inspector theta preset dropdown; theta window mapping; new-layer trace seeding; colors/styles for seeded traces; docs/tests touching theta presets.
- Out-of-scope: Persistence format changes; backend API shape; non-theta panel styling.

## Assumptions & constraints
- Assumption: Shadow Domain constant SD = 8π (per crate theta helpers) remains authoritative.
- Constraint: Deterministic, no wall-clock or randomness; preserve existing data-testid/ARIA where present.
- Constraint: No persistence key churn; custom theta values remain supported.

## Invariants & contracts
- Determinism: Theta windows derived from constants; seeded traces stable order/colors.
- Performance: No meaningful impact; only UI data mapping and seed construction.
- Error handling: Existing validation paths reused; no new silent clamps beyond current validation.
- Public API surface: No new public exports; reuse existing TraceThetaPreset/ThetaWindow mapping.

## Deliverables
- Code: src/components/layer_inspector.rs (dropdown options, selection mapping, labels), src/theta.rs (window helpers/ranges if extended), src/components/canvas_store.rs or layer creation site (trace seeding), model/trace defaults if needed.
- Tests: unit covering preset→window mapping and seeded trace counts/ranges/colors; adjust existing theta preset tests.
- Docs: README/spec snippet if user-facing, possibly UI_LAYOUT_SPEC.md or docs/panels.md.

## Acceptance (verifier checklist)
- [ ] Dropdown shows 8 options labeled A–H with exact ranges: (-8π,-6π], (-6π,-4π], (-4π,-2π], (-2π,0], [0,2π), [2π,4π), [4π,6π), [6π,8π).
- [ ] Selecting an option sets trace theta_start/theta_end to the matching window and stores preset identifier.
- [ ] Creating a new layer yields 8 traces preconfigured with those windows and default colors/styles per mapping; traces remain user-editable.
- [ ] Tests updated/added; cargo test and cargo check pass.

## Tasks
- [ ] Update TraceThetaPreset/ThetaWindow mapping to include segments A–H and range math.
- [ ] Replace Layer Inspector preset dropdown options and labels; wire selection to new presets.
- [ ] Extend new-layer initialization to seed 8 traces with predefined theta windows and color/style defaults.
- [ ] Add data/ARIA consistency checks if new controls introduced.
- [ ] Update docs mentioning theta presets; note seeded traces behavior.
- [ ] Add unit tests for preset mapping and seeded traces (count/order/ranges/colors/styles).

## Tests
- Unit: theta preset mapping covers all 8 segments; new-layer seeding produces 8 traces with correct ranges/colors/styles.
- Integration/WASM (optional): dropdown renders 8 options and selection updates bounds (data-testid if available).

## Edge cases
- Custom theta remains selectable and preserves arbitrary ranges.
- Bounds with tiny epsilon differences still map to nearest segment only when matching exactly; otherwise remain Custom.

## Quality gates
- Build: cargo check — PASS
- Tests: cargo test — PASS
- Lint: clippy — no new warnings (or justify)

## Risks & mitigations
- Risk: Mislabeling or incorrect range endpoints → add table-driven tests for preset→range and range→preset.
- Risk: Seeded traces override existing user-created defaults → gate seeding to new layers only; keep ordering stable.

## Rollback / roll-forward
- Rollback: restore prior theta preset enum/labels and layer seeding defaults.
- Roll-forward: add feature flag for experimental theta bands if regressions appear.

## Docs impact
- README or docs/panels.md: note 8 theta presets and seeded traces behavior.
- UI_LAYOUT_SPEC.md: update Layer Inspector dropdown labels.
- CHANGELOG: Unreleased entry describing new theta presets and seeding.

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests updated/added and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] “Next” cleared or follow-ups filed
- [ ] cargo test completes within 3 minutes; few/no ignored tests
