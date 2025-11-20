# Task 50 — History strip enhancement & navigation

Status: Open
Owner: UI/Frontend
Depends on: Task 49 (panel restructure)

## Scope
Improve snapshot exploration efficiency:
- Thumbnail size slider (5 discrete sizes): 32, 48, 72, 128, 360 px.
- Keyboard shortcuts: Alt+[ previous snapshot, Alt+] next snapshot.
- Visual highlight for active snapshot.
- Prev/Next buttons (UI) synced with shortcuts.
- Deterministic layout regardless of size changes.

## Requirements
- Slider maps to discrete set; show current size label (e.g., "72 px").
- Implement size via outer wrapper style width/height; inner img width:100%.
- Selection highlight: border or outline using token color; maintain contrast ratios.
- Disabled state on prev/next at boundaries.
- Integrate filename preview (from Task 49) when selecting a snapshot (optional tooltip).
- No layout jump when changing size; use flex/grid stable patterns.
- Shortcuts focus-safe: work when canvas or sidebar focused; avoid interfering with text fields (ignore if input focused).
- Accessibility: slider has aria-valuemin/max/value; snapshots buttons have aria-selected state.

### Implementation checklist (guidance)
- Component: `src/components/history_strip.rs` (add size slider + active highlight logic).
- Slider: new component `thumbnail_size_slider.rs` or inline; expose test hook `thumbnail-size-slider`.
- Sizes enumeration constant: `THUMB_SIZES: [u32;5] = [32,48,72,128,360]` in `history_strip.rs` (document rationale for 360 px large inspection mode).
- Apply sizing via CSS variable `--pfse-thumb-size` on container; image uses width:100% height:auto.
- Horizontal scroll: container `history-strip-scroll` uses `overflow-x:auto; white-space:nowrap;` (for large size overflow) while Prev/Next buttons anchored in a separate non-scrolling wrapper.
- Utility class usage: `.nowrap` on thumbnail labels (if any), `.truncate` for long labels.
- Keyboard handler: integrate with existing global shortcuts in `split_layout.rs` ensuring early return when `document.activeElement` is an input/textarea.
- Active highlight: class `.thumb-active` using token border color `var(--pfse-accent-primary)` with 2px outline; ensure 3:1 contrast.

Test hook IDs:
- Slider root: `thumbnail-size-slider`.
- Individual thumbnails: `thumb-{id}` (hash8 or numeric id) and active one also `thumb-active` for easier selection.
- Prev/Next buttons: `thumb-prev-btn`, `thumb-next-btn`.

Helper function additions:
- `fn next_index(current: usize, dir: i32, len: usize) -> usize` (clamped) — unit tested.
- `fn apply_thumb_size_class(size: u32) -> &'static str` mapping to size-specific class names (`thumb-sz-32`, etc.).

Console logging: None (not required). Keep deterministic behavior silent.

## Non-Goals
- Batch export (future).
- Domain or policy logic changes (Task 51).

## Acceptance Criteria
- Slider cycles through exactly five sizes; thumbnails resize correctly.
- Active snapshot visibly distinguished; only one active at a time.
- Alt+[ / Alt+] navigate snapshots unless an input/textarea is focused.
- Boundary conditions: at first snapshot Alt+[ does nothing; at last Alt+] does nothing.
- No wrapping/clipping at min sidebar width (from Task 48 clamp).
- Tests: keyboard navigation, size change effect (DOM width), boundary behavior.
 - Prev/Next buttons remain fixed while thumbnails scroll horizontally in large size mode (visual + DOM separation confirmed).
 - Active highlight uses only token-based colors; no inline hex.
 - Slider displays current size label (e.g., "72 px") and aria-valuenow matches that numeric value.

## Test Plan
- WASM: set size=360 then verify thumbnail element width.
- WASM: simulate key events Alt+[ / Alt+] through list; assert active index.
- Unit: a function managing next/prev index with boundaries.
 - WASM: set large size (360) → container introduces horizontal scroll (scrollWidth > clientWidth) while Prev/Next button offsets remain 0.
 - WASM: assert `thumb-active` outline width and color via computed style tokens.

## Risks
- Key events swallowed by browser defaults; mitigate with preventDefault when applicable.
- Large (360 px) thumbnails causing vertical overflow; mitigate with internal scroll container.

## Next
- Proceed to Task 51 (Domain & Policy controls).
