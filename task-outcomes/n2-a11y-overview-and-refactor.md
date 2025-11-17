# N2 — A11y Overview and Refactor — Outcome

Status: completed
Branch: n2-a11y-overview-and-refactor
Owner: claro-fix

## Summary
Standardized accessibility across key components (SplitLayout, PrimaryCanvasRow, HistoryStrip) using centralized snapshot label helpers and consistent landmark roles. Added application + main landmarks, unified Escape behavior (clear selection vs discard), and introduced deterministic snapshot label helper `label_snapshot_generic`. Inventory, norm, and checklist docs updated; README now links the a11y norm. New WASM tests assert snapshot canvas labels, previous thumbnail restore suffix, button focus, and Escape clearing selection. ActivationsGrid full grid semantics were explicitly deferred to Task N7.

## Changes
- Added `src/a11y.rs` (helpers: current, previous, generic snapshot labels) + unit tests.
- Refactored `HistoryStrip` to use helpers; standardized labels.
- Added Escape normalization: plain Esc clears selection; Cmd/Ctrl+Esc triggers discard.
- Updated `shortcuts.rs` with `ClearSelection` variant.
- Added application and main landmarks in `SplitLayout` and repaired prior structural corruption.
- Updated README with Accessibility Norm reference section.
- Updated `docs/a11y/checklist.md` with generic helper & Escape semantics.
- Updated `docs/a11y/inventory.md` to reflect current roles and deferral of ActivationsGrid.
- Added WASM test file `tests_wasm/a11y_labels_wasm.rs`.

## Tests
- Unit tests: snapshot label helpers deterministic.
- WASM tests (browser-context):
  - `current_previous_canvas_labels_present`
  - `history_previous_has_restore_suffix_and_escape_clears_selection`
  - `history_prev_next_buttons_focusable`
- Existing suite remains green (97 native tests + wasm-target stubs).

## Quality Gates
- Build (cargo check): PASS
- Tests (cargo test): PASS
- Lint: No new warnings other than existing dead_code in backend (unchanged).

## Deferred / Follow-ups
- ActivationsGrid full ARIA grid container, virtualization spacers, and mode toggle (Task N7 — `n7-activations-grid-accessible-and-virtualized`).
- Optional CI grep for forbidden aria patterns.
- Potential aria-hidden on decorative recent chip (verify single-canvas mode, minor polish).

## Determinism & A11y Notes
- All aria-label strings are pure string formats from stable inputs (#id + hash8 truncated). No time-based or random values added.
- Escape semantics clarified and centralized through shortcut parsing.
- Landmark roles now explicit and testable.

## Risks & Mitigations
- Future snapshot label changes must update helpers to avoid divergence (mitigated by centralized module).
- ActivationsGrid deferral documented to prevent silent scope creep.

## Next Steps
- Execute Task N7 for ActivationsGrid completion.
- Consider adding a wasm test for Tab traversal order (optional).

