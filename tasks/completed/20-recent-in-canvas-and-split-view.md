# 20 — Recent-in-canvas and split view
Status: completed
Milestone: R1 (compare & iterate)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → 20; src/components/primary_canvas_row.rs; src/settings.rs
See also (completed): tasks/completed/24-settings-panel-ui.md — Show Recent in Canvas toggle; tasks/completed/23-keyboard-shortcuts-and-region-nav.md — region focus anchors
Depends on: 14-viewport-pan-zoom-and-snaps, 24-settings-panel-ui

Branch: 20-recent-in-canvas-and-split-view
Task file: tasks/20-recent-in-canvas-and-split-view.md
Outcome file (on completion): task-outcomes/20-recent-in-canvas-and-split-view.md
Next:
- None — task complete. Future R2: adjustable split ratio.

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
- [x] Recent slot appears side-by-side when enabled and container width ≥ 1100 px
- [x] Toggle reflects persisted setting (existing setting wired)
- [x] No additional renders triggered by layout changes (no render calls in layout switch)

## Tasks
- [x] Read setting and implement deterministic width-threshold layout
- [x] Ensure no extra render calls; document contract in outcome
- [x] Tests (unit: threshold constant boundary)
- [x] Docs: outcome + brief README note (optional)

## Tests
- Integration/WASM: `recent_split_layout_toggles_without_render`

## Edge cases
- No recent render: show disabled state

## Quality gates (before merge)
- Build: cargo check — PASS
- Tests: cargo test — PASS
- Lint: clippy new warnings? no new warnings introduced by this task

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
