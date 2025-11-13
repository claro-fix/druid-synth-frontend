# Outcome — 24 Settings Panel UI (App Config)

Date: 2025-11-13
Branch: 24-settings-panel-ui

Summary
- Implemented `SettingsPanel` with grouped sections (General, Rendering, Canvas & Navigation, History, Theta & Domain, Export, Audio).
- Persistence wiring to flat `pfse:*` keys with deterministic defaults; on-blur normalization and clamping.
- Per-section Reset with Undo toasts; zoom snaps normalization with toast; theta min/max swap correction with toast.
- Mounted panel into left column for Gallery and Easel.
- Orchestrator debounce updates applied immediately via `set_global_debounce_ms`.
- Added WASM interaction tests covering normalization, export hint, persistence round-trip, reset with undo, and manual policy immediate behavior.

Files changed
- Added: `src/components/settings_panel.rs` — core panel implementation, helpers, and unit tests.
- Updated: `src/components/mod.rs` — export module.
- Updated: `src/components/split_layout.rs` — mounted the panel.
- Updated: `src/render_orchestrator.rs` — global debounce setter.
- Added: `tests_wasm/settings_panel_wasm.rs` — smoke + interaction tests.
- Updated: `src/lib.rs` — test mount helper (`mount_shell_for_tests`).
- Updated: `README.md` — feature list includes Settings Panel.
- Updated: `CHANGELOG.md` — Unreleased entry describing the feature.
- Updated: `tasks/24-settings-panel-ui.md` — status and Next updated.

Behavioral notes
- Zoom snaps normalize to [0.25, 6.0], sorted unique, canonical formatting on blur.
- Number inputs clamp on blur; aria-invalid on out-of-range while editing.
- Export filename pattern shows an inline hint for non-deterministic placeholders {date}/{time}.
- Settings persist when built with `persist` feature; otherwise session-only.

Quality gates
- Build: PASS (cargo check)
- Tests: PASS (host unit); WASM tests compile and are ready for browser harness
- Lint: No critical new warnings (a few benign unused warnings remain)

Follow-ups
- Optional: strengthen policy test by exposing a render counter under a test feature.
- Optional: screenshots and a short Settings section in README.
