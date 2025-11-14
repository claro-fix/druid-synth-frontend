# x-backend-presets-crud-restoration — Restore preset CRUD endpoints (read/list now; create/delete next)
Status: in-progress
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: PLAN.md → Backend service; IMPLEMENTATION.md → API; AGENTS.md → dev console hooks; LLM_CONTEXT.md → API cheat sheet
Depends on: none

Branch: x-backend-presets-crud-restoration
Task file: tasks/x-backend-presets-crud-restoration.md
Outcome file (on completion): task-outcomes/x-backend-presets-crud-restoration.md
Next:
- Add POST /api/presets with conflict policy + tests
- Add DELETE /api/presets/:hash + tests
- Align docs (OpenAPI/README/USER_STORIES) with exact response bodies

## Purpose
Reintroduce the presets HTTP API that was previously removed, starting with safe read-only endpoints and then restoring create/delete semantics compatible with existing storage behavior and historical tests. This unblocks the editor’s preset list/load flows and enables saving/deleting presets again.

## Scope
- In-scope:
  - GET /api/presets → { entries: [{ name, hash }] }
  - GET /api/presets/:hash → PfSynthPreset JSON
  - POST /api/presets { preset, name } with optional ?fail_on_conflict=1
  - DELETE /api/presets/:hash (200 OK, no body; 404 when not found)
  - Tests for happy path and key edge cases (conflict, 404)
  - Docs adjustments for OpenAPI and USER_STORIES
- Out-of-scope:
  - by-name and rename endpoints
  - SDIF import/export routes
  - Frontend UI wiring (separate tasks)

## Assumptions & constraints
- Storage is the source of truth (filesystem + index); hashing via canonical_hash_hex.
- Deterministic naming suffix on conflict: "-%Y%m%d-%H%M%S" (matches current storage.rs behavior).
- CORS and error shapes follow current ApiError conventions; logs include trace id.

## Invariants & contracts
- Determinism: Idempotent POST with same (name,preset) returns same {hash,name} and 201.
- Error handling: 
  - NotFound → 404 { code: "not_found" }
  - NameConflict → 409 { code: "name_conflict" } (only with fail_on_conflict=1)
  - InvalidPreset/Corrupt → 400/422-ish via ApiError::Invalid
  - IO → 500 internal with trace id
- Public API surface: Endpoints listed above only; request/response JSON as specified. All endpoints are first-level under /api/presets and /api/presets/:hash.

## Deliverables
- Code:
  - src/lib.rs: HTTP handlers for list/get (read-only) implemented; POST/DELETE to be added
  - src/routes.rs: stub removed for presets list (now storage-backed)
- Tests:
  - tests/presets_read_only.rs (added): validates empty list and 404 on missing hash
  - New tests for POST/DELETE to be added
- Docs:
  - Update docs/openapi.json and README snippets matching response bodies
  - USER_STORIES.md already references the entries shape

## Acceptance (verifier checklist)
- [ ] GET /api/presets returns { entries: [] } on fresh config
- [ ] GET /api/presets/:hash for a saved preset returns the exact JSON written
- [ ] POST /api/presets with same (name,preset) twice is idempotent (201 both, same hash/name)
- [ ] POST /api/presets name-conflict with different preset
      - [ ] without fail_on_conflict → returns 201 with suffixed name
      - [ ] with fail_on_conflict=1 → 409 { code: "name_conflict" }
- [ ] DELETE /api/presets/:hash removes preset and name mappings; returns 200 OK with no body; subsequent GET returns 404
- [ ] Docs updated and consistent; OpenAPI includes implemented endpoints only

## Tasks
- [x] Implement read-only endpoints: GET list/get-by-hash (storage-backed)
- [x] Remove stub list handler; wire routes
- [x] Add minimal read-only tests (empty list + 404)
- [ ] Implement POST /api/presets with conflict policy
- [ ] Implement DELETE /api/presets/:hash (200 OK, no body; 404 when not found)
- [ ] Add tests for POST idempotency and conflict cases, and DELETE behavior
- [ ] Update docs/openapi.json and README
- [ ] Add CHANGELOG Unreleased line

## Tests
- Unit/integration:
  - presets_read_only.rs — proves list shape and 404 mapping
  - presets_crud.rs — to add; proves create/idempotent/conflict/delete

## Edge cases
- Empty index and missing presets dir — list returns { entries: [] }
- Concurrent POSTs to same name/preset — idempotency via hash + atomic write
- Rename-like behavior out of scope — ensure name conflict logic matches storage.rs

## Quality gates (to be filled before merge)
- Build: cargo check — PASS
- Examples (when touched): cargo check --examples — PASS
- Tests: cargo test -p pf-synth-backend — PASS
- Lint: clippy new warnings? minimized or allowed with TODO rationale

## Risks & mitigations
- Race conditions on file writes → rely on atomic_write and idempotency by hash
- Contract drift vs. frontend → codify response shapes and update USER_STORIES/OpenAPI

## Rollback / roll-forward
- Rollback: revert lib.rs handlers and tests; restore stub list if necessary
- Roll-forward: feature-flag POST/DELETE if issues arise; keep read-only endpoints

## Docs impact
- README.md — brief API section for presets
- docs/openapi.json — endpoints documented
- CHANGELOG.md — Unreleased: “backend: restore presets list/get and add CRUD endpoints”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” reflects no pending items or follow-ups created
- [ ] CRUD tests complete in < 3 minutes total
