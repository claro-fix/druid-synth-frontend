
# PF Synth Design System RFC

## Purpose
This RFC defines the principles, structure, and standards for the PF Synth Preset Editor UI. It is the authoritative reference for all contributors—backend, frontend, and agentic—ensuring the UI is accessible, maintainable, and beautiful.

---

## Table of Contents
1. [Vision & Principles](#vision--principles)
2. [Taxonomy: Atoms, Molecules, Organisms, Utilities](#taxonomy-atoms-molecules-organisms-utilities)
3. [Component Standards](#component-standards)
4. [Migration & Adoption](#migration--adoption)
5. [Acceptance & Quality Gates](#acceptance--quality-gates)
6. [Change Management](#change-management)
7. [FAQ](#faq)

---

## 1. Vision & Principles
- **Accessibility:** All UI must be usable by everyone, with semantic HTML, ARIA, and contrast compliance.
- **Determinism:** UI output is consistent and predictable across browsers and devices.
- **Modularity:** Components are atomic, composable, and reusable.
- **Playfulness:** The design is inviting, tactile, and visually engaging.
- **Traceability:** All changes are mapped, reviewed, and reversible.

---

## 2. Taxonomy: Atoms, Molecules, Organisms, Utilities

### Atoms
- The smallest, indivisible UI elements (e.g., Button, Input, Label, Icon, Text, Checkbox, Radio, Switch, Image, Progress, Divider).
- Each atom is mapped to a single, semantically correct HTML element and is fully accessible.
- See: `docs/ux/ideal_atomic_elements.md` for the canonical list and definitions.

### Molecules
- Combinations of atoms forming functional, reusable interface patterns (e.g., Labeled Input, Button Group, Card, List Item, Modal Header, Progress Bar with Label, Alert, Tooltip, Badge).
- Molecules are context-agnostic and accessible by default.
- See: `docs/ux/ideal_web_molecules.md` for the canonical list and definitions.

### Organisms
- Complex, self-contained UI sections composed of molecules and atoms (e.g., Navigation Bar, Modal Dialog, Form, Data Table, Sidebar, Toolbar).
- Organisms define the structure and flow of major UI regions.
- Organisms must be accessible, themeable, and modular.

### Utilities
- Reusable helpers for ARIA attributes, class management, context providers, and theming.
- Utilities are not rendered UI but support accessibility, styling, and state management.

---

## 3. Component Standards

- **Structure:**
	- Atoms: Minimal, single-purpose, accessible, themeable.
	- Molecules: Composed of atoms, context-agnostic, accessible.
	- Organisms: Composed of molecules/atoms, define major UI regions, accessible and modular.
	- Utilities: Pure helpers, no side effects, reusable across the codebase.
- **Props & API:**
	- Minimal, clear, and documented.
	- All components must support theming and accessibility props.
- **Testing:**
	- Unit tests for all components/utilities.
	- Integration tests for composed elements.
- **Docs:**
	- Each component and utility must be documented in adjacent Markdown or module-level docs.
- **Accessibility:**
	- All interactive elements must be keyboard accessible and screen-reader friendly.
	- Use ARIA roles and attributes only when native semantics are insufficient.

---

## 4. Migration & Adoption

- All existing UI must be mapped to atoms, molecules, or organisms.
- For each atom/molecule/organism, enumerate all code touch points (files, components, lines) to be updated.
- For each, specify the exact tags, selectors, and attributes to be revised to match the ideal form.
- Revise markup and attributes to match the canonical definitions.
- Validate accessibility and semantic correctness after each change.
- Out of scope: Creating new features or behaviors not present in the current app.

---

## 5. Acceptance & Quality Gates
- **Build:** `cargo check` must pass.
- **Tests:** All unit/integration tests must pass; visual regression tests for styles/layouts.
- **Lint:** No new clippy warnings unless justified.
- **Docs:** `README.md`, `AGENTS.md`, and CHANGELOG must be updated.
- **Performance:** No regressions in rendering or interaction.
- **Accessibility:** No new accessibility violations; contrast and ARIA compliance.

---

## 6. Change Management
- **Rollback:** Revert to previous stable state if regressions are found.
- **Roll-forward:** Apply small, safe follow-ups to address issues.
- **Traceability:** All changes must be mapped to atoms, molecules, organisms, or utilities and documented in outcome files.
- **Definition of Done:**
	- Quality gates pass
	- Tests green
	- Docs/CHANGELOG updated
	- Outcome file authored
	- Task “Next” cleared or converted to follow-up

---

## 7. FAQ

**Q: Can I add a new atom, molecule, or organism?**
A: Yes, but only via RFC or PR, with full documentation and accessibility review.

**Q: How do I migrate an existing component?**
A: Map it to the closest atom, molecule, or organism, and update markup/attributes as specified in the canonical docs.

**Q: What if I need a variant?**
A: Use the closest matching atom, molecule, or organism and extend with classes or props. Do not create new ones for style-only differences.

**Q: Who reviews changes?**
A: All contributors are encouraged to review, but maintainers/owners must approve before merge.

---

This RFC is a living document. All contributors are encouraged to propose improvements to keep our design system robust, accessible, and easy to use.
