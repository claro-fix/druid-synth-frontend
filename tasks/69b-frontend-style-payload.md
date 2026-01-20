# 69b — Frontend style payload
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Depends on: 69a-render-doc-endpoint

Branch: 69-fix-api-style-construction
Task file: tasks/69b-frontend-style-payload.md
Outcome file (on completion): task-outcomes/69b-frontend-style-payload.md
Next:
- Extract per-trace style (stroke/fill/blend/mode) from LayerMeta.traces and include in render_doc payload.
- Keep ordering deterministic; update hashing only for added fields.
- Provide serialization expectations/fixtures to 69d for testing.

## Purpose
Attach full trace style data to the render_doc payload so backend can render user-selected colors/blends.

## Scope
- In-scope: render_orchestrator payload assembly, data structs for styles, serialization tests.
- Out-of-scope: backend consumption (69c), endpoint switch (69a), new UI controls.

## Acceptance
- [ ] Payload sent to render_doc includes stroke color/width, fill color/alpha, blend/mode per trace.
- [ ] Discontinuous theta slices remain present alongside style data.
- [ ] Deterministic ordering/hashes unchanged except for new fields.

## Tasks
- [ ] Model style fields in payload structs.
- [ ] Populate styles from LayerMeta.traces when building render_doc request.
- [ ] Hand off fixtures/expectations to 69d for serialization test.

## Audit / touch points
- Style source: LayerMeta.traces[*] (stroke, fill, blend/mode) — definitions live in src/layer_meta.rs or equivalent.
- Payload builder: src/render_orchestrator.rs (render_doc payload assembly, hashing inputs).
- Shared types (if any): src/api*/ or shared structs used by orchestrator → extend to carry style fields.
- Tests location: tests/ (frontend unit) or src/render_orchestrator.rs tests block if present.
- UI inputs: any components setting trace colors (ensure field names align, but no UI change needed).

## Coverage expectations
- Serialization is validated in 69d: render_doc payload with two traces should include stroke color/width, fill/alpha, blend/mode, and preserve theta discontinuity and ordering.
- Determinism: hash/input ordering unchanged except for new fields (asserted in 69d via snapshot or field-order check).

## Tests
- Exercised in 69d (frontend serialization unit test).

## Quality gates
- Build: cargo check — _
- Tests: cargo test — _

## Definition of Done
- [ ] Style payload implemented and tested
- [ ] Outcome summary written
