# Outcome — x-editor-preset-save-delete-ui

Status: completed
Date: 2025-11-14
Branch: x-editor-preset-save-delete-ui

Summary
- Implemented a typed WASM client for Presets CRUD and a new Presets panel in the Gallery.
- Save with optional strict conflict handling, Delete with confirmation, list refresh/selection wiring, and toasts for success/error.
- Resolved API module duplication by introducing `api2` and re-exporting as `api` for backward compatibility.

Changes
- Frontend code:
  - Added `src/api2/presets_client.rs` (typed client) and `src/api2/mod.rs` (`render_png_params` and module root).
  - Re-exported `api2` as `api` from `lib.rs`.
  - Added `src/components/presets_panel.rs` and integrated it into the Gallery section in `split_layout.rs`.
  - Adjusted event handler types for Yew `onclick` (MouseEvent).
- Docs:
  - Updated `README.md` to list the Presets panel feature.
  - Updated `CHANGELOG.md` under Unreleased.

Contracts & behavior
- Endpoints consumed:
  - GET `/api/presets` → `{ entries: [{ name, hash }] }` (sorted by name in UI)
  - GET `/api/presets/:hash` → `PfSynthPreset`
  - POST `/api/presets[?fail_on_conflict=1]` → `201 { hash, name }`
  - DELETE `/api/presets/:hash` → `200` (no body)
- Conflict policy:
  - Strict on: 409 `name_conflict` surfaces error toast; state unchanged
  - Strict off: server auto-suffixes; UI reflects returned `name`

Quality gates
- Build: PASS (`cargo check`)
- Tests:
  - Existing suites: PASS (`cargo test -p pf-synth-preset-editor`, `-p pf-synth-shared`, `-p pf-synth-backend`)
  - New unit tests: status mapping in `api2::presets_client` (404/409/400/5xx + body message)

Notes & follow-ups
- Wasm E2E tests for Presets panel flows (Save idempotent, strict conflict, Delete) are recommended as a follow-up.
- Minor warnings remain (unused vars in panels); safe to trim in a cleanup pass.

Determinism & hygiene
- No wall-clock usage in UI logic; name sorting is case-insensitive and deterministic.
- No object URL changes here; existing eviction rules remain in effect.
