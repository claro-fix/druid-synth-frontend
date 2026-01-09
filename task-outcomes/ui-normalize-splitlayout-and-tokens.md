# Outcome: UI Normalize — SplitLayout, Tokens

Status: completed
Branch: ui-normalize-splitlayout-and-tokens
Date: 2025-11-16

## Summary
Tokenized the SplitLayout shell and removed duplicated/legacy styling so the editor’s layout is driven by design tokens. Wired dynamic CSS custom properties for left width and gutter width from the Yew component. Normalized toolbar zoom control spacing to tokens.

## Changes
- style/splitlayout.css
  - Grid uses `--pfse-left-width` and `--pfse-gutter-width` variables; gutter width reads the tokenized var.
  - Ensures right pane `min-width: 0` and independent scrolling.
- style/base.css
  - Removed prior SplitLayout scaffolding to avoid conflicting grid/scroll rules; SplitLayout is now solely defined in splitlayout.css.
- src/components/split_layout.rs
  - Emits `style="--pfse-left-width: <px>; --pfse-gutter-width: <px>;"` on the container.
  - Keeps keyboard and drag resize with clamps [min 280px, max 50%].
- src/components/easel_runtime_header.rs + style/components.css
  - Removed inline spacing for zoom controls; added `.zoom-controls` rules using spacing tokens.

## Acceptance
- Token-first: No hard-coded hex/px in shell rules; spacing/borders/radii come from tokens.
- SplitLayout: left width clamps in bounds; right pane has `min-width: 0`; gutter is focusable with keyboard resize and tokenized focus ring.
- Independent scrolling for left pane; right content areas scroll as needed. No duplicate grid definitions remain.

## Verification
- Build/tests: cargo test -p pf-synth-preset-editor → PASS (90 tests).
- Visual: structure aligns to docs; further trunk smoke recommended to spot regressions.

## Notes/Follow-ups
- If additional shell tokens are required later (e.g., explicit gutter token), add them to design_tokens.css and mirror in UI_TOKENS_CATALOG.md.
- Next tasks can proceed to Parameter & Render Controls per consolidated plan.
