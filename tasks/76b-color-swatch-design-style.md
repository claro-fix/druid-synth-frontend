# 76b-color-swatch-design-style — Color Swatch Visual Pass
Status: planned
Milestone: R0
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Branch: 76b-color-swatch-design-style
Task file: tasks/76b-color-swatch-design-style.md
Outcome file (on completion): task-outcomes/76b-color-swatch-design-style.md
Next: 
- Deliver high-fidelity CSS/visual spec for ColorChip, ColorPicker (OKLCH), Swatch view, ColorStrip, and Receive modal stub, mapped to UI Layout Spec and UI Style Guide tokens.
- Provide schematic/wireframes (fig/spec links acceptable) with spacing, states (default/hover/focus/active/disabled), typography, and motion guidelines; note responsive breakpoints.
- Enumerate design tokens used (spacing, radius, border, shadows, surfaces, text, control heights) and any new tokens needed; document in UI_STYLE_GUIDE.md addendum.
- Define data-testids/ARIA-visible affordances that must remain unobscured by styling (focus rings, contrast ratios), plus dark/light parity if applicable.

## Purpose
Create a dedicated design + CSS refinement pass so the new color selection surfaces (chip, picker, swatch palette, color strip, receive modal stub) visually align with the app’s design system and feel production-ready. Output should give UI/UX designers and front-end devs a clear schematic and token-level rules to implement the polish.

## Scope
- In-scope: Styling and layout of ColorChip actions, ColorPicker (OKLCH sliders/fields, badges, actions), Swatch view grid/cards, ColorStrip, Receive modal stub; hover/focus/active states; responsive layout; spacing/typography/shadows.
- Adjacent elements: action bar badges, captions, inline error text, harmony dropdown, strip remove buttons.
- Out-of-scope: New color logic, persistence changes, new harmony models, canvas rendering changes.

## Assumptions & constraints
- Uses existing design token system; new tokens allowed only if documented and reused (no hard-coded colors).
- No JS behavior changes; visual/semantic only. Keep current data-testids and ARIA visible and unobstructed.
- Deterministic visuals (no time-based animations); respect prefers-reduced-motion.

## Invariants & contracts
- Determinism: Animations (if any) must be duration-based only; no randomness.
- Performance: CSS only; avoid heavy filters or large shadows on every frame.
- A11y: Focus rings must remain visible at 3:1 contrast; text meets WCAG AA on chosen surfaces; hover ≠ focus.
- State: No DOM structure changes that would break data-testids or keyboard order.

## Deliverables
- Code: `style/components/color_picker.css`, `style/components/color_strip.css`, `style/components/color_chip.css` (if new), shared utilities as needed.
- Docs: `docs/UI_STYLE_GUIDE.md` and/or `docs/UI_LAYOUT_SPEC.md` addendum describing the schematic (spacing, tokens, states, motion), plus snapshot of token usage.
- Optional assets: lightweight fig/spec link noted in task file.

## Acceptance (verifier checklist)
- [ ] Picker, swatch view, strip, chip, receive modal share a cohesive visual system (tokens for spacing/radius/borders/surfaces/text/shadow); no hard-coded hexes.
- [ ] Focus, hover, active, disabled states defined and visible; focus ring meets 3:1 contrast on all surfaces; errors legible next to inputs.
- [ ] Responsive: picker grid and swatch grid adapt (single column < 720px; balanced gutters); strip stays anchored bottom with consistent padding.
- [ ] A11y: data-testids unchanged; focus order unaffected; aria-describedby/error text unobscured.
- [ ] prefers-reduced-motion honored; any transitions are optional and lightweight.

## Tasks
- [ ] Draft visual schematic/wireframes for chip, picker, swatch view, strip, receive modal (desktop + narrow width), annotated with tokens.
- [ ] Specify typography (sizes/weights/line-height) and spacing scales for captions, badges, inputs, buttons, errors.
- [ ] Define state styles (default/hover/active/focus/disabled/error) for swatches, strip items, buttons, inputs, dropdown, badges.
- [ ] Implement CSS updates in component stylesheets using tokens; add shared utilities if needed.
- [ ] Update UI style/layout docs with schematic, token mapping, and motion guidance; note any new tokens added.
- [ ] Validate a11y/contrast, responsive layouts, and ensure testids/ARIA remain visible.

## Tests
- Manual/visual: verify focus rings, hover/active states, error text legibility, responsive layout for picker/swatch/strip.
- Automated (optional): snapshot/visual diff if available; otherwise rely on manual checklist.

## Edge cases
- Long hex/error text wraps gracefully without shifting layout.
- Strip at capacity still maintains even spacing; remove buttons remain clickable.
- High-contrast mode: focus/outline visible on dark/light surfaces.

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no (justify allows)

## Risks & mitigations
- Risk: Hard-coded colors break themes → Mitigate by using tokens and documenting any new tokens.
- Risk: Focus styles regress → Mitigate by explicit focus-visible styles per control with contrast check.
- Risk: Layout shifts with error text → Mitigate with reserved space/line-height and max-width rules.

## Rollback / roll-forward
- Rollback: revert CSS changes in component stylesheets; restore previous token usage.
- Roll-forward: adjust token mappings or spacing if QA finds density/contrast issues.

## Docs impact
- UI_STYLE_GUIDE.md — add schematic/state styles and token mapping.
- UI_LAYOUT_SPEC.md — note placement/padding for strip/picker/swatch; responsive breakpoints.
- CHANGELOG.md — Unreleased: “Refined color picker/swatch/strip styling with tokenized states.”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Visual schematic delivered and reflected in CSS
- [ ] Docs updated with tokens/states/responsiveness
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or follow-ups filed
