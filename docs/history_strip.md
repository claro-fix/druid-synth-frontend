# History Strip Component Styles

Phase 3 modularization extracted all history strip specific CSS from the global `style.css` into `style/components/history_strip.css`.

## Selectors
- Root container: `.history-strip`
- Controls wrapper: `.history-strip-controls`
- Scroll area: `.history-strip-scroll`
- Thumbnail button: `.history-thumb`
- Active state: `.thumb-active`
- Size slider: `.thumb-size-slider` + label `.thumb-size-label`

## Sizing
Primary sizing method uses CSS variable `--pfse-thumb-size` applied on `.history-strip`. Fallback classes (`.thumb-sz-32`, etc.) remain for tests or environments where the variable might not resolve. Images fill the thumbnail using `width:100%; object-fit:contain`.

## Accessibility
Thumbnails carry `role="option"` and `aria-selected`. Slider root exposes `aria-valuemin`, `aria-valuemax`, and `aria-valuenow`.

## Tokens Used
- `--pfse-thumb-size` for dynamic dimension.
- `--pfse-accent-primary` for active outline (`.thumb-active`).
- Surface and border tokens: `--surface-2`, `--border-2` for scrollbar and border styling.

## Future Enhancements
- Contrast audit for `.thumb-active` outline vs. background.
- Potential reduction of fallback size classes if variable coverage guaranteed.
- Add motion-reduced focus alternative if high outline intensity conflicts with user settings.

---
Document updated during Task 50 Phase 3.History Strip
=============

The history strip provides linear navigation across recent render snapshots.

Features:
- Discrete thumbnail sizes: 32, 48, 72, 128, 360 px (inspection mode at 360).
- Alt+[ / Alt+] keyboard shortcuts for previous/next (ignored when an input or textarea is focused).
- Prev / Next buttons with disabled state at boundaries.
- Active snapshot highlighted via `.thumb-active` outline (token `var(--accent)`), with `aria-selected="true"`.
- Size slider exposes `role="slider"` + `aria-valuemin/max/value`; displays current size label (`N px`).
- Thumbnails: `role="option"`, title contains snapshot label or generic identifier.
- Horizontal scrolling only in large size; control row remains fixed.

CSS Contract:
- Root container: `.history-strip` (vertical layout).
- Controls: `.history-strip-controls`.
- Scroll area: `.history-strip-scroll` (flex row, overflow-x auto).
- Thumbnail element: `.history-thumb` sized by `--pfse-thumb-size`; fallback size classes `.thumb-sz-XX` for tests.
- Active: `.thumb-active` adds outline.

Helpers:
- `next_index(current, dir, len)` manages clamped navigation.
- `apply_thumb_size_class(size)` returns deterministic size class for WASM test assertions.

Accessibility:
- Slider: `role="slider"` and live size label for assistive feedback.
- Thumbnails: `aria-selected` strictly boolean; one active at a time.
- Keyboard shortcuts do not fire when an editable element has focus.

Edge Cases:
- Empty history: slider and buttons still render; navigation disabled; no errors.
- Single snapshot: always selected; nav buttons disabled.

Usage:
Embed `<HistoryStrip ... />` with ordered entries (oldest→newest) and a `selected_id` state; respond to `on_select` by updating selection and optionally updating any preview.
