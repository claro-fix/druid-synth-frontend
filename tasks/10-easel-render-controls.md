# 10 — Easel render controls
Status: planned
Milestone: R1 (core authoring)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → 10-easel-render-controls; src/components/{primary_canvas_row.rs,easel_runtime_header.rs}; src/render_orchestrator.rs; src/view.rs
See also (completed): tasks/completed/23-keyboard-shortcuts-and-region-nav.md — global render/save shortcuts; tasks/completed/24-settings-panel-ui.md — export pattern hint and settings wiring
Depends on: 07-render-orchestrator-debounce-and-stale-drop, 08-render-trigger-policy-and-user-controls

Branch: 10-easel-render-controls
Task file: tasks/10-easel-render-controls.md
Outcome file (on completion): task-outcomes/10-easel-render-controls.md
Next:
- Add Render, Download, Zoom controls to the Easel header/toolbar
- Wire Render to orchestrator (manual trigger); respect policy for auto paths
- Implement zoom in view math (no canvas pixel changes)

## Purpose
Expose core controls for rendering and downloading from the Easel, and provide zoom controls that affect view state only (not render size), aligning with the plan’s early authoring loop.

## Scope
- In-scope:
  - Render button: triggers explicit render via orchestrator
  - Download button: requests current image (object URL) and downloads with current filename pattern
  - Zoom controls: +/- and 100%/Fit toggles; affect `ViewBox` only
- Out-of-scope:
  - Advanced export formats; DPI metadata (Task 18)
  - History interactions (Task 23–26)

## Assumptions & constraints
- Assumption: Orchestrator exposes `RenderTrigger::ExplicitUserRequest`
- Constraint: Zoom bounds [0.25, 6.0]; snaps later per task 14
- Constraint: Download uses deterministic filename resolver (Task 17)

## Invariants & contracts
- Determinism: Downloads use stable resolver; view zoom does not change render hash
- Performance budget: O(1) per control; no extra allocations beyond URL handling
- Public API surface: none

## Deliverables
- Code: Easel controls in header/toolbar; resolver hook for download; view zoom helpers
- Tests: wasm integration for button actions and zoom attribute changes
- Docs: README/CHANGELOG entries

## Acceptance (verifier checklist)
- [ ] Render button triggers a manual render
- [ ] Download button saves the current image with resolved filename
- [ ] Zoom +/− and 100%/Fit update view state only; canvas pixels unchanged

## Tasks
- [ ] Add controls to Easel header/toolbar
- [ ] Wire Render to orchestrator (explicit)
- [ ] Implement Download using current object URL; hook filename resolver
- [ ] Add view zoom handlers (use `ViewBox`); clamp to [0.25,6.0]
- [ ] Tests (wasm): click triggers; zoom attributes update
- [ ] Docs: README and CHANGELOG

## Tests
- Integration/WASM:
  - `render_button_triggers_manual`
  - `download_button_saves_with_resolved_name`
  - `zoom_controls_update_view_attrs`

## Edge cases
- Missing current image URL: disable Download or show toast
- Zoom at bounds: buttons clamp without error

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Broken downloads: ensure URL presence; toast fallback
- Policy conflicts: respect policy for auto paths; manual always triggers

## Rollback / roll‑forward
- Rollback: hide controls; no behavior change elsewhere
- Roll‑forward: add keyboard shortcuts and status badges

## Docs impact
- README.md — Easel controls
- CHANGELOG.md — Unreleased: “Add Easel render/download/zoom controls”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored

## Cross-links
- Task 23 — Keyboard shortcuts & region navigation: Global render/save shortcuts and focus patterns relevant to toolbar actions.
- Task 24 — Settings Panel UI: Export pattern hint and settings wiring that the Download action should respect.
