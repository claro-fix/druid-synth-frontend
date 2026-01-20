# 69d — Tests for style propagation
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Depends on: 69a-render-doc-endpoint, 69b-frontend-style-payload, 69c-backend-style-apply

Branch: 69-fix-api-style-construction
Task file: tasks/69d-tests-style-propagation.md
Outcome file (on completion): task-outcomes/69d-tests-style-propagation.md
Next:
- Add frontend unit test for style serialization into render_doc payload.
- Add backend unit/integration test ensuring style is applied.
- Add end-to-end test exercising render_doc with non-default trace color (no wasm UI; API-level).

## Purpose
Verify style data flows end-to-end: serialized in frontend, parsed and applied in backend, observable in rendered output or logs.

## Scope
- In-scope: automated tests across frontend/backend/e2e (non-wasm UI).
- Out-of-scope: manual tests only; wasm UI tests.

## Acceptance
- [ ] Frontend unit test passes for style serialization.
- [ ] Backend test passes for style application.
- [ ] E2E/API test passes showing non-default style reaches render path.

## Tasks
- [ ] Implement frontend unit test.
- [ ] Implement backend test.
- [ ] Implement API/E2E test (headless) for style propagation.

## Audit / touch points
- Frontend serialization: src/render_orchestrator.rs (render_doc payload build) and any serde helper under src/api*; reuse the style fields added in 69b.
- Shared types: pf-synth-shared/src/canvas_document.rs (CanvasDocument/CanvasEntry/StyleSpec) — ensure test fixtures match the shape consumed in 69c.
- Backend: pf-synth-backend/src/lib.rs render_doc handler and south_north canvas render path — verify styles applied per 69c.
- Existing harness: pf-synth-backend/tests/render_doc_api.rs (helpers entry_with_color, decode_png, nonzero_alpha) — extend for style propagation assertions.
- Cross-task linkage: assumes 69a switched to /api/render_doc and 69c applies styles; these tests must fail if either side regresses.

## Coverage expectations
- Frontend unit: serialize render_doc payload with two traces carrying distinct stroke/fill/blend; assert JSON contains style fields and preserves ordering and any hash input (if present) changes only with style differences.
- Backend test: POST render_doc with styled entries; decoded PNG shows differing painted regions or alpha counts consistent with style inputs; missing style should still render with defaults.
- E2E/API: end-to-end (headless) call from assembled payload through backend to PNG; validate non-default color appears (e.g., pixel count delta or sampled RGBA channel) and no legacy /api/render is hit.

## Quality gates
- Build: cargo check — _
- Tests: cargo test — _

## Definition of Done
- [ ] Tests added and green
- [ ] Outcome summary written
