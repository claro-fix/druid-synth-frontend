# X — Editor Preset Save/Delete UI
Status: planned
Milestone: R1 (core authoring)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: LLM_CONTEXT.md → API; USER_STORIES.md → Story 6 & 9; pf-synth-backend (CRUD restored)
Depends on: Backend presets API (GET/POST/DELETE); Toast/Status; Orchestrator debounce/policy

Branch: x-editor-preset-save-delete-ui
Task file: tasks/x-editor-preset-save-delete-ui.md
Outcome file (on completion): task-outcomes/x-editor-preset-save-delete-ui.md
Next:
- Add unit + wasm tests; update README/CHANGELOG snippets

## Purpose
Add Save and Delete preset actions to the editor UI using the restored backend endpoints. Provide clear toasts, refresh the presets list deterministically, and keep selection/preview consistent after operations.

## Scope
- Save preset: prompt for name → POST /api/presets { preset, name } (optional `?fail_on_conflict=1`)
- Delete preset: confirm → DELETE /api/presets/:hash
- Refresh list after successful save/delete; update selection accordingly
- Error surfacing via toasts (400/404/409/500)

Out-of-scope:
- Broader Parameters UI work (Scale/Evol/Yarn/baseline) — tracked in `x-pfsynth-params-scale-ui-and-panels`
- Rename/by-name endpoints; SDIF import/export UX

## Assumptions & constraints
- Backend contract:
  - POST returns 201 `{ hash, name }` (idempotent also 201)
  - DELETE returns 200 (no body), 404 when not found
  - Name conflict: auto-suffix `name-YYYYMMDD-HHMMSS` unless `fail_on_conflict=1` → 409 `name_conflict`
- Editor maintains a single current selection; saving a new preset selects it

## Invariants & contracts
- Determinism: list refresh sorts by name; selection is explicit.
- Error handling: typed toasts with concise guidance; no silent fallbacks.
- Public API surface: no breaking changes to shared types; client wrapper is internal.

## Deliverables
- Code: `src/api/presets_client.rs` (typed client); UI wiring in `src/components/*` (Save/Delete actions)
- Tests: unit for client; wasm for Save/Delete flows and list refresh
- Docs: README snippet (Editor actions); CHANGELOG Unreleased entry

## Acceptance (verifier checklist)
- [ ] Save flow: prompt → POST 201 `{hash,name}` → list refreshes and selects the saved entry; success toast shown
- [ ] Idempotent save (same name+same preset) returns 201 with same `{hash,name}`; only one success toast
- [ ] Conflict without flag: POST returns 201 with suffixed name; UI reflects that name
- [ ] Conflict with `fail_on_conflict=1`: 409 `name_conflict` → error toast; state unchanged
- [ ] Delete flow: DELETE 200 (no body); if current selection deleted, selection cleared; list refreshes; subsequent GET shows 404
- [ ] Error cases (400/404/500) show typed toasts

- [x] Add `src/api/presets_client.rs` with:
  - [x] list(): GET /api/presets → `{ entries: [{name,hash}] }`
  - [x] get(hash): GET /api/presets/:hash → PfSynthPreset
  - [x] save(name,preset,fail_on_conflict?): POST /api/presets
  - [x] delete(hash): DELETE /api/presets/:hash
- [x] Integrate into UI:
  - [x] Add Save action (prompt for name, optional strict mode for conflict → `fail_on_conflict=1`)
  - [x] Add Delete action (confirm) against current selection
  - [x] Refresh list after operations; update selection and preview
  - [x] Toasts for success/error
- [ ] Tests:
  - [ ] Unit: client happy path + 409/404 mapping
  - [ ] Wasm: Save (first + idempotent), Conflict (with flag), Delete selection; verify list and selection
- [ ] Docs: README section update; CHANGELOG Unreleased line

## Tests
- Unit: presets_client maps status codes to typed errors (409 name_conflict, 404 not_found, 400 invalid, 500 internal)
- Wasm: user flows trigger expected network calls, list updates, selection transitions, and toasts

## Edge cases
- Save when list empty — becomes first entry, selected
- Delete non-selected entry — no selection change; list refresh only
- Rapid double-click Save — disable button during in-flight; latest-wins on list refresh

## Quality gates (to be filled before merge)
- Build: cargo check — PASS
- Tests: cargo test (workspace) — PASS
- Lint: clippy new warnings? no (or justified TODO allows)

## Risks & mitigations
- Double-submit / race — disable UI during in-flight; consolidate refreshes
- Stale selection after delete — clear and guard GET; show toast if user interacts with stale selection

## Rollback / roll-forward
- Rollback: revert client + UI actions; retain read-only list/load
- Roll-forward: add rename/by-name UI when endpoints are available

## Docs impact
- README.md — Editor actions (Save/Delete) overview
- CHANGELOG.md — Unreleased: “Editor: Save/Delete preset actions”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] “Next” reflects no pending items or converted to follow-ups