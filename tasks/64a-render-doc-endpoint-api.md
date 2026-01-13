# 64a — Render doc endpoint API contract
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: 64-render-doc-endpoint (epic), 64b-backend-canvas-render, 64c-backend-docs-and-errors
Depends on: none

Branch: 64a-render-doc-endpoint-api
Task file: tasks/64a-render-doc-endpoint-api.md
Outcome file: task-outcomes/64a-render-doc-endpoint-api.md
Next:
- Define `/api/render_doc` request/response JSON schema and limits
- Add axum route + stub handler with validation only
- Document contract in backend docs

## Purpose
Establish the backend API contract for document-based rendering: a new `/api/render_doc` endpoint that accepts a `CanvasDocument` payload plus render settings, with clear limits and error semantics. Provide scaffolding so downstream tasks can plug in rendering.

## Scope
- In-scope: route definition, request/response structs, validation (size caps), stubbed handler returning 501 or placeholder; backend docs for schema and limits.
- Out-of-scope: actual rendering (task 64b); frontend wiring (task 66); persistence changes.

## Assumptions & constraints
- CanvasDocument shape comes from `pf_synth_shared` and is shared with frontend.
- Size caps align with existing `/api/render` limits.
- Deterministic behavior; no streaming.

## Invariants & contracts
- Determinism: no time-based behavior; request validated deterministically.
- Errors: well-typed errors for invalid JSON, oversize canvas, zero entries; 501/Not Implemented for stub.
- Public API: new POST `/api/render_doc` accepting JSON.

## Deliverables
- Code: route wiring in `pf-synth-backend/src/lib.rs` (or module), request/response structs, validation stub.
- Tests: backend tests for schema validation (happy, oversize, empty entries) even if response is stubbed.
- Docs: backend API doc describing `/api/render_doc` payload/limits/errors.

## API shape (draft)
- Method/path: POST `/api/render_doc` (JSON only).
- Body fields:
  - `document`: shared `CanvasDocument` (entries with theta/style/placement already expanded).
  - `size`: `{ "width": u32, "height": u32 }` (pixels), rectangular allowed; each axis capped by max_render_px.
  - `include_label`: bool (default false) — match existing render flag.
- Response (stub phase): 501 with error envelope; success shape reserved for 64b (PNG bytes with `image/png`).

## Validation rules
- `width` > 0, `height` > 0, and each <= max_render_px (rectangular accepted).
- `document.entries.len() > 0`.
- Content-Type `application/json`; malformed JSON → 400.
- Optional theta bounds or blend validation deferred unless already available in shared types.

## Acceptance (verifier checklist)
- [ ] `/api/render_doc` route exists and is discoverable.
- [ ] Request schema validated: canvas size cap enforced; non-empty entries required.
- [ ] Error responses documented and tested (bad JSON, oversize, empty entries).
- [ ] Doc page updated with schema, examples, and limits.

## Tasks
- [ ] Define request/response structs (CanvasDocument + size/include_label; optional theta_min/max if needed).
- [ ] Wire axum route and stub handler (returns 501 or TODO) with validation.
- [ ] Add backend tests for validation paths.
- [ ] Update backend API docs with schema, sample request/response, error codes, limits.

## Docs targets
- Backend API page (same location as `/api/render` doc) gains schema, example payload, error table.
- CHANGELOG entry if external users affected (optional per PM call).

## Tests
- Backend:
	- `render_doc_rejects_empty_entries`
	- `render_doc_rejects_oversize_canvas`
	- `render_doc_accepts_minimal_doc` (stub response ok)

## Edge cases
- Empty document entries → error.
- Canvas size > max_render_px → error.
- Malformed JSON → 400 with code.

## Quality gates (fill before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test (backend) — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Risk: contract drift from frontend expectations → align with shared `CanvasDocument`; include example in docs.
- Risk: size cap mismatch → reuse existing config for max_render_px.

## Rollback / roll-forward
- Rollback: remove route and structs; keep legacy `/api/render` untouched.
- Roll-forward: implement rendering in 64b once contract is stable.

## Docs impact
- Backend API doc gains `/api/render_doc` section; README/CHANGELOG note optional.

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs updated
- [ ] Outcome file authored
- [ ] Task “Next” cleared or follow-ups filed
