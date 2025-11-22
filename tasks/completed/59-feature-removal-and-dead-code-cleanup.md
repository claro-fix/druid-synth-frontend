# Task 59 — Feature Removal & Dead Code Cleanup (Macro Group C)
Status: open
Owner: UI/Frontend
Branch: 59-feature-removal-and-dead-code-cleanup
Depends on: None (independent cleanup)
Next:
- Remove recent-in-canvas feature & artifacts
- Remove debug/footer texts
- Add regression tests ensuring absence

## Purpose
Reduce maintenance burden and UI clutter by excising the deprecated "Show Recent in Canvas" feature and associated `.recent-chip` element plus obsolete debug/footer texts. Ensures lean, focused Easel rendering experience.

## Scope
In-scope:
- Removal of setting key/persistence logic for recent-in-canvas.
- Removal of `.recent-chip` DOM + CSS.
- Removal of footer debug/status texts (visible cells, page/focus_row).
- Regression tests verifying removal.
Out-of-scope:
- History ring functional changes.

## Invariants
- History ring existing functionality unaffected.
- No new persistence keys added; old key unused silently.

## Contracts
1. Artifact Removal:
   - Input: build with cleaned code.
   - Output: no `.recent-chip` element in DOM; no setting toggle in Settings panel.
   - Success: grep for `recent-chip` returns zero matches; regression test passes.
2. Footer Text Removal:
   - Input: render activations grid.
   - Output: no legacy debug text nodes.
   - Success: WASM test finds zero occurrences of patterns.

## Files Expected to Change
- `src/components/settings/recent_toggle_section.rs` (delete file or convert to stub exporting nothing).
- `src/components/primary_canvas_row.rs` (remove `<span class="recent-chip">` overlay markup).
- `style/components/canvas.css` (remove `.recent-chip` selector block entirely).
- `src/persistence.rs` (remove `SHOW_RECENT_IN_CANVAS` constant and any references; adjust feature gating fallback).
- `src/settings.rs` (remove `show_recent_in_canvas` field; update `AppSettings` default & persistence load/save paths).
- `src/components/settings_panel.rs` (remove logic referencing `show_recent_in_canvas` including reset/undo handling).
- `src/snapshots/mod.rs` (simplify `visible_count` to ignore a recent flag parameter OR remove parameter; adjust callers).
- Tests: `tests/persistence_settings.rs`, `tests/splitlayout_variant_wasm.rs` (remove expectations about recent flag), add new regression test file `tests/recent_chip_absence_wasm.rs`.
- Docs: `README.md` (remove paragraphs describing recent canvas variant), `AGENTS.md` (remove invariant mention), `CHANGELOG.md` (add removal note).

## Style Selectors to Delete
- `.recent-chip` (canvas overlay)
- Any classes conditionally rendered for layout variant (search for `show_recent_in_canvas` derived classes; remove if found).

## Detailed Subtasks
1. Remove persistence key: delete `SHOW_RECENT_IN_CANVAS` constant; drop load/save calls; migrate `AppSettings` struct.
2. Delete UI section file `settings/recent_toggle_section.rs` and its usage in `settings_panel.rs`.
3. Delete canvas overlay markup in `primary_canvas_row.rs`.
4. Strip `.recent-chip` CSS block from `canvas.css`.
5. Simplify or remove `visible_count(show_recent_in_canvas)` logic in `snapshots/mod.rs` (update callers accordingly).
6. Update tests removing flag expectations; add new regression test ensuring absence.
7. Update docs and CHANGELOG; add outcome note about deterministic removal.

## Acceptance Criteria
- No DOM element `.recent-chip` appears at runtime.
- No setting toggle for recent-in-canvas.
- Tests confirm absence; build PASS.
- CHANGELOG updated.

## Tests Plan
Unit:
- Optional: ensure persistence getter returns None (feature gated) after removal.
WASM:
- `recent_chip_absence_wasm.rs` – query selector returns none.
- `recent_setting_absence_wasm.rs` – settings panel lacks toggle element.
Regression:
- Script/grep test ensuring no `recent-chip` string present.

## Edge Cases
- Older localStorage keys: should be ignored gracefully (silent no-op).

## Risks & Mitigations
- Accidental removal of needed history code: mitigate by targeted search & minimal diffs.

## Rollback
- Reintroduce removed code from prior commit; restore CSS & setting.

## Definition of Done
- Outcome file: `task-outcomes/59-feature-removal-and-dead-code-cleanup.md`.
