# Outcome: Task 59 – Feature Removal & Dead Code Cleanup

## Summary
Removed the deprecated "Recent in Canvas" feature and associated dead code to simplify layout logic and persistence surface.

## Changes
- Deleted component: `src/components/settings/recent_toggle_section.rs`.
- Dropped persistence key `SHOW_RECENT_IN_CANVAS` from `src/persistence.rs` (both feature and non-feature branches).
- Removed `show_recent_in_canvas` field and setter from `AppSettings` / `AppSettingsContext` in `src/settings.rs`.
- Stripped recent chip markup and styling (`recent-chip`) from `primary_canvas_row.rs` and `style/components/canvas.css`.
- Removed `visible_count` logic from `SnapshotBuffer` plus related test in `src/snapshots/mod.rs`.
- Purged constants and reset pathways referencing recent toggle from `settings_panel.rs`.
- Removed layout variant toggles, shortcut handling, and filtering logic from `split_layout.rs`; feature now hard-disabled.
- Simplified history helpers and items builders: removed `recent_enabled` parameter and related tests from `history_helpers.rs` and `history_items.rs`.
- Added WASM regression test `tests_wasm/no_recent_toggle_wasm.rs` asserting absence of prior UI elements.

## Rationale
The recent preview pane added complexity without proportional user value post design convergence. Eliminating it reduces: state surface, persistence churn, conditional layout logic, and regression vectors. Simplifies history strip behavior to pure append-only.

## Determinism & Hygiene
- All removed logic was feature-internal, no public API promises broken.
- Persistence key removed; safe since feature deprecated and no migration policy required.
- Tests updated; removed ones referenced obsolete behavior.

## Follow-ups (Optional)
- Update README and AGENTS to reflect absence of recent toggle (if any lingering mentions remain).
- Re-audit keyboard shortcut docs to remove ToggleShowRecent entry.

## Quality Gates
- Build & tests should pass (run cargo test / wasm tests). Clippy expected unchanged aside from fewer ignored params.

_End of outcome._
