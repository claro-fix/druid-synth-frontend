108 — Color picker preview and trace pill colors
Status: in-progress
Milestone: R2
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: AGENTS.md → frontend; UI_STYLE_GUIDE.md; UI_TOKENS_CATALOG.md; color picker / traces UI
Depends on: none

Branch: 108-color-picker-preview-color
Task file: tasks/108-color-picker-preview-color.md
Outcome file (on completion): task-outcomes/108-color-picker-preview-color.md
Next:
- Fix `trace-row__stroke-control` inner color square so it reflects the stroke color.
- Run cargo check/test and update outcome file once the swatch is fixed.

## Purpose
Fix color preview feedback so the small chip and trace pills reflect the actual applied colors. Currently chips can appear stuck on a default cyan/blue and trace pills do not preview stroke/fill colors. We want the picker to surface the live value (no extra readout in the panel) and the pills to mirror stroke/fill for quick visual confirmation.

## Scope
- In-scope: ColorChip display logic; trace pill styling in LayerInspector tabs; docs for the change.
- Out-of-scope: New picker interactions, harmony logic, persistence changes, or broader palette UI redesign.

## Assumptions & constraints
- Deterministic rendering; no time-based values. Chip/pill colors derive strictly from state.
- Use design tokens; no new hard-coded hex beyond inline style values derived from state.
- Keep existing data-testids/ARIA unchanged.

## Invariants & contracts
- Determinism: chip/pill colors must reflect state passed via props; no hidden state.
- Performance: negligible; only small string/inline-style formatting.
- Error handling: graceful if color missing (fallback black as today for default seeds).
- Public API surface: none (internal components only).

## Deliverables
- Code: `src/components/color_chip.rs` (use shared hex helper only); `src/components/layer_inspector.rs` trace pill inline styles; any small helper reuse in `color_utils.rs` if needed.
- Tests: none added; manual verification only.
- Docs: update task outcome; no README changes expected.

## Acceptance (verifier checklist)
- [ ] Chip shows the current applied color (not stuck); uses shared hex converter.
- [ ] Trace pills render stroke border color from stroke_color and background from fill_color when fill is on; black background when fill is off.
- [ ] No regressions to data-testid/ARIA on chip, picker, pills.
- [ ] Design tokens respected (no hard-coded colors except derived hex from state).

## Tasks
- [x] Swap ColorChip to shared `color_utils::color_to_hex_rgba` (remove local helper) so swatch reflects current prop color.
- [ ] Audit state flow: ensure picker `on_change` updates propagate to chip props (trace + layer style); fix any missed wiring if found.
- [x] Style trace pills: inline `border-color` from stroke_color; `background-color` = fill_color when fill on, else black.
- [ ] Fix `trace-row__stroke-control` inner swatch to show the stroke color (currently not updating).
- [ ] Run cargo check (and cargo test if quick) for safety; manual UI verification of chip/pills.
- [ ] Write task-outcomes/108-color-picker-preview-color.md with summary/rationale.

## Tests
- Manual verification: chips update after picker apply/close; trace pills show correct stroke/fill preview across fill on/off.

## Edge cases
- Fill off → pill background must be black.
- Alpha present in fill_color → background should still reflect the hex (consider premult if used) but no crash.
- Empty strip/default colors → fall back to current defaults without panic.

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy warnings? yes/no (justify if any allow)

## Risks & mitigations
- Risk: Inline styles collide with theme classes → keep inline only for colors; leave spacing/shape to tokens/classes.
- Risk: Missed wiring leaves chip stale → trace audit paths and manual verification.

## Rollback / roll-forward
- Rollback: revert edits to color_chip.rs and layer_inspector.rs to restore prior visuals.
- Roll-forward: add automated UI test for chip/pill colors in a follow-up.

## Docs impact
- AGENTS unchanged; no README change expected; add outcome file.

## Definition of Done
- [ ] cargo check/test pass
- [ ] Chip/pill previews match applied colors
- [ ] Outcome file added
- [ ] Task “Next” cleared or updated
