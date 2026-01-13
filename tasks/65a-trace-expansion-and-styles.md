# 65a — Trace expansion and styles
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: 65-frontend-doc-transform (epic), 65b-replicator-k-ghost, 65c-ordering-and-serialization
Depends on: none

Branch: 65a-trace-expansion-and-styles
Task file: tasks/65a-trace-expansion-and-styles.md
Outcome file: task-outcomes/65a-trace-expansion-and-styles.md
Next:
- Map activations/mute/visibility into trace inclusion
- Convert trace styles to CanvasDocument entries (stroke/fill/blend/placement)
- Add unit tests for style/theta mapping and defaults/clamps

## Purpose
Implement the core trace→entry expansion: take layers/traces with activation and visibility state and emit `CanvasDocument` entries with correct theta, style, fill/stroke/blend, placement, and defaults. This forms the foundation before Replicator duplication and ordering.

## Scope
- In-scope: activation/mute handling; style mapping (stroke/fill/opacity/blend/background); placement passthrough; defaults/clamps (stroke_width >= 0; points fill from stroke color); minimal helper exposure for tests.
- Out-of-scope: Replicator duplication (65b); ordering/hash/serialization (65c); orchestrator wiring (66).

## Assumptions & constraints
- Trace inputs provide theta/spec and style fields already parsed from UI state.
- Negative stroke width clamped to 0; stroke_width=0 means no stroke.
- Points mode always assigns fill color (stroke color, alpha=1) even if fill unset.

## Invariants & contracts
- Deterministic: same inputs → same entries; no randomization.
- Visibility: muted/inactive traces excluded from entries.
- Placement: offsets/rotation preserved in each entry; no additional transforms applied here.

## Deliverables
- Code: expansion helper(s) (e.g., `render_orchestrator/payload.rs`) producing entries without Replicator duplication.
- Tests: unit tests covering activation/mute filtering, stroke/fill/blend mapping, theta carry-through, placement passthrough, stroke_width clamp, points fill default.
- Docs: note implemented portion in `docs/api/frontend_to_canvas_doc.md`.

## Acceptance (verifier checklist)
- [ ] Muted/inactive traces are omitted; active traces produce entries with correct theta.
- [ ] Stroke/fill/opacity/blend are mapped as per UI state; stroke_width clamped at 0.
- [ ] Points mode yields fill color even when fill unset; stroke-only traces emit stroke as expected.
- [ ] Placement offsets/rotation make it into entry placement.
- [ ] Unit tests cover style mapping, clamp, activation filtering.

## Tasks
- [ ] Implement expansion helper from layer+trace state to base entries (no Replicator yet).
- [ ] Map styles: stroke/fill/opacity/blend/background; clamp stroke_width; apply points fill rule.
- [ ] Preserve theta/spec and placement in entries.
- [ ] Add unit tests for activation filtering, style mapping, theta/placement passthrough, stroke_width clamp.
- [ ] Update docs/frontend_to_canvas_doc.md to mark trace expansion implemented.

## Tests
- `expands_active_traces_with_styles`
- `clamps_negative_stroke_width`
- `points_mode_sets_fill_from_stroke`
- `inactive_trace_is_skipped`

## Edge cases
- stroke_width < 0 → clamp to 0.
- stroke_width = 0 → stroke omitted.
- Fill absent in points mode → derive fill from stroke color with alpha=1.
- Missing blend → default to existing renderer default.

## Quality gates (fill before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Risk: style field mismatch with shared types → cross-check `docs/api/frontend_to_canvas_doc.md` and `pf_synth_shared` structs.
- Risk: hidden defaults diverge from backend → document defaults and add tests.

## Rollback / roll-forward
- Rollback: revert expansion helper; legacy params path remains.
- Roll-forward: feed entries into Replicator duplication (65b) and ordering/hashing (65c).

## Docs impact
- Update frontend_to_canvas_doc implemented status for base expansion.

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs updated
- [ ] Outcome file authored
- [ ] Task “Next” cleared or follow-ups filed