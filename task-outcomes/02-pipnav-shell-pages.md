# Outcome: 02 — PipNav Shell Pages

Date: 2025-11-08
Branch: 02-pipnav-shell-pages
Status: complete

## Summary
Implemented `PipNav` with three primary navigation pips (Gallery, Easel, Info) and wired it into the SplitLayout shell. The active pip toggles page content in the left column header area. Added basic accessibility roles (tablist/tabs) and ARIA attributes for selection state.

## Changes
- `src/components/pip_nav.rs`: new component with three buttons; active state class `pip--active`.
- `src/components/split_layout.rs`: integrated `PipNav` in header; renders page bodies based on selection.
- `src/pages/{gallery,easel,info}.rs`: placeholder pages for each section.
- `index.html`/styles: pip styles provided by `style/components.css`.
- Tests:
  - `tests/pip_nav.rs`: verifies active state toggle and click behavior.
  - `tests/design_tokens.rs` integration now queries a real pip element for computed styles (via injected CSS in wasm harness).

## Rationale
Provide a stable navigation scaffold to switch between top-level editor areas before diving into deeper panel features. Keeping a simple active class with aria-selected supports both design tokens application and a11y.

## Acceptance Met
- Clicking pips toggles active state and displayed page.
- Roles/attributes present: role=tablist and role=tab with aria-selected.
- Build/tests pass; wasm interactive checks find pip elements reliably after async mount wait.

## Files Touched
- `src/components/pip_nav.rs`, `src/components/split_layout.rs`, `src/pages/{gallery,easel,info}.rs`
- `tests/pip_nav.rs`, `tests/design_tokens.rs`
- `style/components.css` (pip styles)

## Notes & Next
- Future tasks will add keyboard navigation between tabs and focus management.
- More detailed page content lands in subsequent tasks (headers, controls, grids).
