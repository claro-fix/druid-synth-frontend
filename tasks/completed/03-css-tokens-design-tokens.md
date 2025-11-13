# 03 — CSS design tokens
Status: planned
Milestone: R0 (foundation)
Owner: single-agent
Related: PLAN.md → Styling Strategy & CSS Inventory; IMPLEMENTATION.md → 03
Depends on: (independent; can land after 01/02)

## Purpose
Introduce deterministic theming primitives via CSS custom properties for dark/light modes to unblock component styling in later branches.

## Scope
- Create `style/design_tokens.css` with root + `.theme-dark` / `.theme-light` blocks.
- Define core tokens: color palette, spacing scale, radii, font stacks, z-index layers, focus ring.
- Link file in `index.html`.

## Deliverables
- `style/design_tokens.css`
- Updated `index.html` `<link>` reference

## Acceptance
- File loads without console errors; tokens visible in DevTools.
- No visual regressions (existing styles continue to apply).

## Tasks
- [ ] Author token file with `--pfse-color-bg`, `--pfse-color-fg`, `--pfse-color-accent`, contrast pairs, spacing (`--pfse-space-1..6`).
- [ ] Add focus ring tokens and motion reduce token.
- [ ] Include font family stacks (`--pfse-font-sans`, `--pfse-font-mono`).
- [ ] Add dark/light overrides for background + accent variants.
- [ ] Link stylesheet in `index.html` before existing `style.css`.
- [ ] Add TODO comments for future tokens (border, elevation).

## Tests
- [ ] Manual: Inspect `document.documentElement.style` computed values.
- [ ] Optional unit (WASM): parse a known token via JS interop (future).

## Dependencies
- None strictly; UI scaffold helps verify.

## Rollback
- Remove file and link tag; revert any token references.

## Notes
- Keep names stable; later branches rely on these tokens.

## Docs impact
- README.md
	- Add short section "Design Tokens" referencing `style/design_tokens.css` and dark/light strategy.
- PLAN.md
	- Ensure Styling Strategy appendix lists the final token names added (sync if any drift from plan names).
- AGENTS.md
	- Optional: Mention tokens file as the source of truth for theming (encourage additions via tasks).
- CHANGELOG.md
	- Unreleased: "Introduced design_tokens.css with foundational dark/light theme variables." 
