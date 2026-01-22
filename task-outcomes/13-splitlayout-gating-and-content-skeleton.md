Task 13 – SplitLayout content skeleton (post-12b)
================================================

Summary
-------
Implemented the default SplitLayout UI shell after legacy removal, providing structured panels (Settings, Creator, Export) and workspace regions (Primary Canvas Row, History Strip placeholders) with deterministic variant layout driven by a persisted `show_recent_in_canvas` setting.

Key Changes
-----------
- Added `SettingsProvider` (`src/settings.rs`) exposing `AppSettings { show_recent_in_canvas, version }` with SSR-safe access.
- Migrated persistence from legacy blob `pfse:settings:ui` to flat key `pfse:show_recent_in_canvas` under feature `persist`, with one-time migration shim.
- Updated `SplitLayout` (`src/components/split_layout.rs`) to:
  - Provide data-testids: `splitlayout-root`, `panel-settings`, `panel-creator`, `panel-export`, `workspace-top`, `workspace-bottom`.
  - Apply variant classes `right-pane--current-only` / `right-pane--with-recent`.
  - Include temporary toggle button (`data-testid="toggle-recent"`) to flip layout and persist state.
  - Add foundational ARIA roles (application, navigation, complementary, main, region groupings).
- Enhanced wasm test (`tests/splitlayout_variant_wasm.rs`) to:
  - Render and toggle, verifying class flip.
  - Assert flat-key persistence (`pfse:show_recent_in_canvas`) when feature `persist` is enabled; fallback legacy blob check otherwise.
- Added documentation notes:
  - README: section “SettingsProvider & Show Recent in Canvas (Task 13)”.
  - AGENTS: workflow + checklist entries for settings persistence verification.
- Updated task file (`tasks/13-splitlayout-gating-and-content-skeleton.md`) marking implemented vs pending items (docs/test alignment now complete).

Acceptance Validation
---------------------
- SplitLayout renders by default (no gating) with required panels & regions present.
- Toggle deterministically flips variant class and updates persisted key under `persist`.
- No new console errors observed in test runs; build passes.
- Editor tests: PASS (wasm test logic adjusted for flat key).

Quality Gates
-------------
- Build: PASS (`cargo check --quiet`).
- Tests: PASS (`cargo test -p pf-synth-preset-editor --quiet`).
- Lint: (No new warnings introduced related to Task 13 changes.)

Notes / Future Work
-------------------
- Upcoming tasks (history ring, previous canvas, gallery grouping) will populate placeholders and expand settings surface.
- A11y shortcuts (region jumps Alt+1..4) deferred to Task 19; reduced-motion handling will land alongside broader a11y pass.
- Migration/backups beyond single-key shim handled in Task 06 (already scaffolded in `persistence.rs`).

Files Touched
-------------
- `src/settings.rs`
- `src/components/split_layout.rs`
- `tests/splitlayout_variant_wasm.rs`
- `README.md`
- `AGENTS.md`
- `tasks/13-splitlayout-gating-and-content-skeleton.md`

Rationale
---------
Delivers a stable foundation for subsequent feature wiring (history, export patterns, gallery grouping) while aligning persistence with Task 05’s flat-key approach and maintaining determinism and testability.
