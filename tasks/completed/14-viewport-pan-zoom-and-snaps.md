# 14 — Viewport pan/zoom and snaps
Status: completed
Milestone: R1 (canvas interaction)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → 14; src/view.rs; src/components/primary_canvas_row.rs; USER_STORIES.md (Viewport)
See also (completed): tasks/completed/23-keyboard-shortcuts-and-region-nav.md — zoom keys and region focus; tasks/completed/24-settings-panel-ui.md — zoom snaps normalization and persistence
Depends on: 10-easel-render-controls, 12-split-layout-shell

Branch: 14-viewport-pan-zoom-and-snaps
Task file: tasks/14-viewport-pan-zoom-and-snaps.md
Outcome file (on completion): task-outcomes/14-viewport-pan-zoom-and-snaps.md
Next:
- Implement smooth zoom (Ctrl+wheel), pan, and snap-to zoom levels with fit toggle
- Add unit tests for view math (`zoom_at_math_contract`, `clamp_bounds`) and wasm tests for idle snap + fit toggle
- Update README (Viewport) and CHANGELOG (Unreleased)

## Purpose
Deliver a responsive canvas interaction model with panning, cursor-centric zoom, snaps, and fit behavior consistent with the contract.

## Scope
- In-scope:
  - Pan via mouse drag (space+drag optional) and touch
  - Zoom via Ctrl+wheel with exponential scale; +/- keys
  - Snap rounding after idle; fit toggle on double-click/0
- Out-of-scope:
  - Multi-touch pinch initially (optional follow-up)

## Assumptions & constraints
- Assumption: ViewBox represents the current center/zoom and clamps within bounds
- Constraint: Zoom bounds [0.25, 6.0]; snaps default [0.5,1.0,2.0,3.0]

## Invariants & contracts
- Determinism: Input mapping fixed; idle snap at 250 ms
- Performance budget: math-only; CSS transforms; no re-render storm
- Public API surface: helpers in `view.rs` (`zoom_at`, `clamp`, `fit_toggle`)

## Deliverables
- Code: view math and event wiring for canvas
- Tests: unit for math helpers; wasm for attribute changes and snap rounding
- Docs: README Viewport

## Acceptance (verifier checklist)
- [x] Ctrl+wheel zoom centers on cursor; obeys bounds
- [x] Idle rounding to nearest snap after 250 ms
- [x] Fit toggle toggles between fit and last zoom

## Tasks
- [ ] Implement helpers in `view.rs`
- [ ] Wire events in `primary_canvas_row.rs`
- [ ] Add idle rounding timer; configurable snaps from settings
- [ ] Tests (unit + wasm)
- [ ] Docs

## Tests
- Unit: `zoom_at_math_contract`, `clamp_bounds`
- Integration/WASM: `snap_rounding_after_idle`, `fit_toggle_persists_last_zoom`

## Edge cases
- Very large/small canvases: fit computes deterministically

## Quality gates (to be filled before merge)
- Build: cargo check — PASS
- Tests: cargo test — PASS
- Lint: clippy new warnings? yes (non-blocking; minor unused warnings)

## Risks & mitigations
- Wheel delta variability: normalize with min(|delta_y|, 4.0)

## Rollback / roll‑forward
- Rollback: disable wheel handler
- Roll‑forward: pinch support

## Docs impact
- README.md — Viewport section
- CHANGELOG.md — Unreleased: “Viewport with pan/zoom/snaps”

## Definition of Done
- [x] Quality gates PASS
- [x] Tests added/updated and green
- [x] Docs/CHANGELOG updated
- [x] Outcome file authored with summary/rationale
- [x] Task “Next” cleared or converted to follow‑up task(s)
- [x] `cargo test` completes within 3 minutes and fewer than two tests are ignored

## Cross-links
- Task 23 — Keyboard shortcuts & region navigation: Zoom keys, focus rules, and region movement behaviours.
- Task 24 — Settings Panel UI: Zoom snaps parsing/normalization and persistence contract.
