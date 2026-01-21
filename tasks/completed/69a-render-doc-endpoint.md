# 69a — Render doc endpoint adoption
Status: done
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Depends on: 69-fix-api-style-construction (epic)

Branch: 69-fix-api-style-construction
Task file: tasks/69a-render-doc-endpoint.md
Outcome file (on completion): task-outcomes/69a-render-doc-endpoint.md
Next:
- Switch orchestrator to use /api/render_doc as the sole render entrypoint.
- Align payload shape with render_doc schema; drop legacy /api/render usage.
- Document endpoint choice inside the orchestrator comments/spec.

## Purpose
Move the app to the v2 render_doc endpoint so payloads can carry full trace styles without maintaining legacy compatibility.

## Scope
- In-scope: orchestrator call site, payload assembly for render_doc, endpoint selection flags.
- Out-of-scope: backend style handling (69c), payload style content (69b), tests (69d).

## Acceptance
- [ ] Orchestrator issues render_doc requests only; no calls to legacy render.
- [ ] Payload matches render_doc schema and is accepted by backend.
- [ ] No regressions in render triggering (manual render + auto render). 

## Tasks
- [ ] Update render orchestrator to target /api/render_doc.
- [ ] Remove/dead-end legacy /api/render path code.
- [ ] Add brief inline docs/comments noting the endpoint contract.

## Audit / touch points
- Frontend orchestrator: src/render_orchestrator.rs (request assembly, endpoint selection, hashing inputs).
- Render entry wires: src/lib.rs (ToastHost and app shell) and any API client helper (src/api*/ if present) that still references /api/render.
- Render/export UX: src/components/render_export_cluster.rs (if it logs/assumes endpoint names).
- Backend contract note: pf-synth-backend/src/lib.rs (note render_doc path; no changes in this slice).
- Tests to adjust/add: frontend unit/integration under tests/ (render payload/endpoint), ensure no legacy path usage remains.

## Coverage expectations
- Unit/integration test that the orchestrator builds a request to /api/render_doc (path asserted) and succeeds with minimal payload; no calls to /api/render remain.
- Optional API-level test stub (if test harness exists) that verifies render_doc endpoint selection does not regress debounce/trigger logic.

## Tests
- Unit/integration: basic request build to render_doc (can be covered in 69d shared tests).

## Quality gates
- Build: cargo check — passed (workspace)
- Tests: cargo test — passed

## Definition of Done
- [ ] Endpoint switched; legacy path not used
- [ ] Tests green
- [ ] Outcome summary written
