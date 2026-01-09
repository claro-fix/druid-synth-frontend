# Outcome — Task 12: SplitLayout shell

Status: completed
Date: 2025-11-13
Branch: 12-split-layout-shell (squash-merged to main)

## Summary
Implemented the default SplitLayout application shell with a resizable, accessible gutter between the left panels and the right workspace. The shell now consistently hosts navigation (PipNav) and settings on the left, and the Primary Canvas Row + History Strip on the right. The gutter supports mouse drag and keyboard resizing, and collapses gracefully on narrow viewports.

## Changes
- Component: `src/components/split_layout.rs`
  - Added left pane width state (non-persistent) with clamped bounds (min 240px, max 50% of container width).
  - Introduced a focusable vertical separator with role="separator", aria-orientation="vertical", and `aria-valuemin/max/now`.
  - Mouse drag to resize (window-level listeners), keyboard ArrowLeft/Right (12px steps, Shift=24px), Home/End to bounds.
  - Structured DOM with `.splitlayout-body` container and anchors for region jumps.
- Styles: `style/splitlayout.css`
  - Grid layout (left | 8px gutter | right), panel structure, and gutter visuals.
  - Responsive collapse (≤720px) hides left pane and gutter; workspace fills width.
- Index: `index.html`
  - Linked `style/splitlayout.css`.
- Tests: `tests/splitlayout_gutter_wasm.rs`
  - WASM smoke test: gutter presence and ARIA attributes.
- Docs
  - README: Added “Resizable gutter and accessibility” under SplitLayout.
  - CHANGELOG: Unreleased note summarizing gutter and a11y.
- Task file: `tasks/12-split-layout-shell.md` marked completed; added follow-up note for persistence and keyboard resize tests.

## Rationale
- Closes the functional gap in Task 12 by implementing the resizable gutter with a11y and responsive behavior while keeping determinism (no persistence yet, as per constraints).
- Keeps performance safe: event listeners are attached only during drag; otherwise idle.

## Quality gates
- Build: PASS (cargo check — editor crate)
- Tests: PASS (cargo test — editor crate). WASM tests compile; runtime browser execution remains environment-dependent.
- Lint: Not run in this change; warnings in unrelated modules persisted.

## Follow-ups
- Optional: Persist left pane width behind `persist` feature (flat key `pfse:left_px`) with clamps on restore.
- Tests: Add a wasm keyboard interaction test verifying `aria-valuenow` changes on ArrowRight/Left.
- A11y Norm (N2): Include gutter role/labels in the emerging a11y norm and helpers.

## Diff highlights
- New CSS: `style/splitlayout.css`
- New test: `tests/splitlayout_gutter_wasm.rs`
- Updated SplitLayout component and docs.
