# 20 — Recent-in-canvas and split view
Status: planned
Milestone: R1 (compare & iterate)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → 20; src/components/primary_canvas_row.rs; src/settings.rs
See also (completed): tasks/completed/24-settings-panel-ui.md — Show Recent in Canvas toggle; tasks/completed/23-keyboard-shortcuts-and-region-nav.md — region focus anchors
Depends on: 14-viewport-pan-zoom-and-snaps, 24-settings-panel-ui

Branch: 20-recent-in-canvas-and-split-view
Task file: tasks/20-recent-in-canvas-and-split-view.md
Outcome file (on completion): task-outcomes/20-recent-in-canvas-and-split-view.md
Next:
- Show recent render in-canvas when space allows; split view toggle

## Purpose
Enable quick comparison by viewing the most recent prior render alongside the current one when the canvas is wide enough.

## Scope
- In-scope:
  - Toggle setting “Show Recent in Canvas”
  - Auto layout: side-by-side when width passes threshold; otherwise overlay chip
  - Deterministic split ratio and thresholds
- Out-of-scope:
  - Manual splitter control

## Assumptions & constraints
- Assumption: Previous render URL available via history/orchestrator
- Constraint: No extra renders; reuse existing textures/URLs

## Invariants & contracts
- Determinism: Thresholds and ratios are constants; no randomness
- Performance budget: one extra draw/image element when active
- Public API surface: none

## Deliverables
- Code: layout and toggle wiring
- Tests: wasm for layout switching and attribute presence
- Docs: README Canvas compare

## Acceptance (verifier checklist)
- [ ] Recent image appears side-by-side when enabled and wide enough
- [ ] Toggle reflects persisted setting
- [ ] No additional renders triggered by layout changes

## Tasks
- [ ] Read setting and implement layout logic
- [ ] Ensure no extra render calls; document contract
- [ ] Tests (wasm)
- [ ] Docs

## Tests
- Integration/WASM: `recent_split_layout_toggles_without_render`

## Edge cases
- No recent render: show disabled state

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Layout thrash: throttled resize observer

## Rollback / roll‑forward
- Rollback: disable feature flag
- Roll‑forward: slider split ratio in R2

## Docs impact
- README.md — Compare mode
- CHANGELOG.md — Unreleased: “Split view with recent render”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored

## Cross-links
- Task 24 — Settings Panel UI: “Show Recent in Canvas” persistence and default.
- Task 23 — Keyboard shortcuts & region navigation: Consistent focus anchors across layout changes.
