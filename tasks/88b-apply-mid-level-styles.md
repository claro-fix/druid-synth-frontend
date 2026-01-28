
# 88B — Apply Playful Styles: Molecules (Mid-Level)
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: PLAN.md → Design System Migration; IMPLEMENTATION.md → Styling Overhaul; AGENTS.md → Frontend
Depends on: 80-apply-high-level-styles

Branch: 88b-apply-mid-level-styles
Task file: tasks/88b-apply-mid-level-styles.md
Outcome file (on completion): task-outcomes/88b-apply-mid-level-styles.md
Next:
- Refactor styles for all canonical molecules as defined in [Ideal Web Molecules (RFC)](../docs/ux/ideal_molecule_elements.md).
- Ensure consistent padding, margins, and alignment for all molecule patterns.
- Add hover, focus, and active states for group elements where applicable.
- Remove redundant selectors and ensure all styles are modular.
- Add new utility classes for molecule containers and group elements.

## Purpose
To enhance the design of all mid-level (molecule) elements in the PF Synth UI, ensuring they align with the playful, tactile, and inviting design ethos. This task covers every molecule enumerated in the canonical [Ideal Web Molecules (RFC)](../docs/ux/ideal_molecule_elements.md), with explicit mapping to selectors and patterns to be styled or refactored.


## Scope
- **In-scope**:
  - Refactoring styles for all molecules listed below.
  - Adding hover, focus, and active states for molecule group elements.
  - Ensuring consistent padding, margins, and alignment for all molecules.
  - Removing redundant or legacy selectors.
- **Out-of-scope**:
  - High-level foundational styles (e.g., grids, utilities).
  - Low-level interactive elements (e.g., atoms: buttons, toggles, etc.).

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


## Molecule Enumeration & Mapping

This task covers the following molecules (see [Ideal Web Molecules (RFC)](../docs/ux/ideal_molecule_elements.md)):

1. **Labeled Input** — Style `.form-row`, `.labeled-input`, and ensure label/input alignment and spacing.
2. **Button Group** — Style `.button-group`, `.btn-group`, and ensure grouped button spacing and focus states.
3. **Input with Icon** — Style `.input-icon`, `.input-with-icon`, and ensure icon alignment and input focus.
4. **Form Row** — Style `.form-row`, `.form-group`, and ensure error/help text is styled and accessible.
5. **Card** — Style `.card`, `.card-header`, `.card-body`, and ensure padding, margin, and hover/focus states.
6. **List Item** — Style `.list-item`, `.menu-item`, and ensure icon, checkbox, and button alignment.
7. **Avatar with Status** — Style `.avatar-status`, `.avatar`, `.status-dot` for alignment and color.
8. **Modal Header** — Style `.modal-header`, `.modal-title`, and ensure close button accessibility.
9. **Progress Bar with Label** — Style `.progress-group`, `.progress`, and ensure label alignment and color.
10. **Toggle Row** — Style `.toggle-row`, `.toggle`, and ensure label/toggle alignment and spacing.
11. **Alert/Message** — Style `.alert`, `.message`, and ensure icon, text, and button layout.
12. **Tooltip** — Style `.tooltip`, `.has-tooltip`, and ensure correct positioning and contrast.
13. **Badge** — Style `.badge`, `.status-badge`, and ensure color, size, and contrast.

For each molecule:
- Enumerate all selectors and classes in use.
- Refactor markup and CSS to match the canonical molecule definition.
- Validate accessibility and responsive behavior.

---

## References
- [Ideal Web Molecules (RFC)](../docs/ux/ideal_molecule_elements.md)
- [Ideal Atomic Elements (RFC)](../docs/ux/ideal_atomic_elements.md)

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