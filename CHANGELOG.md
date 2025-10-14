# Changelog

All notable changes to this project will be documented in this file.

## Unreleased
- Frontend: Wire Yew preview to POST /api/render with caching and toggles.

## 0.2.0 - 2025-10-13
### Added
- Backend: POST /api/render delegates to South North renderer; returns image/png with sizes small/medium/large and optional include_label.
- Backend: SDIF export `GET /api/presets/{hash}/sdif` (EENV/EOSC single-frame) and import `POST /api/presets/import/sdif`.
- Backend: Presets CRUD enhancements (rename/delete by name), improved error shaping.
- Docs: OpenAPI for backend endpoints; README updates and plans.

### Fixed
- Deterministic rendering and stable PNG encoder with tests verifying PNG signature and content-type.

