# 96-add-c-slider — Expose C intensity via DiscreteNumberSlider
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: AGENTS.md → sizing/c-intensity; USER_STORIES.md → render controls
Depends on: 95-growth-panel-splitout

Branch: 96-add-c-slider
Task file: tasks/96-add-c-slider.md
Outcome file (on completion): task-outcomes/96-add-c-slider.md
Next:
- Verify render payload/hash paths use updated `c` (doc args synced via c_state; confirm hash coverage).
- Add wasm test for `DiscreteNumberSlider` (1..=C_MAX default 6) committing and dispatching once.
- Consider legacy panel parity or removal once new sizing panel is primary.
- Run `cargo fmt`/`cargo test` and update outcomes/CHANGELOG if needed.

## Purpose
Implement the `C` (intensity) control as a discrete slider with integer steps 1..=C_MAX (default 6), reusing the existing `DiscreteNumberSlider` component so users can adjust intensity while keeping render behavior and debouncing consistent with other sizing inputs.

## Scope
- In-scope: UI control for `C`, struct field updates, wiring to preset/state, render dispatch, tests, and small docs/task updates.
- Out-of-scope: backend API changes, persistence shape changes, or new sizing semantics beyond discrete 1..12 selection.

## Assumptions & constraints
- Assumption: `C` domain remains integer 1..=C_MAX (default 6) and uses `validate_c` for enforcement.
- Constraint: Use `DiscreteNumberSlider` (commit-only) with visible options covering all integers up to `C_MAX` (default 6); no fractional values.

## Invariants & contracts
- Determinism: Render payloads must only change when `C` changes value; no time-based effects.
- Performance budget: Slider updates follow existing 250 ms debounce path; no extra renders beyond commits.
- Error handling: Invalid values clamp via `validate_c`; UI must prevent NaN/inf.
- Public API surface: None (UI-only change; shared model unchanged unless required by wiring). `C_MAX` is an app-side constant (default 6) for future tuning.

## Deliverables
- Code: `src/components/*` (slider mount), wiring in `split_layout`/controls, payload usage for `c`, app constant for `C_MAX` (default 6).
- Tests: unit (validation if added) and wasm integration covering slider commit + dispatch.
- Docs: task file updates; note in relevant UI docs if control placement changes.

## Acceptance (verifier checklist)
- [ ] `C` slider shows discrete positions 1..=C_MAX (default 6) using `DiscreteNumberSlider`; data-testid: `p-c` (or new id recorded).
- [ ] A11y: slider has label/aria-label; keyboard Enter commits; tab order matches rail controls.
- [ ] Render payload carries selected `c` (no hardcoded `1` or `C_MAX`); hashes update only on value change.
- [ ] No new console errors/warnings during slider interaction and render.

## Tasks
- [ ] Mount `C` `DiscreteNumberSlider` in the sizing/controls panel with id/data-testid.
- [ ] Wire `on_commit` to update `c_state`/preset and trigger debounced render via dispatcher.
- [ ] Ensure payload builders read `c` from state/preset (remove hardcoded defaults), validate with `validate_c`, and honor `C_MAX` (default 6).
- [ ] Update docs/task references if control placement changes; add acceptance notes.
- [ ] Add tests (unit for validation/path; wasm for UI commit and render dispatch).

## Tests
- Unit:
	- validate_c_pass_fail — clamps/rejects out-of-range inputs for `c` if touched.
- Integration/WASM (if UI/async):
	- c_slider_commits — selecting each discrete position (1..=C_MAX default 6) sends a render request with matching `c` and keeps debounce policy.
- Benches (optional, hot paths):
	- None planned.

## Edge cases
- Lowest bucket (1) and highest bucket (C_MAX default 6) commit cleanly and render once each.
- Non-finite input from DOM (NaN/inf) resets to last valid value and does not crash.

## Quality gates (to be filled before merge)
- Build: cargo check — TODO
- Examples (only when touched): cargo check --examples — TODO
- Tests: cargo test — TODO
- Lint: clippy new warnings? yes/no — TODO (justify allows if any)

## Risks & mitigations
- Risk: Payload still uses hardcoded `c=1` leading to no-op UI → Mitigate by adding tests asserting payload `c` matches slider.
- Risk: Debounce regression causing extra renders → Mitigate with wasm test counting dispatches.

## Rollback / roll-forward
- Rollback: revert slider mount and payload changes; restore previous hardcoded `c` behavior.
- Roll-forward: add persistence of `C` under `pfse:c` (if desired) as follow-up.

## Docs impact
- README.md — note restored `C` slider in controls (if mentioned).
- docs/ux/auto_render_policy.md — unchanged unless debounce semantics change.
- CHANGELOG.md — Unreleased: “Restore `C` intensity slider with discrete 1–12 options.”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow-up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored
