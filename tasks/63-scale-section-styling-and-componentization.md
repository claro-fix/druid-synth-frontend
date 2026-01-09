# 63 — Scale Section Styling & Componentization
Status: planned
Milestone: R1
Owner: UI/Frontend
Depends on: 57,58,60,61 (established panel patterns & validation utilities)

Branch: 63-scale-section-styling-and-componentization
Task file: tasks/63-scale-section-styling-and-componentization.md
Outcome file (on completion): task-outcomes/63-scale-section-styling-and-componentization.md
Next:
- Extract current inline Scale HTML into `ScaleSection` component
- Implement validation+formatting helper (min/max range) and error states
- Apply unified panel styling classes + tokens
- Add unit + wasm tests for presets/custom size behavior
- Update README + CHANGELOG

## Purpose
Refactor the existing inline Render Size (Scale) control block from plain HTML into a styled, accessible, token-driven component consistent with other panels (PF Synth Controls, Activations, Pager). Provide clear affordances, validation feedback, and deterministic state transitions while preparing for future advanced size options (e.g., DPI, aspect presets).

## Scope
In-scope:
- New `ScaleSection` Yew component (extraction, markup, styling classes, props).
- Validation function (range + integer semantics) and formatting helper (compact numeric display).
- Error and helper text ARIA wiring.
- Tests (unit for validation, wasm for UI rendering + invalid state).
- Documentation updates (README; possibly spec snippet).
Out-of-scope:
- DPI/aspect advanced drawer (future task).
- Persistence changes beyond existing size storage semantics.

## Assumptions & Constraints
- Existing size state managed upstream (render orchestrator/persistence); component receives callbacks.
- Range fixed [12, 5600] px (clamp & validate; no silent correction).
- Performance non-critical (simple numeric parsing); must not trigger excessive renders (commit on blur/Enter only for custom input).

## Invariants & Contracts
- Determinism: Formatting and validation produce stable outputs; no random or time-based variations.
- Performance: O(1) per validation; no additional allocations beyond small strings.
- Error handling: Invalid custom size does not trigger a render; displays error message; sets `aria-invalid="true"`.
- Public API surface: Internal component (not re-exported publicly yet); keep props minimal & pure.

## Deliverables
- Code: `src/components/scale_section.rs`, updates to parent container wiring.
- Tests: `src/validation/scale_validation.rs` unit test; wasm `tests_wasm/scale_section_wasm.rs`.
- Docs: README size section update; CHANGELOG line; optional spec addition.

## Acceptance (Verifier Checklist)
- [ ] Preset select renders with label, helper hint, and selected value (data-testid: `scale-select`).
- [ ] Custom size input displays placeholder and commits on blur (data-testid: `scale-custom-input`).
- [ ] Out-of-range or non-numeric input sets `aria-invalid="true"` and shows error text (data-testid: `scale-error`).
- [ ] Valid custom size replaces preset sentinel and triggers exactly one render (history args log increments once).
- [ ] Focus + keyboard: Tab into select, ArrowDown changes selection, Enter commits; Tab to custom input, type value, Enter or blur commits.
- [ ] No duplicate render triggers on repeated blur with unchanged value.

## Tasks
- [ ] Implement validation `validate_scale(value: &str, min: u32, max: u32) -> Result<u32, ScaleValidationError>` in `scale_validation.rs`.
- [ ] Implement formatting `format_scale(value: u32) -> String` (compact, no trailing zeros beyond integer nature).
- [ ] Create `ScaleSection` component with structured semantic markup (section, header, groups, hints, error region).
- [ ] Wire props: preset_value, custom_value, on_preset_change, on_custom_commit.
- [ ] Add ARIA: `aria-describedby` linking select to helper; error region `role="status"` `aria-live="polite"`.
- [ ] Add testids: `scale-section`, `scale-select`, `scale-custom-input`, `scale-error`.
- [ ] Add CSS rules (panel section, groups, inputs, invalid state) reusing tokens.
- [ ] Integrate into parent (replace inline HTML) updating references in orchestrator.
- [ ] Update README & CHANGELOG.
- [ ] Add unit + wasm tests.
- [ ] Author outcome file.

## Tests
Unit:
- `validate_scale_basic` — valid numbers inside range accepted.
- `validate_scale_out_of_range` — out-of-range returns error.
- `validate_scale_non_numeric` — non-numeric rejected.
WASM:
- `scale_section_render_and_commit_wasm` — preset selection triggers render once.
- `scale_section_invalid_input_wasm` — invalid input sets aria-invalid and shows error (no render).
- `scale_section_custom_commit_wasm` — custom valid value commits and logs exactly one args entry.

## Edge Cases
- Empty string on blur: treated as invalid (error) or reverts to last valid — choose revert + error message; no render.
- Leading zeros ("00128"): parse to integer; format normalizes (display `128`).
- Large value near upper bound (5600 exact) — accepted; >5600 rejected.
- Re-entering same valid value doesn’t trigger new render.

## Quality Gates (Pre-Merge)
- Build: cargo check — PASS
- Tests: cargo test (unit + wasm) — PASS
- Lint: clippy — no new warnings
- Docs: README & CHANGELOG updated

## Risks & Mitigations
- Risk: Over-trigger renders on each keypress; mitigated by commit-only on blur/Enter.
- Risk: Inconsistent styling vs other panels; mitigated by using existing `panel-section` classes.
- Risk: Accessibility regression; mitigated by explicit aria links + live region for error.

## Rollback / Roll-forward
- Rollback: Remove `ScaleSection`, restore inline HTML.
- Roll-forward: Add advanced drawer (DPI/aspect) or persistence features after successful deployment.

## Docs Impact
- README.md — Add subsection: "Render Size Controls" describing presets + custom size.
- CHANGELOG.md — Unreleased entry summarizing the componentization and validation.

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests green
- [ ] Inline HTML replaced by component
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored
- [ ] No extraneous renders (verified via postbox log count)
