# Changelog

All notable changes to this project will be documented in this file.

## Unreleased
- Frontend: UI scaffolding (SplitLayout) behind runtime flag `localStorage['ui:new']='true'` with placeholder Gallery/Easel/Info and 30/70 + 50/50 layout splits.
- Frontend: Wire Yew preview to POST /api/render with caching and toggles.
- Frontend: Added `PipNav` component (Gallery/Easel/Info) replacing temporary buttons in SplitLayout.
- Frontend: Introduced `style/design_tokens.css` with `.theme-dark` and `.theme-light` variable sets; linked in `index.html` and defaulted to dark theme.
 - Frontend: Added `style/base.css` and `style/components.css` with token-based layout and primitive component styles (SplitLayout grid, toolbar, pip-nav, panel, buttons).
 - Frontend: Added persistence flat keys + typed helpers (`persistence::keys`, `set_u32`, `get_bool`, etc.) behind `persist` feature.
 - Build: Gated native dev-deps (tokio/axum/etc.) off wasm target to allow wasm feature test builds.
 - Tooling: Configured wasm test compilation (`--no-run`) and Node runner path for CI; pinned wasm-bindgen versions for schema compatibility.
 - Frontend: Added user-configurable render trigger policy (AutoOnChange / AutoDebounced / Manual / Hybrid) with persistence and UI control.
- Frontend: Activations grid multi-selection (Click / Ctrl+Click / Shift+Click), batch operations (Activate/Deactivate/Toggle), and lightweight undo/redo history (Ctrl+Z / Ctrl+Shift+Z) with single render trigger per batch.

## 0.2.0 - 2025-10-13
### Added
- Backend: POST /api/render delegates to South North renderer; returns image/png with sizes small/medium/large and optional include_label.
- Backend: SDIF export `GET /api/presets/{hash}/sdif` (EENV/EOSC single-frame) and import `POST /api/presets/import/sdif`.
- Backend: Presets CRUD enhancements (rename/delete by name), improved error shaping.
- Docs: OpenAPI for backend endpoints; README updates and plans.

### Fixed
- Deterministic rendering and stable PNG encoder with tests verifying PNG signature and content-type.

