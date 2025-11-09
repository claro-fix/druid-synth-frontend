# 19 — Accessibility & keyboard navigation
Status: planned
Milestone: R1 (a11y & interaction parity)
Owner: single-agent
Related: Frontend spec → Interaction Principles; Accessibility & Performance
Depends on: virtualization (Task 17), filters/mode (Task 16), undo (Task 15)

## Purpose
Deliver keyboard-complete editing and compliant ARIA roles with clear focus visuals and polite status announcements.

## Scope
- Grid roles: role=grid; cells role=button (binary) or role=spinbutton (counts); aria-valuenow/valuetext.
- Keyboard: arrows move focus; Enter begin edit; Space toggle; Home/End to row ends; PgUp/PgDn page scroll; Ctrl/Cmd+A select visible; Esc clear selection.
- Viewport: `+`/`-`/`0` and double-click (fit); announce zoom change in aria-live=polite region when fit toggles or snap jump occurs.
- Render status: aria-live=polite announcements “Rendering…” and “Render complete (X ms)”.
- Focus preservation through virtualization and filter changes.

## Deliverables
- ARIA attributes and keyboard handlers wired.
- a11y smoke tests and manual audit notes.

## Acceptance
- All controls reachable via keyboard; focus ring clearly visible; screen readers report cell state/value.
- Zoom and fit operations are keyboard accessible and announced where appropriate.
- No WCAG AA contrast regressions (keep current theme variables).

## Tasks
- [ ] Add ARIA attributes to grid cells depending on mode.
- [ ] Implement keyboard handlers per spec.
- [ ] Add aria-live regions for render status & zoom announcements (polite).
- [ ] Tests for keyboard flows and aria attributes presence.

## Tests
- [ ] Wasm: keyboard navigation across a few cells including virtualization window boundaries.
- [ ] Wasm: aria attributes snapshot tests (role, valuetext).

## Edge Cases
- Mixed selection & filter change mid-navigation; ensure focus anchored.

## Docs impact
- README: accessibility section.
- CHANGELOG: Unreleased.

## Quality gates
- Build/tests PASS.
