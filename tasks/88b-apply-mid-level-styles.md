# 81 — Apply Playful Styles: Mid-Level Elements
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: PLAN.md → Design System Migration; IMPLEMENTATION.md → Styling Overhaul; AGENTS.md → Frontend
Depends on: 80-apply-high-level-styles

Branch: 81-apply-mid-level-styles
Task file: tasks/81-apply-mid-level-styles.md
Outcome file (on completion): task-outcomes/81-apply-mid-level-styles.md
Next:
- Refactor styles for cards, form groups, headers, and sections.
- Ensure consistent padding, margins, and alignment for mid-level elements.
- Add hover, focus, and active states for group elements where applicable.
- Remove redundant selectors and ensure all styles are modular.
- Add new utility classes for mid-level containers and group elements.

## Purpose
To enhance the design of mid-level elements in the PF Synth UI, ensuring they align with the playful, tactile, and inviting design ethos. This task focuses on containers, group elements, and sections that structure the interface, creating a cohesive and engaging user experience.

## Scope
- **In-scope**:
  - Refactoring styles for cards, form groups, headers, and sections.
  - Adding hover, focus, and active states for group elements.
  - Ensuring consistent padding, margins, and alignment.
  - Removing redundant or legacy selectors.
- **Out-of-scope**:
  - High-level foundational styles (e.g., grids, utilities).
  - Low-level interactive elements (e.g., buttons, toggles).

## Assumptions & constraints
- **Assumption**: High-level foundational styles are already implemented.
- **Constraint**: Changes must not introduce regressions or break existing functionality.

## Invariants & contracts
- **Determinism**: All styles must produce consistent visual outputs across supported browsers.
- **Performance budget**: CSS changes must not degrade rendering performance.
- **Error handling**: Ensure fallback styles for unsupported features.
- **Public API surface**: None.

## Deliverables
- **Code**: Updated styles in `style/components/`.
- **Tests**: Visual regression tests for mid-level elements.
- **Docs**: Updated `README.md` and `AGENTS.md` with new design guidelines.

## Acceptance (verifier checklist)
- [ ] Styles for cards, form groups, headers, and sections updated.
- [ ] Consistent padding, margins, and alignment applied to all mid-level elements.
- [ ] Hover, focus, and active states added for group elements.
- [ ] Redundant selectors removed; all styles modular and scoped.
- [ ] New utility classes for mid-level containers and group elements added.
- [ ] No new console errors or warnings in the browser.
- [ ] Visual regression tests pass for all mid-level elements.

## Tasks
### 1. Refactor Styles for Cards
- Open `style/components/cards.css`.
- Update the following:
  - **Padding and Margins**:
    - Ensure consistent padding inside `.card`, `.card-header`, and `.card-body`.
    - Add `--pfse-spacing-*` tokens for margins between cards.
  - **Hover and Focus States**:
    - Add hover effects to `.card` (e.g., subtle shadow or border change).
    - Ensure `.card-header` has a distinct focus state.
  - **Alignment**:
    - Ensure `.card` content aligns consistently with the grid system.
- Save and validate changes.

### 2. Refactor Styles for Form Groups
- Open `style/components/forms.css`.
- Update the following:
  - **Spacing**:
    - Add consistent spacing between form fields using `--pfse-spacing-*` tokens.
    - Ensure `.form-group` has adequate padding and margins.
  - **Alignment**:
    - Align labels and inputs consistently within `.form-group`.
  - **Hover and Focus States**:
    - Add hover and focus states to `.form-group` containers.
- Save and validate changes.

### 3. Refactor Styles for Headers
- Open `style/components/headers.css` (or create if missing).
- Update the following:
  - **Typography**:
    - Use `--pfse-font-size-h2` and `--pfse-font-size-h3` for headers.
    - Ensure headers have consistent line heights using `--pfse-line-height-*` tokens.
  - **Spacing**:
    - Add consistent margins above and below headers.
  - **Hover and Focus States**:
    - Add subtle hover effects to interactive headers.
- Save and validate changes.

### 4. Refactor Styles for Sections
- Open `style/components/sections.css` (or create if missing).
- Update the following:
  - **Padding and Margins**:
    - Ensure `.section` containers have consistent padding using `--pfse-spacing-*` tokens.
    - Add margins between `.section` containers.
  - **Borders and Backgrounds**:
    - Add subtle borders or background colors to `.section` containers.
  - **Alignment**:
    - Ensure `.section` content aligns consistently with the grid system.
- Save and validate changes.

### 5. Add New Utility Classes
- Open `style/utilities/` and create or update the following:
  - **Containers**:
    - `.container-card`, `.container-form-group`: Add utility classes for consistent container styles.
  - **Alignment**:
    - `.align-center`, `.align-left`, `.align-right`: Add alignment utilities for group elements.
  - **Spacing**:
    - `.spacing-sm`, `.spacing-md`, `.spacing-lg`: Add utilities for consistent spacing.
- Save and validate changes.

### 6. Remove Redundant Selectors
- Audit all CSS files for unused or legacy selectors.
- Remove `.args-empty` and `.previous-restore` if no longer in use.
- Save and verify no regressions.

### 7. Test and Validate
- Run visual regression tests for all mid-level elements.
- Verify no new console errors or warnings in the browser.
- Test in multiple browsers to ensure consistency.

## Tests
- **Unit**:
  - `cards.css` — verifies padding, margins, and hover states.
  - `forms.css` — ensures consistent alignment and spacing.
- **Integration/WASM (if UI/async)**:
  - `headers.css` — verifies typography and spacing.
  - `sections.css` — ensures alignment and background consistency.
- **Benches (optional, hot paths)**:
  - None.

## Edge cases
- **Case**: Browser does not support CSS variables → Fallback to static values.
- **Case**: High-contrast mode enabled → Ensure focus rings and contrast compliance.

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Examples (only when touched): cargo check --examples — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no (justify allows)

## Risks & mitigations
- **Risk**: Breaking existing styles → Mitigate by running visual regression tests.
- **Risk**: Performance degradation → Mitigate by optimizing spacing and alignment utilities.

## Rollback / roll‑forward
- **Rollback**: Revert changes to `cards.css`, `forms.css`, and `sections.css`.
- **Roll‑forward**: Apply small, safe follow-ups to address issues.

## Docs impact
- `README.md` — Update with new design guidelines.
- `AGENTS.md` — Add section on mid-level design system.
- `CHANGELOG.md` — Unreleased: “Mid-level CSS refactor for new design system.”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored