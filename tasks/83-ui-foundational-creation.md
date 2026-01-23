# 83 — UI Foundational Creation and Utilities
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: PLAN.md → Design System Migration; IMPLEMENTATION.md → Styling Overhaul; AGENTS.md → Frontend
Depends on: 82-apply-low-level-styles

Branch: 83-ui-foundational-creation
Task file: tasks/83-ui-foundational-creation.md
Outcome file (on completion): task-outcomes/83-ui-foundational-creation.md
Next:
- Create foundational utility components for layout, accessibility, and theming.
- Introduce higher-level abstractions for grids, modals, and navigation.
- Standardize utility functions for ARIA attributes and dynamic class management.
- Ensure all utilities align with the design ethos and are reusable.

## Purpose
To establish foundational utilities and higher-level abstractions for the PF Synth UI, ensuring consistency, reusability, and alignment with the playful, tactile, and inviting design ethos. This task focuses on creating utility components, introducing layout abstractions, and standardizing conventions for accessibility and theming.

## Scope
- **In-scope**:
  - Creating foundational utility components (e.g., `FocusTrap`, `LiveRegion`, `ThemeProvider`).
  - Introducing higher-level abstractions for grids, modals, and navigation.
  - Standardizing utility functions for ARIA attributes and dynamic class management.
  - Ensuring all utilities align with the design ethos and are reusable.
- **Out-of-scope**:
  - Component-specific styles or logic.
  - Backend logic or API integrations.

## Assumptions & constraints
- **Assumption**: Design tokens and low-level styles are already implemented.
- **Constraint**: Changes must not introduce regressions or break existing functionality.

## Invariants & contracts
- **Determinism**: All utilities must produce consistent outputs across supported browsers.
- **Performance budget**: Utilities must not degrade rendering performance.
- **Error handling**: Ensure fallback mechanisms for unsupported features.
- **Public API surface**: Utilities must expose clear and minimal props.

## Deliverables
- **Code**: New foundational utilities in `src/components/` and `src/utils/`.
- **Tests**: Unit and integration tests for all utilities.
- **Docs**: Updated `README.md` and `AGENTS.md` with new utility guidelines.

## Acceptance (verifier checklist)
- [ ] Foundational utility components (`FocusTrap`, `LiveRegion`, `ThemeProvider`) created.
- [ ] Higher-level abstractions for grids, modals, and navigation introduced.
- [ ] Utility functions for ARIA attributes and dynamic class management standardized.
- [ ] All utilities align with the design ethos and are reusable.
- [ ] No new console errors or warnings in the browser.
- [ ] Unit and integration tests pass for all utilities.

## Tasks
### 1. Create Foundational Utility Components
- **`FocusTrap` Component**:
  - Ensure focus remains within modals or overlays.
  - Support props for `active` and `onDeactivate`.
- **`LiveRegion` Component**:
  - Standardize ARIA live regions for dynamic content.
  - Support props for `role` and `aria-live`.
- **`ThemeProvider` Component**:
  - Provide theme context for light/dark mode.
  - Support props for `theme` and dynamic updates.

### 2. Introduce Higher-Level Abstractions
- **`Grid` Component**:
  - Abstract grid layouts into a reusable component.
  - Support props for `columns`, `gap`, and `alignment`.
- **`Modal` Component**:
  - Standardize modal structure and behavior.
  - Support props for `isOpen`, `onClose`, and `title`.
- **`Navigation` Component**:
  - Provide a reusable navigation bar.
  - Support props for `items`, `activeItem`, and `onSelect`.

### 3. Standardize Utility Functions
- **ARIA Attributes**:
  - Create utility functions for `role`, `aria-label`, and `aria-live`.
  - Ensure consistent application across components.
- **Dynamic Class Management**:
  - Create a utility for managing dynamic class names.
  - Ensure compatibility with `classes!` macro.

### 4. Ensure Reusability and Alignment
- Add theme props to all utilities.
- Ensure utilities adapt to light/dark themes dynamically.
- Modularize styles to avoid duplication.

### 5. Test and Validate
- Write unit tests for all new utilities.
- Run integration tests to ensure compatibility.
- Verify no new console errors or warnings in the browser.
- Test in multiple browsers to ensure consistency.

## Tests
- **Unit**:
  - `FocusTrap` — verifies focus containment.
  - `LiveRegion` — ensures ARIA compliance.
  - `ThemeProvider` — validates theme context updates.
- **Integration**:
  - `Grid` — verifies layout and alignment.
  - `Modal` — ensures open/close behavior.
  - `Navigation` — validates item selection and active state.
- **Accessibility**:
  - ARIA attributes — ensures compliance with standards.

## Edge cases
- **Case**: Browser does not support CSS grid → Fallback to flexbox-based layouts.
- **Case**: High-contrast mode enabled → Ensure focus rings and contrast compliance.

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Examples (only when touched): cargo check --examples — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no (justify allows)

## Risks & mitigations
- **Risk**: Breaking existing utilities → Mitigate by running integration tests.
- **Risk**: Performance degradation → Mitigate by optimizing utility logic.

## Rollback / roll‑forward
- **Rollback**: Revert changes to `src/components/` and `src/utils/`.
- **Roll‑forward**: Apply small, safe follow-ups to address issues.

## Docs impact
- `README.md` — Update with new utility guidelines.
- `AGENTS.md` — Add section on foundational utility creation.
- `CHANGELOG.md` — Unreleased: “UI foundational utilities and abstractions.”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored