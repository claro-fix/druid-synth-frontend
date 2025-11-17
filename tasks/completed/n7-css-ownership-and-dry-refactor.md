# Task: CSS Ownership and DRY Refactor (n7)

Status: open
Branch: n7-css-ownership-and-dry-refactor
Owner: claro-fix; authored by agentic-llm

## Context / Problem Statement
We observed duplicated and overlapping CSS selectors across multiple stylesheets (e.g., `.panel`, `.toolbar`, `.stack-col`, `.row`, `.column`, `.gap-*`, `.sr-only`). These were declared in both `base.css` and `components.css`, and some were repeated inside `components.css` itself. Dual declarations merge under cascade and can conflict subtly, making long‑term maintenance risky.

This violates the UI docs’ spirit (token‑first, deterministic visuals) and increases the chance of regressions, especially around scroll behavior and accessible utilities.

## Goals (Acceptance Criteria)
- Single owner per selector:
  - `.panel`, `.toolbar`, `.stack-col` declared once in `style/components.css` (component layer).
  - `.sr-only` declared once (no `!important`).
  - `.row`, `.column`, `.gap-*` appear once as utilities; gaps are added explicitly via utility classes.
- Base stylesheet has zero component selectors (reset/roots/helpers only).
- SplitLayout scroll contract remains intact: left scrollable, right regions scroll independently (min-height: 0 + minmax(0,1fr)).
- No use of inline styles.
- Build passes and UI appears unchanged functionally (visual parity, improved determinism).

## Non-Goals
- Component visual redesigns.
- Introducing a bundler/PreCSS step.
- Moving to CSS modules (future option).

## Rationale
- Determinism: One definition per selector avoids accidental overrides by load order.
- Maintainability: Developers know where to add/modify styles (owner files).
- Accessibility: Single `.sr-only` pattern avoids specificity battles and removes `!important`.
- Performance: Leaner styles mean simpler cascade and faster reviews.

## Scope of Changes
- style/base.css
  - Remove component selectors and heavy `.sr-only` (with `!important`). Keep only page/root helpers.
- style/components.css
  - Own `.panel`, `.toolbar`, `.stack-col`, `.row`, `.column`, `.gap-*`, `.sr-only`.
  - Remove duplicate blocks and normalize values (tokenized paddings, control height).
- style/splitlayout.css
  - Keep shell/grid/scroll contracts as is (already fixed to use `minmax(0,1fr)` and `min-height:0`).

## Risks & Mitigations
- Risk: A page relied on the removed base.css definitions.
  - Mitigation: We confirmed usages and preserved the more complete definitions in `components.css`.
- Risk: Live region visibility shifts with `.sr-only` change.
  - Mitigation: Retained a standard, non-`!important` visually-hidden pattern; verify announcer still works in AT.
- Risk: Subtle spacing shifts from duplicated `.toolbar`/`.column` removal.
  - Mitigation: `.toolbar` now includes height/gap/padding in a single rule; `.column` has no implicit gap, requiring explicit gap utilities (matches docs).

## Delivery Plan
1) Audit and consolidate
   - Remove duplicates from `base.css`.
   - Deduplicate `components.css` selectors; keep a single definition per class.
   - Ensure `.sr-only` exists once without `!important`.
2) Verify layout contracts
   - Manual check: left sidebar scrolls; right top/bottom areas scroll independently; no double scrollbars.
   - Confirm no inline styles exist via search.
3) Quality gates
   - cargo check (workspace) → PASS.
   - Backend unaffected.
4) Docs
  - Appendix added: “CSS ownership & DRY rules” (SG-APP-CSS-OWNERSHIP) in `docs/UI_STYLE_GUIDE.md`.

## Test Notes
- Accessibility: Status Announcer announces start/complete once per execution.
- Visual parity: Panels look identical; toolbar height matches token; select width uses `.scale-input` utility.

## Next
- Optional: Introduce a CSS linter with rules: no duplicate selectors, disallow `!important`, enforce `--pfse-*` properties.
- Optional: Split `components.css` into per-component files as components grow (buttons, cards, inputs, tabs/pips, toast, history, canvas).
