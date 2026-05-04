# Task Outcome: 110-dead-ui-removal

## Summary
Implemented creator-only sidebar UX by removing Settings/Creator/Export tab navigation and consolidating supported controls into the top sidebar header.

## What Changed
- Removed tab/page switching UI and state from `src/components/split_layout.rs`.
- Deleted obsolete `src/components/pip_nav.rs` and removed module export from `src/components/mod.rs`.
- Collapsed left sidebar rendering to creator-only content (`panel-creator`) and kept presets available in creator flow.
- Moved controls into the top sidebar header:
  - Hide sidebar
  - Canvas shape toggle (`data-testid="canvas-shape-toggle"`)
  - Canvas background toggle (`data-testid="canvas-bg-toggle"`)
  - UI theme selector (`data-testid="ui-theme-toggle"`, `aria-label="Toggle UI theme"`)
  - Download (`data-testid="download-button-top"`)
- Removed Settings/Export panel rendering paths from active UI.
- Marked `SettingsPanel` as deprecated UI surface with an explicit in-file note.

## Styling
- Updated `style/splitlayout.css` toolbar behavior for wrapped, creator-only top controls.
- Added splitlayout-specific spacing overrides so shape/background controls align without legacy nav margins.

## Tests and Harness Updates
- Updated wasm harness entrypoint in `src/lib.rs` (`mount_pip_nav_for_tests`) to mount the shell instead of removed PipNav component.
- Updated `tests/pip_nav.rs` to validate presence of creator top controls.
- Updated `tests/design_tokens.rs` mounted DOM selector to target the top theme control.

## Docs Updated
- `README.md`: removed/updated Settings+Export tab references; documented creator-only sidebar and top controls.
- `CHANGELOG.md`: added Unreleased Task 110 change notes.

## Verification
Executed workspace tasks and checks:
- `Formatter` task (`cargo fmt`): completed.
- `cargo check` task: passed.
- `cargo test all` task (`cargo test`): passed.

Notes:
- Existing unrelated warning from `prime_lut` (`unused import: std::path::PathBuf`) remains outside this task’s scope.
- Guardrail script `scripts/check_banned_words.sh` exits non-zero due existing repository content outside this task’s UI changes.

## Follow-up (Deferred by Scope)
- Keyboard shortcuts/history/audio code-path cleanup remains a separate task as requested.
- Full removal of deprecated SettingsPanel internals can be done in a dedicated follow-up cleanup task.
