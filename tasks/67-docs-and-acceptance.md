# 67 — Docs and acceptance: CanvasDocument render path
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: tasks/64-render-doc-endpoint, 65-frontend-doc-transform, 66-frontend-backend-wireup
Depends on: 64/65/66 landing

Branch: 67-docs-and-acceptance
Task file: tasks/67-docs-and-acceptance.md
Outcome file: task-outcomes/67-docs-and-acceptance.md
Next:
- Update API/docs to reflect document render path
- Add acceptance checklist and golden/reference artifacts
- Ensure README/CHANGELOG capture user-facing change

## Purpose
Document the new document-based render pipeline end-to-end and codify acceptance checks so users can render multiple styled traces in one image and download it with correct colors/placement.

## Scope
- In-scope: docs updates (frontend_to_canvas_doc, south_north API, backend API), README/CHANGELOG notes, acceptance artifacts (golden PNG or sample payload), and test references.
- Out-of-scope: new code beyond doc tweaks and acceptance harness glue.

## Assumptions & constraints
- Backend/Frontend wiring completed (tasks 64–66).
- Acceptance should be runnable locally via documented commands.

## Invariants & contracts
- Docs must match implemented behavior (style/placement/replicator honored).
- Acceptance steps deterministic; no time-based artifacts.

## Deliverables
- Docs: updated API docs, README/CHANGELOG entries, possibly a new acceptance guide under docs/.
- Artifacts: sample `CanvasDocument` JSON and expected render (PNG) demonstrating two traces (stroke + points) with distinct colors/theta and placement.
- Tests: reference to existing tests that satisfy acceptance; optional script to generate the golden.

## Acceptance (verifier checklist)
- [ ] Docs clearly describe `/api/render_doc` payload/response and limits.
- [ ] frontend_to_canvas_doc reflects implemented transform and ordering.
- [ ] README/CHANGELOG note that multi-trace styling now renders correctly.
- [ ] Acceptance recipe: “create two traces (stroke+points, different colors/theta), render, download PNG shows both styles/colors, placement honored.”
- [ ] Golden/reference (PNG or hash) stored/linked for regression checks.

## Tasks
- [ ] Update `docs/api/frontend_to_canvas_doc.md`, `docs/api/south_north.md`, backend API doc for `/api/render_doc`.
- [ ] Add acceptance guide (could be a short doc) with step-by-step and expected outputs; include sample payload and PNG reference.
- [ ] Update README/CHANGELOG to announce the new render path and behavior.
- [ ] Link existing tests that cover acceptance; add a small script/command to regenerate the golden if applicable.

## Tests
- No new code tests; ensure acceptance references existing passing tests.

## Edge cases
- Keep notes about size limits and fallback to legacy path if flag disabled.

## Quality gates (fill before merge)
- Build: cargo check — PASS/FAIL (if any doc-linked code touched)
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Risk: Docs drift from behavior → cross-link to tests and sample payloads.
- Risk: Large artifacts in repo → keep golden minimal or store hashes.

## Rollback / roll-forward
- Rollback: revert doc changes.
- Roll-forward: add more FX coverage in future docs if features land.

## Docs impact
- README/CHANGELOG/API docs updated; acceptance guide added.

## Definition of Done
- [ ] Quality gates PASS (if code touched)
- [ ] Docs updated and accurate
- [ ] Outcome file authored
- [ ] Task “Next” cleared or follow-ups filed
- [ ] Acceptance recipe executable locally
