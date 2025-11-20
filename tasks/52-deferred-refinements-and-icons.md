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

### Implementation checklist (guidance)
- Icon system: introduce `style/components/icons.css` and sprite or inline SVGs under `assets/icons/` (token-colored via `currentColor`).
- Micro-action replacements: update relevant components (`activation_grid_helpers.rs`, `activation_batch_actions.rs`) to swap text "+"/"−" for icon buttons with test hooks `icon-inc`, `icon-dec` etc.
- Density mode: add body class `density-compact`; in `style/utilities/spacing.css` define adjusted variables (e.g., spacing-3 -> 10px, spacing-5 -> 20px) while keeping ≥8px baseline; toggle persisted in settings panel (feature gated if desired).
- Export pattern editor: new component `export_pattern_editor.rs` with pattern parser enforcing whitelist tokens {label,width,height,hash8,domain?}; deterministic substitution; error messages use `.input-error` styling.
- Ultra-narrow (<320 px): add responsive rule set in `style/splitlayout.css` under media query `(max-width: 680px)` clamping left pane to min and stacking controls; document exceptions in Style Guide.
- Curated components doc: create `docs/curated_components.md` listing `LabelEditor`, future `DomainPanel`, `ExportPatternEditor` with narrative diagrams.

Test hook IDs to add:
- Icon buttons: `icon-inc`, `icon-dec`, `icon-mute`, `icon-clear`.
- Density toggle: `density-toggle`.
- Pattern editor: `export-pattern-input`, `export-pattern-commit`, `export-pattern-error`.

Accessibility:
- Icon buttons include aria-label describing action; tooltips optional but consistent.
- Density toggle announces change via toast (aria-live polite).
- Pattern editor input uses `aria-invalid` on parse failure.

## Non-Goals
- New render policy modes.
- Backend changes.

## Acceptance Criteria
- Icon buttons render with accessible names; tests verify aria-label presence.
- Density toggle switches spacing classes; visual diff minimal but measurable.
- Activation grid redesign maintains functionality (edits still trigger renders) — test passes.
- Export pattern editor validates pattern tokens; incorrect tokens produce error message and block commit.
- Responsive behavior at <320 px documented and visually stable.
 - Curated components doc exists and lists each component with responsibilities & invariants.
 - Density mode preserves ≥32 px control height and ≥8 px spacing tokens; a11y focus ring unaffected.

## Test Plan
- WASM: activation edits post-redesign still trigger renders.
- Unit: pattern parser (allowed tokens set).
- A11y audit script: ensure aria-label on all icon buttons.

### Expanded test plan (added)
Unit:
- Pattern parser rejects disallowed tokens (`timestamp` if excluded), handles empty pattern, duplicates, ordering significance (deterministic substitution order).
- Density mode spacing adjustments: given base tokens, applying `density-compact` modifies expected subset only; test via function if abstracted or CSS snapshot.

WASM:
- Icon buttons: each has `aria-label`, is focusable, and triggers same action as previous text button (e.g., increment activation value).
- Density toggle toggles body class `density-compact` and spacing decreases (measure gap between two panels before/after).
- Ultra-narrow (<320 px) responsive stacking: simulate viewport width reduction (if possible) or apply class; verify stacking rules (controls not overlapping, scrollbar strategy active).
- Export pattern editor: valid pattern commits updates preview; invalid pattern sets `aria-invalid` + shows error element with test hook `export-pattern-error`.
- Activation grid redesign: muted state visual token class present; focus outline retained.

Edge cases:
- Density mode toggled repeatedly; spacing returns to original deterministically.
- Pattern with all allowed tokens each once results in correct filename (order preserved); pattern with missing label fallback behavior documented and tested.

Accessibility:
- Icon buttons maintain ≥32 px hit area (measure offsetHeight) and visible focus ring.
- Toast announcement for density toggle occurs only once per toggle event (no duplicates).

Regression guard:
- Ensure no reintroduction of Baseline-related classes or IDs.

## Risks
- Icon ambiguity; mitigate with fallback text label tooltip.
- Pattern misuse leading to invalid filenames; enforce whitelist.

## Next
- Outcome file summarizing Quartet improvements.
