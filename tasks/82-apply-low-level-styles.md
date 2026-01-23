# 82 — Apply Playful Styles: Low-Level Elements
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: PLAN.md → Design System Migration; IMPLEMENTATION.md → Styling Overhaul; AGENTS.md → Frontend
Depends on: 81-apply-mid-level-styles

Branch: 82-apply-low-level-styles
Task file: tasks/82-apply-low-level-styles.md
Outcome file (on completion): task-outcomes/82-apply-low-level-styles.md
Next:
- Refactor styles for buttons, toggles, sliders, and inputs.
- Ensure consistent hover, focus, and active states for all interactive elements.
- Add animations and transitions to enhance tactile feedback.
- Remove redundant selectors and ensure all styles are modular.
- Add new utility classes for low-level interactive elements.

## Purpose
To refine the design of low-level interactive elements in the PF Synth UI, ensuring they align with the playful, tactile, and inviting design ethos. This task focuses on buttons, toggles, sliders, and inputs, creating a cohesive and engaging user experience through detailed interactions.

## Scope
- **In-scope**:
  - Refactoring styles for buttons, toggles, sliders, and inputs.
  - Adding hover, focus, and active states for interactive elements.
  - Adding animations and transitions for tactile feedback.
  - Removing redundant or legacy selectors.
- **Out-of-scope**:
  - High-level foundational styles (e.g., grids, utilities).
  - Mid-level container elements (e.g., cards, sections).

## Assumptions & constraints
- **Assumption**: High-level and mid-level styles are already implemented.
- **Constraint**: Changes must not introduce regressions or break existing functionality.

## Invariants & contracts
- **Determinism**: All styles must produce consistent visual outputs across supported browsers.
- **Performance budget**: CSS changes must not degrade rendering performance.
- **Error handling**: Ensure fallback styles for unsupported features.
- **Public API surface**: None.

## Deliverables
- **Code**: Updated styles in `style/components/`.
- **Tests**: Visual regression tests for low-level elements.
- **Docs**: Updated `README.md` and `AGENTS.md` with new design guidelines.

## Acceptance (verifier checklist)
- [ ] Styles for buttons, toggles, sliders, and inputs updated.
- [ ] Consistent hover, focus, and active states applied to all interactive elements.
- [ ] Animations and transitions added for tactile feedback.
- [ ] Redundant selectors removed; all styles modular and scoped.
- [ ] New utility classes for low-level interactive elements added.
- [ ] No new console errors or warnings in the browser.
- [ ] Visual regression tests pass for all low-level elements.

## Tasks
### 1. Refactor Styles for Buttons
- Open `style/components/buttons.css`.
- Update the following:
  - **Hover, Focus, and Active States**:
    - Add hover effects to `.btn` (e.g., subtle shadow or background change).
    - Ensure `.btn--primary` has distinct focus and active states.
  - **Padding and Alignment**:
    - Use `--pfse-spacing-*` tokens for consistent padding.
    - Align button text and icons consistently.
  - **Disabled State**:
    - Ensure `.btn--disabled` has clear visual feedback.
- Save and validate changes.

### 2. Refactor Styles for Toggles
- Open `style/components/toggles.css` (or create if missing).
- Update the following:
  - **Hover, Focus, and Active States**:
    - Add hover effects to `.toggle` (e.g., subtle color or border change).
    - Ensure `.toggle--active` has distinct focus and active states.
  - **Transitions**:
    - Add smooth transitions for state changes.
  - **Alignment**:
    - Ensure `.toggle` aligns consistently within its container.
- Save and validate changes.

### 3. Refactor Styles for Sliders
- Open `style/components/sliders.css` (or create if missing).
- Update the following:
  - **Hover, Focus, and Active States**:
    - Add hover effects to `.slider-thumb` (e.g., subtle enlargement or color change).
    - Ensure `.slider-track` has distinct focus and active states.
  - **Transitions**:
    - Add smooth transitions for thumb movements.
  - **Alignment**:
    - Ensure `.slider` aligns consistently within its container.
- Save and validate changes.

### 4. Refactor Styles for Inputs
- Open `style/components/inputs.css` (or create if missing).
- Update the following:
  - **Hover, Focus, and Active States**:
    - Add hover effects to `.input` (e.g., subtle border or background change).
    - Ensure `.input--focused` has distinct focus and active states.
  - **Padding and Alignment**:
    - Use `--pfse-spacing-*` tokens for consistent padding.
    - Align input text and labels consistently.
  - **Validation States**:
    - Add styles for `.input--valid` and `.input--invalid`.
- Save and validate changes.

### 5. Add Animations and Transitions
- Open `style/utilities/animations.css` (or create if missing).
- Add the following:
  - **Buttons**:
    - `.btn-hover-bounce`: Add a subtle bounce effect on hover.
    - `.btn-press-scale`: Add a scale-down effect on press.
  - **Toggles**:
    - `.toggle-slide`: Add a sliding animation for state changes.
  - **Sliders**:
    - `.slider-thumb-bounce`: Add a bounce effect for thumb movements.
  - **Inputs**:
    - `.input-focus-glow`: Add a glowing effect on focus.
- Save and validate changes.

### 6. Remove Redundant Selectors
- Audit all CSS files for unused or legacy selectors.
- Remove `.args-empty` and `.previous-restore` if no longer in use.
- Save and verify no regressions.

### 7. Test and Validate
- Run visual regression tests for all low-level elements.
- Verify no new console errors or warnings in the browser.
- Test in multiple browsers to ensure consistency.

## Tests
- **Unit**:
  - `buttons.css` — verifies hover, focus, and active states.
  - `toggles.css` — ensures transitions and alignment.
- **Integration/WASM (if UI/async)**:
  - `sliders.css` — verifies thumb movements and transitions.
  - `inputs.css` — ensures validation and focus states.
- **Benches (optional, hot paths)**:
  - None.

## Edge cases
- **Case**: Browser does not support CSS animations → Fallback to static styles.
- **Case**: High-contrast mode enabled → Ensure focus rings and contrast compliance.

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Examples (only when touched): cargo check --examples — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no (justify allows)

## Risks & mitigations
- **Risk**: Breaking existing styles → Mitigate by running visual regression tests.
- **Risk**: Performance degradation → Mitigate by optimizing animations and transitions.

## Rollback / roll‑forward
- **Rollback**: Revert changes to `buttons.css`, `toggles.css`, `sliders.css`, and `inputs.css`.
- **Roll‑forward**: Apply small, safe follow-ups to address issues.

## Docs impact
- `README.md` — Update with new design guidelines.
- `AGENTS.md` — Add section on low-level design system.
- `CHANGELOG.md` — Unreleased: “Low-level CSS refactor for new design system.”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored