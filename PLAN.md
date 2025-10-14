# PF Synth Preset Editor — Implementation Plan (Thorough Route)

This plan tracks end-to-end work from backend rendering to a fully functional frontend editor, aligned with the specs.

## Phases

- Foundation: render endpoint, app shell, typed API client
- Core UX: activation editor (binary), preview loop
- Completeness: metadata panel, sliders + legend, counts mode, undo/redo, filters/virtualization
- Quality: accessibility, tests, session, docs, deploy
- Nice-to-have: GET render by hash

## Work Segments

1) Backend: POST /api/render endpoint
- Implement POST /api/render producing image/png for sizes small/medium/large and includeLabel.
- Use south_north renderer; set Content-Type and Content-Disposition.
- Add integration tests (golden header + simple smoke on PNG bytes).
- Update OpenAPI.

2) Frontend app shell & layout
- Split layout (optional top bar), CSS grid/flex, right-side preview placeholder, left-side controls container.
- Base global styles and theme tokens (dark/light), typographic scale, spacing, accessible color contrast.

3) Shared types & API client
- Expose PfSynthPreset types in Wasm.
- Typed fetch helpers for presets (GET/POST/DELETE) and render (POST → PNG).
- Unified error envelope mapping.

4) Preset list & loader
- Fetch, sort, and display list; click to load preset; initial preview render.
- Handle 404/empty.

5) Metadata panel & actions
- Name, Label, Hash (read-only), Notes; buttons: Regenerate, Save, Reset, New.
- Save flow with rename-on-collision and optional 409 fail path.

6) Binary activation grid (baseline)
- Show prime and value per cell; toggle 0↔1; Shift+zero; keyboard nav; efficient rendering.

7) Render preview integration
- Debounced (250ms) POST /api/render with cancel-in-flight; blob URL management; loading/error states.

8) Evolution & Yarn sliders + legend
- Four sliders [0,1] with lock toggles; legend truncation to 3 decimals; optional rational format ≤ 24.

9) Grid filters & virtualization
- Filters: min/max value, prime/index ranges; virtualization for 60fps with 1000+ cells.

10) Per-cell undo/redo ring
- 16-entry circular history; Ctrl+Z/Y on focused; discard future on new edits after undo.

11) Counts mode editor
- Numeric mode with spinbutton validation; Shift+zero; ties into undo/redo and render.

12) Accessibility & keyboard parity
- ARIA roles, visible focus, skip-to-content, screen reader labels; WCAG AA contrast.

13) Tests
- Unit/component tests for grid, undo/redo, sliders, legend; optional wasm_bindgen_test.

14) Session state persistence
- Session ID; localStorage persistence with 3-day TTL; recovery prompt.

15) Build/CORS/deploy wiring
- Trunk dev + backend CORS; prod build steps; minimal deploy notes.

16) Documentation
- README with run instructions, API notes, troubleshooting; link to OpenAPI.

17) Optional: GET render by hash
- Implement and test GET /api/render/:hash; optional UI integration.

---

Status snapshot:
- Backend: Presets CRUD + SDIF import/export (done). Render endpoint (pending).
- Frontend: Yew app stub; panels and preview pending.

Next up: implement POST /api/render and tests on a feature branch.
