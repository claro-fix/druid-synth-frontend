# 83 — UI Component Creation and Updates
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: PLAN.md → Design System Migration; IMPLEMENTATION.md → Styling Overhaul; AGENTS.md → Frontend
Depends on: 82-apply-low-level-styles

Branch: 83-ui-component-creation
Task file: tasks/83-ui-component-creation.md
Outcome file (on completion): task-outcomes/83-ui-component-creation.md
Next:
- Create new utility components for icons, skeleton loaders, and spinners.
- Refactor existing components to align with design practices (e.g., `ToastMessage`, `Grid`).
- Standardize ARIA attributes and accessibility conventions.
- Introduce reusable layout components for grids and navigation.
- Ensure all components are themeable and modular.

## Purpose
To create and update UI components in alignment with the overall design practices, ensuring modularity, reusability, and adherence to the playful, tactile, and inviting design ethos. This task focuses on introducing new utility components, refactoring existing ones, and standardizing conventions for accessibility and theming.

## Scope
- **In-scope**:
  - Creating new utility components (e.g., `Icon`, `SkeletonLoader`, `LoadingSpinner`).
  - Refactoring existing components (e.g., `ToastMessage`, `Grid`).
  - Standardizing ARIA attributes and accessibility conventions.
  - Introducing reusable layout components (e.g., `Grid`, `FocusTrap`).
  - Ensuring all components are themeable and modular.
- **Out-of-scope**:
  - High-level foundational styles (e.g., grids, utilities).
  - Backend logic or API integrations.

## Assumptions & constraints
- **Assumption**: Design tokens and low-level styles are already implemented.
- **Constraint**: Changes must not introduce regressions or break existing functionality.

## Invariants & contracts
- **Determinism**: All components must produce consistent visual outputs across supported browsers.
- **Performance budget**: Components must not degrade rendering performance.
- **Error handling**: Ensure fallback styles and graceful degradation for unsupported features.
- **Public API surface**: Components must expose clear and minimal props.

## Deliverables
- **Code**: New and updated components in `src/components/`.
- **Tests**: Unit and integration tests for all components.
- **Docs**: Updated `README.md` and `AGENTS.md` with new component guidelines.

## Acceptance (verifier checklist)
- [ ] New utility components (`Icon`, `SkeletonLoader`, `LoadingSpinner`) created.
- [ ] Existing components (`ToastMessage`, `Grid`) refactored for modularity.
- [ ] ARIA attributes and accessibility conventions standardized.
- [ ] Reusable layout components (`Grid`, `FocusTrap`) introduced.
- [ ] All components are themeable and modular.
- [ ] No new console errors or warnings in the browser.
- [ ] Unit and integration tests pass for all components.

## Tasks
### 1. Create Utility Components
- **`Icon` Component**:
  - Centralize the rendering of icons.
  - Support props for `name`, `size`, and `color`.
  - Ensure accessibility with `aria-hidden` or `aria-label`.
- **`SkeletonLoader` Component**:
  - Replace inline skeleton loaders with a reusable component.
  - Support props for `count`, `class`, and `style`.
- **`LoadingSpinner` Component**:
  - Replace inline spinners with a reusable component.
  - Support props for `size`, `color`, and `animation`.

### 2. Refactor Existing Components
- **`ToastMessage` Component**:
  - Extract individual toast logic from `toast.rs`.
  - Support props for `id`, `message`, `variant`, and `onDismiss`.
- **`Grid` Component**:
  - Abstract grid layouts into a reusable component.
  - Support props for `columns`, `gap`, and `alignment`.

### 3. Standardize ARIA Attributes
- Create utility functions for ARIA attributes.
- Ensure consistent use of `role`, `aria-label`, and `aria-live`.
- Apply ARIA standards to all interactive components.

### 4. Introduce Reusable Layout Components
- **`FocusTrap` Component**:
  - Ensure focus remains within modals or overlays.
  - Support props for `active` and `onDeactivate`.
- **`LiveRegion` Component**:
  - Standardize ARIA live regions for dynamic content.
  - Support props for `role` and `aria-live`.

### 5. Ensure Themeability and Modularity
- Add theme props to all components.
- Ensure components adapt to light/dark themes dynamically.
- Modularize styles to avoid duplication.

### 6. Test and Validate
- Write unit tests for all new and updated components.
- Run integration tests to ensure compatibility.
- Verify no new console errors or warnings in the browser.
- Test in multiple browsers to ensure consistency.

## Tests
- **Unit**:
  - `Icon` — verifies rendering and accessibility.
  - `SkeletonLoader` — ensures correct count and styles.
  - `LoadingSpinner` — validates size, color, and animation.
- **Integration**:
  - `ToastMessage` — ensures dismiss logic and variant styles.
  - `Grid` — verifies layout and alignment.
- **Accessibility**:
  - ARIA attributes — ensures compliance with standards.

## Edge cases
- **Case**: Browser does not support CSS animations → Fallback to static styles.
- **Case**: High-contrast mode enabled → Ensure focus rings and contrast compliance.

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Examples (only when touched): cargo check --examples — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no (justify allows)

## Risks & mitigations
- **Risk**: Breaking existing components → Mitigate by running integration tests.
- **Risk**: Performance degradation → Mitigate by optimizing component rendering.

## Rollback / roll‑forward
- **Rollback**: Revert changes to `src/components/`.
- **Roll‑forward**: Apply small, safe follow-ups to address issues.

## Docs impact
- `README.md` — Update with new component guidelines.
- `AGENTS.md` — Add section on UI component creation and updates.
- `CHANGELOG.md` — Unreleased: “UI component creation and updates.”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored