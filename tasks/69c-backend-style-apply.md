# 69c — Backend style apply
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Depends on: 69a-render-doc-endpoint, 69b-frontend-style-payload

Branch: 69-fix-api-style-construction
Task file: tasks/69c-backend-style-apply.md
Outcome file (on completion): task-outcomes/69c-backend-style-apply.md
Next:
- Parse style fields from render_doc request and apply to trace rendering.
- Default safely when styles are absent; preserve existing defaults.
- Supply backend expectations/fixtures to 69d for style application tests.

## Purpose
Ensure backend consumes and applies per-trace style from render_doc payload, rendering non-default stroke/fill/blend as provided.

## Scope
- In-scope: request parsing, style plumbing to render path, defaults.
- Out-of-scope: endpoint selection (69a), payload assembly (69b), frontend tests.

## Acceptance
- [ ] Backend renders non-default stroke color when provided.
- [ ] Missing style fields fall back to prior defaults without errors.
- [ ] Deterministic outputs preserved given same inputs.

## Tasks
- [ ] Extend render_doc handler/adapter to map style fields to render structs.
- [ ] Apply styles in render pipeline; keep defaults for absent fields.
- [ ] Provide test fixture expectations to 69d for backend assertions.

## Audit / touch points
- Request structs: pf-synth-backend/src/lib.rs (RenderDocBody / RenderDocSizeBody) — ensure style-bearing CanvasDocument entries deserialize fully.
- Handler: pf-synth-backend/src/lib.rs render_doc (canvas assembly and render) — wire parsed style fields into south_north canvas entries.
- Shared shape: pf-synth-shared/src/canvas_document.rs (CanvasDocument uses south_north::canvas::StyleSpec) — keep serde expectations aligned with frontend payload.
- Render pipeline: south_north canvas render path invoked from render_doc — style must reach render without clobbering defaults.
- Tests: pf-synth-backend/tests/render_doc_api.rs — extend/append cases for styled entries and missing-style fallback.

## Coverage expectations
- Integration (executed in 69d): render_doc with distinct stroke/fill/blend; decoded PNG shows differing painted regions or blend acceptance (reuse entry_with_color / nonzero_alpha helpers).
- Error path: invalid style (e.g., unknown blend) remains 400 invalid_json (existing test remains).
- Default path: payload without style renders identically to StyleSpec::default() baseline (checked in 69d via alpha/pixel count or hash).

## Tests
- Exercised in 69d (backend style application integration).

## Quality gates
- Build: cargo check — _
- Tests: cargo test — _

## Definition of Done
- [ ] Backend style application implemented and tested
- [ ] Outcome summary written
