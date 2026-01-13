# 66 — Frontend ↔ Backend wire-up (CanvasDocument)
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: tasks/64-render-doc-endpoint, 65-frontend-doc-transform
Depends on: 64-render-doc-endpoint, 65-frontend-doc-transform

Branch: 66-frontend-backend-wireup
Task file: tasks/66-frontend-backend-wireup.md
Outcome file: task-outcomes/66-frontend-backend-wireup.md
Next:
- Add `/api/render_doc` client call
- Swap orchestrator to document path behind a flag
- Update caches/history; add integration/golden tests

## Purpose
Wire the frontend orchestrator to send the full `CanvasDocument` to the new backend endpoint, ensuring style/placement/replication reach the renderer. Maintain a safe rollout (flag/kill switch) and keep legacy params path as fallback until stable.

## Scope
- In-scope: new API client call, orchestrator request payload swap, cache key/hashes update, history entry handling, feature flagging, tests.
- Out-of-scope: deep FX semantics; persistence changes.

## Assumptions & constraints
- Backend `/api/render_doc` exists (task 64) and enforces size caps.
- Transform from task 65 provides the expanded document.
- Deterministic hashes; legacy `/api/render` kept temporarily.

## Invariants & contracts
- Determinism: cache keys based on document geom/style hashes.
- Error handling: surface backend errors; fall back to legacy only when flag dictates.
- Public API: new client function for `/api/render_doc`; legacy left intact.

## Deliverables
- Code: API client addition; orchestrator wiring; cache/history updates; flag toggle.
- Tests: integration/wasm exercising two traces hitting the new endpoint; cache key correctness; fallback path test.
- Docs: README/CHANGELOG; backend/frontend API docs noting the new path and flag.

## Acceptance (verifier checklist)
- [ ] Orchestrator sends document payload to `/api/render_doc` when flag enabled; receives PNG and updates history/cache.
- [ ] Cache keys include document geom/style; repeat render with no changes hits cache.
- [ ] Fallback to legacy `/api/render` works when flag disabled.
- [ ] Integration/wasm test renders two differently styled traces via new endpoint and sees both in output (golden/color sample or attribute check).
- [ ] Flag/kill switch documented and default chosen (specify in code/docs).

## Tasks
- [ ] Add `/api/render_doc` client helper with request/response types.
- [ ] Update orchestrator to use document payload (from task 65 transform), gate with feature flag, preserve legacy path.
- [ ] Update cache key computation and history ring to use document hashes.
- [ ] Add integration/wasm test hitting new endpoint (or mocked) verifying two-trace render result; add fallback test.
- [ ] Update docs and CHANGELOG/README; note rollout flag.

## Tests
- Integration/WASM:
  - `render_doc_two_traces_round_trip`
  - `legacy_fallback_when_flag_off`
- Unit:
  - `cache_key_document_based`
  - API client request/response shape

## Edge cases
- Backend returns error (size too large) → surfaced to UI.
- Flag off → legacy path untouched.
- No document entries → error surfaced.

## Quality gates (fill before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no (justify allows)

## Risks & mitigations
- Risk: breaking cache/history semantics → cover with tests and doc hashes.
- Risk: rollout instability → feature flag/kill switch and fallback path intact.
- Risk: WASM vs native divergence → cfg-gate where needed; test wasm.

## Rollback / roll-forward
- Rollback: disable flag; revert orchestrator to params path.
- Roll-forward: remove legacy path once stable.

## Docs impact
- README/CHANGELOG: note new endpoint usage and flag.
- API docs: frontend/backend sections updated.

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs updated
- [ ] Outcome file authored
- [ ] Task “Next” cleared or follow-ups filed
- [ ] `cargo test` completes within 3 minutes; <2 ignored tests
