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

## Test Plan
- WASM: set size=360 then verify thumbnail element width.
- WASM: simulate key events Alt+[ / Alt+] through list; assert active index.
- Unit: a function managing next/prev index with boundaries.

## Risks
- Key events swallowed by browser defaults; mitigate with preventDefault when applicable.
- Large (360 px) thumbnails causing vertical overflow; mitigate with internal scroll container.

## Next
- Proceed to Task 51 (Domain & Policy controls).
