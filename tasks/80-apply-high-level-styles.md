# 80 — Apply Playful Styles: High-Level Foundation
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: PLAN.md → Design System Migration; IMPLEMENTATION.md → Styling Overhaul; AGENTS.md → Frontend
Depends on: none

Branch: 80-apply-high-level-styles
Task file: tasks/80-apply-high-level-styles.md
Outcome file (on completion): task-outcomes/80-apply-high-level-styles.md
Next:
- Refactor `design_tokens.css` to align with the new playful theme.
- Update `base.css` for foundational utilities and grid systems.
- Ensure responsive breakpoints and layout utilities are consistent.
- Remove redundant selectors and ensure all foundational styles are modular.
- Add new utility classes for responsive grids, spacing, and alignment.

## Purpose
To establish the high-level foundation for the PF Synth UI, ensuring a cohesive, playful, and inviting design system. This task focuses on global utilities, grid systems, and responsive layouts to provide a strong structural base for all components and views.

## Scope
- **In-scope**:
  - Refactoring `design_tokens.css` to align with the new theme.
  - Updating global styles in `base.css` for foundational utilities.
  - Enhancing grid systems and responsive breakpoints.
  - Adding new utility classes for spacing, alignment, and layout.
  - Removing redundant or legacy selectors.
- **Out-of-scope**:
  - Component-specific styles (e.g., buttons, cards, panels).
  - Animations, transitions, or accessibility-specific styles.

## Assumptions & constraints
- **Assumption**: All design tokens are centralized in `design_tokens.css`.
- **Constraint**: Changes must not introduce regressions or break existing functionality.

## Invariants & contracts
- **Determinism**: All styles must produce consistent visual outputs across supported browsers.
- **Performance budget**: CSS changes must not degrade rendering performance.
- **Error handling**: Ensure fallback styles for unsupported features.
- **Public API surface**: None.

## Deliverables
- **Code**: Updated styles in `style/` and `style/utilities/`.
- **Tests**: Visual regression tests for grid systems and layouts.
- **Docs**: Updated `README.md` and `AGENTS.md` with new design guidelines.

## Acceptance (verifier checklist)
- [ ] All design tokens updated to align with the new theme.
- [ ] Global styles in `base.css` refactored for consistency.
- [ ] Grid systems and responsive breakpoints enhanced.
- [ ] Redundant selectors removed; all foundational styles modular and scoped.
- [ ] New utility classes for spacing, alignment, and layout added.
- [ ] No new console errors or warnings in the browser.
- [ ] Visual regression tests pass for all grid systems and layouts.

## Tasks
### 1. Refactor `design_tokens.css`
- Open `style/design_tokens.css`.
- Update the following tokens:
  - **Colors**:
    - Replace `--pfse-bg` with a richer, more inviting background color.
    - Update `--pfse-accent-primary` to a vibrant, playful accent color.
    - Ensure `--pfse-text-high` and `--pfse-text-muted` have sufficient contrast.
  - **Spacing**:
    - Standardize spacing tokens (e.g., `--pfse-spacing-1`, `--pfse-spacing-2`) to create a consistent rhythm.
  - **Typography**:
    - Refine font sizes (e.g., `--pfse-font-size-body`, `--pfse-font-size-h3`) to improve readability.
    - Ensure line heights (e.g., `--pfse-line-height-body`) feel open and inviting.
  - **Borders**:
    - Add `--pfse-border-radius-playful` for rounded corners.
- Save and verify that all tokens are used consistently across the codebase.

### 2. Update `base.css`
- Open `style/base.css`.
- Refactor utility classes:
  - `.theme-dark`, `.theme-light`: Ensure these classes apply the updated design tokens.
  - `.position-relative`, `.lh-relaxed`: Verify these utilities align with the new design ethos.
- Add new utility classes:
  - `.grid-container`: Define a responsive grid container with flexible columns.
  - `.grid-item`: Add utility classes for grid alignment and spacing.
  - `.flex-center`, `.flex-space-between`: Create reusable flexbox utilities for alignment.
  - `.responsive-padding`, `.responsive-margin`: Add utilities for adaptive spacing.
- Remove unused selectors:
  - `.previous-restore`: Confirm it is no longer in use and delete.
- Save and test changes in the browser.

### 3. Enhance Grid Systems and Responsive Breakpoints
- Open `style/utilities/grid.css` (or create if missing).
- Define a responsive grid system:
  - Add breakpoints for small, medium, and large screens.
  - Ensure grids adapt seamlessly across breakpoints.
- Add utility classes for grid alignment:
  - `.grid-start`, `.grid-center`, `.grid-end`: Align items within the grid.
  - `.grid-gap-sm`, `.grid-gap-md`, `.grid-gap-lg`: Define consistent grid gaps.
- Save and validate changes.

### 4. Remove Redundant Selectors
- Audit all CSS files for unused or legacy selectors.
- Remove `.args-empty` and `.previous-restore` if no longer in use.
- Save and verify no regressions.

### 5. Test and Validate
- Run visual regression tests for grid systems and layouts.
- Verify no new console errors or warnings in the browser.
- Test in multiple browsers to ensure consistency.

## Tests
- **Unit**:
  - `design_tokens.css` — verifies all tokens are updated and valid.
  - `base.css` — ensures utility classes align with the new theme.
- **Integration/WASM (if UI/async)**:
  - `grid.css` — verifies responsive grid systems and alignment utilities.
- **Benches (optional, hot paths)**:
  - None.

## Edge cases
- **Case**: Browser does not support CSS grid → Fallback to flexbox-based layouts.
- **Case**: High-contrast mode enabled → Ensure focus rings and contrast compliance.

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Examples (only when touched): cargo check --examples — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no (justify allows)

## Risks & mitigations
- **Risk**: Breaking existing layouts → Mitigate by running visual regression tests.
- **Risk**: Performance degradation → Mitigate by optimizing grid and flexbox utilities.

## Rollback / roll‑forward
- **Rollback**: Revert changes to `design_tokens.css` and `base.css`.
- **Roll‑forward**: Apply small, safe follow-ups to address issues.

## Docs impact
- `README.md` — Update with new design guidelines.
- `AGENTS.md` — Add section on the new design system.
- `CHANGELOG.md` — Unreleased: “High-level CSS refactor for new design system.”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored