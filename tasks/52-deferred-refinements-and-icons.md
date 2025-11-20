# Task 52 — Deferred refinements & icon/micro-action overhaul

Status: Open
Owner: UI/Frontend
Depends on: Tasks 48–51 completion

## Scope
Polish UI after structural & functional foundations: introduce icons, activation grid visual redesign, export pattern editing clarification, density mode, ultra-narrow responsive exceptions.

## Requirements (Deferred Items)
- Icon micro-actions replacing text "+"/"−" with accessible buttons (aria-label + title) — consistent stroke vs fill style.
- Density mode toggle (compact) adjusting spacing tokens (A4) within safe minimums; reversible.
- Activation grid visual redesign: improved grouping, clearer muted state, focus outlines; maintain always-visible placement.
- Export pattern editing: define pattern spec (variables: label, width, height, timestamp? (deterministic exclusion)) and UI with validation; avoid time-based randomness.
- Ultra-narrow (<320 px) responsive rules: stack strategy, fallback scroll patterns; documented constraints.
- A11y: All new icon buttons have ≥ 40 px hit area or 32 px with focus ring.
- Documentation updates: UI_STYLE_GUIDE, UI_LAYOUT_SPEC additions for icons & density rules.

## Non-Goals
- New render policy modes.
- Backend changes.

## Acceptance Criteria
- Icon buttons render with accessible names; tests verify aria-label presence.
- Density toggle switches spacing classes; visual diff minimal but measurable.
- Activation grid redesign maintains functionality (edits still trigger renders) — test passes.
- Export pattern editor validates pattern tokens; incorrect tokens produce error message and block commit.
- Responsive behavior at <320 px documented and visually stable.

## Test Plan
- WASM: activation edits post-redesign still trigger renders.
- Unit: pattern parser (allowed tokens set).
- A11y audit script: ensure aria-label on all icon buttons.

## Risks
- Icon ambiguity; mitigate with fallback text label tooltip.
- Pattern misuse leading to invalid filenames; enforce whitelist.

## Next
- Outcome file summarizing Quartet improvements.
