# 72 — Fix gallery presentation sizing & styling
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: AGENTS.md → UI invariants
Depends on: none

Branch: 72-fix-gallery-presentation
Task file: tasks/72-fix-gallery-presentation.md
Outcome file (on completion): task-outcomes/72-fix-gallery-presentation.md
Next:
- Remove inline spacer styling in easel header and replace with a tokenized class using existing layout tokens (see design_tokens.css / UI_TOKENS_CATALOG)
- Replace hardcoded 1000×1000 canvas box with actual render dimensions and fit math
- Add CSS rules to center images, preserve intrinsic size, and enable scroll when oversized
- Verify image sizing/scrolling in export/creator views with varied canvas sizes

## Purpose
Primary canvas rendering shows wrong dimensions due to a fixed 1000×1000 viewport and inline styling. We need the right-hand canvas to reflect actual render sizes, center small images, scroll overflow for large ones, and eliminate inline CSS in favor of tokens.

## Scope
- In-scope: primary canvas row rendering/layout, easel header spacer styling, canvas slot/image CSS, view sizing logic.
- Out-of-scope: backend render pipeline, snapshot storage logic, non-gallery UI panels.

## Assumptions & constraints
- Assumption: render size state (width/height) is available to pass into the canvas view.
- Constraint: no inline CSS; use shared tokens/classes. Must respect existing zoom/pan contracts and ARIA roles/testids.

## Invariants & contracts
- Determinism: viewport math must depend only on render size and user interactions; no time-based values.
- Performance budget: avoid extra layout thrash; use existing measurement hooks only as needed.
- Error handling: graceful defaults if dimensions missing; no panics on absent snapshot URL.
- Public API surface: none (internal components only).

## Deliverables
- Code: `src/components/primary_canvas_row.rs`, `src/components/easel_runtime_header.rs`, `style/components/canvas.css`, shared layout CSS for spacer (using catalog tokens).
- Tests: unit updates for viewport sizing math and presence of classes (where feasible).
- Docs: update task outcome; changelog entry if user-facing behavior changes.

## Acceptance (verifier checklist)
- [ ] Inline CSS removed from easel header; spacer uses a tokenized class
- [ ] Canvas view uses actual render dimensions (no 1000×1000 constant); fit/center derives from current size
- [ ] Canvas/image CSS keeps intrinsic image size, centers when smaller, scrolls when larger; no width/height mutations in markup
- [ ] ARIA/testids unchanged; no new console errors in happy path

## Tasks
- [ ] Replace inline spacer with `.flex-spacer` (or existing token) and define it in shared CSS
- [ ] Plumb render width/height into `PrimaryCanvasRow` and remove `CONTENT_W/H` hardcode; recompute fit/center from real size
- [ ] Update canvas slot/image CSS to use flex centering, overflow auto, and no max sizing that mutates intrinsic dimensions
- [ ] Add/adjust unit tests for sizing helpers and header markup
- [ ] Verify scroll/center behavior manually at multiple canvas sizes
- [ ] Update docs/changelog if behavior visible to users

## Tests
- Unit:
	- `primary_canvas_row_uses_render_dims_for_view_init` — proves viewport uses supplied width/height
	- `canvas_image_keeps_intrinsic_size_class_applied` — asserts class-based sizing (if practical)
- Integration/WASM (if UI/async):
	- Manual: render 16:9 at 2560×1440 and 512×512; confirm center/scroll and data-center/zoom values reflect actual size
- Benches: none

## Edge cases
- Very large render (e.g., 5600 px long edge) — image should scroll inside slot, not resize
- Very small render (e.g., 128 px) — image centered without enlargement

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Examples (only when touched): cargo check --examples — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no (justify allows)

## Risks & mitigations
- Risk: changing view sizing breaks zoom/pan fit math → mitigate with unit tests and manual checks at multiple sizes
- Risk: CSS changes affect other canvas consumers → scope CSS to canvas slot/image classes and verify export view

## Rollback / roll-forward
- Rollback: revert canvas/header CSS and primary canvas view sizing changes to prior state
- Roll-forward: add targeted feature flag to toggle new sizing if regressions found

## Docs impact
- README.md — note corrected gallery sizing behavior (if user-visible)
- UI spec — update canvas sizing/render section if needed
- CHANGELOG.md — Unreleased: “Fix gallery canvas sizing to use actual render dimensions and remove inline styling”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow-up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored
