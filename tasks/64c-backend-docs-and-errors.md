# 64c — Backend docs and error surfacing for render_doc
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: 64-render-doc-endpoint (epic), 64a-render-doc-endpoint-api, 64b-backend-canvas-render
Depends on: 64a-render-doc-endpoint-api, 64b-backend-canvas-render

Branch: 64c-backend-docs-and-errors
Task file: tasks/64c-backend-docs-and-errors.md
Outcome file: task-outcomes/64c-backend-docs-and-errors.md
Next:
- Document `/api/render_doc` request/response, limits, and error codes
- Align error payload shapes and codes between `/api/render` and `/api/render_doc`
- Add tests for error JSON shapes and status codes

## Purpose
Finalize the documentation and user-visible error surface for the new document-based render endpoint so consumers understand payloads, limits, and failure modes. Ensure errors are consistent, typed, and covered by tests.

## Scope
- In-scope: backend docs updates; error type definitions/messages for `/api/render_doc`; mapping internal errors to HTTP codes; tests verifying error JSON schema and status codes; minimal CHANGELOG/README note if warranted.
- Out-of-scope: primary handler logic (64b), frontend UX (66/67).

## Assumptions & constraints
- Error envelope follows existing backend style (code + message fields) used by `/api/render`.
- Validation already performed in 64a; rendering errors surfaced from 64b.

## Invariants & contracts
- Consistent error schema across render endpoints.
- Deterministic, non-localized error messages (stable wording where possible).
- No leaking internal stack traces.

## Deliverables
- Docs: backend API page updated with `/api/render_doc` schema, examples (success + errors), limits.
- Code: error variants/codes for validation and render failures; shared error responder if helpful.
- Tests: HTTP tests asserting status + JSON shape for key failure modes.

## Error schema (target)
- Envelope: `{ "code": "string", "message": "human readable" }` consistent with `/api/render`.
- Status codes (locked):
  - 400: malformed JSON, empty entries, unknown blend/enum, non-positive dimensions, other validation failures.
  - 413: width or height exceeds max_render_px.
  - 500: renderer failure (post-validation).
- Responses must be deterministic (no timestamps/trace ids in message text).

## Docs targets
- Backend API doc (same location as `/api/render`) gains `/api/render_doc` request/response, error table, size limits, sample curl.
- CHANGELOG/README note if external consumers impacted.

## Test focus
- Assert JSON envelope fields and status codes per case: bad JSON (400), oversize (413), empty entries (400), unknown blend (400), renderer failure (500).
- Ensure wording is stable enough for snapshot/regex assertions (avoid dynamic strings).

## Acceptance (verifier checklist)
- [ ] Docs describe `/api/render_doc` payload, limits, examples (success + errors).
- [ ] Error schema matches `/api/render` (code/message) or is explicitly harmonized.
- [ ] Tests cover: malformed JSON (400), oversize canvas (413/400), empty entries (400), render failure (500/422), unknown blend (400/422 as chosen).
- [ ] CHANGELOG or README updated if user-facing.

## Tasks
- [ ] Add/align error types and mapping for `/api/render_doc`.
- [ ] Write docs section with sample requests/responses and limits.
- [ ] Add HTTP tests for error cases.
- [ ] Update CHANGELOG/README if needed.

## Tests
- Backend:
	- `render_doc_returns_400_on_malformed_json`
	- `render_doc_returns_413_on_oversize_canvas` (or chosen code)
	- `render_doc_returns_400_on_empty_entries`
	- `render_doc_returns_4xx_on_unknown_blend`
	- `render_doc_returns_500_on_render_failure`

## Edge cases
- Distinguish validation vs render errors in codes/messages.
- Ensure error messages stable for tests (avoid dynamic text).

## Quality gates (fill before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test (backend) — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Risk: Divergence from `/api/render` error schema → explicitly document differences or align to shared responder.
- Risk: Ambiguous codes (400 vs 413 vs 422) → decide and document; add tests.

## Rollback / roll-forward
- Rollback: revert doc section and error mapping for `/api/render_doc`; keep handler functional.
- Roll-forward: share error responder between endpoints for maintainability.

## Docs impact
- Backend API docs updated; CHANGELOG/README if user-visible.

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs updated
- [ ] Outcome file authored
- [ ] Task “Next” cleared or follow-ups filed
