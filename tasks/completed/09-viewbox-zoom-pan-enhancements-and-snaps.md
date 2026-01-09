# 09 — ViewBox zoom/pan enhancements & snaps
Status: planned
Milestone: R1 (viewport usability)
Owner: single-agent
Related: PLAN.md → Viewport & Interaction; IMPLEMENTATION.md → 09; AGENTS.md → Pan/zoom contract
Depends on: existing view logic, 05 (persistence)

## Purpose
Refine viewport interaction to provide deterministic zoom snapping, improved cursor-centric zoom smoothness, fit toggle behavior, and history integration hooks (future Task: view-state-history).

## Scope
- Extend `ViewBox` (in `src/view.rs` or module) with zoom snaps list and helpers: next_snap(), prev_snap(), nearest_snap().
- Implement double-click fit toggle semantics (already partly defined): store fit state; when leaving fit restore last explicit zoom.
- Enhance `zoom_at(cursor, delta)` to apply smoothing and bounds clamp respecting zoom snaps when Ctrl key pressed.
- Persist zoom snaps under key `zoom_snaps` (already defined) and active zoom + fit mode (optional; or just rely on runtime state for now; persist only snaps list).
- Provide keyboard shortcuts: `+` / `-` traverse snaps; `0` fit toggle; document and test (feature gated if conflicts).

## Deliverables
- Updated view math helpers.
- UI event wiring (wheel with Ctrl, key handlers).
- Snap traversal functions & integration.
- Tests for snap traversal and fit toggle restoration.

## Acceptance
- Zoom snaps list loaded from persistence defaults (e.g., [0.5, 1.0, 2.0, 3.0]).
- Pressing `+` increases zoom to next snap > current; `-` decreases.
- Cursor-centric zoom with Ctrl retains focal point within tolerance (object stays within ~2px of previous cursor-relative position in test harness).
- Double-click toggles fit; leaving fit restores previous explicit zoom value (not a snap if between).
- Bounds respected: never exceed [0.25, 6.0].

## Tasks
- [ ] Add snaps list retrieval from persistence; parse CSV or JSON array (design decision: use JSON array of numbers).
- [ ] Extend ViewBox with fields: `snaps: Vec<f32>`, `fit_mode: bool`, `pre_fit_zoom: f32`.
- [ ] Implement `apply_zoom(new_zoom, anchor)` with clamps & recording pre-fit zoom when entering fit.
- [ ] Implement snap navigation helpers and integrate with key events.
- [ ] Update wheel handler to use `zoom_at` smoothing (maybe scale delta by 0.1) & apply anchor logic.
- [ ] Add double-click handler toggling fit mode.
- [ ] Write tests: snap traversal, fit toggle restoration, anchor stability (simulate zoom_at at center vs offset).
- [ ] Update IMPLEMENTATION.md section 09 with design math notes (anchor transform formula).

## Tests
- [ ] Unit: snaps parsing (valid, invalid -> fallback defaults).
- [ ] Unit: next/prev/nearest snap logic edge boundaries.
- [ ] Integration (wasm): simulate key presses for +, -, 0; assert zoom transitions.
- [ ] Integration: fit toggle round-trip retains prior zoom.
- [ ] Integration: zoom_at anchor stability (element bounding box remains stable within tolerance).

## Edge Cases
- Duplicate snaps: deduplicate & sort ascending deterministically.
- Empty snaps list: fallback to internal default.
- Pre-fit zoom out of bounds when restoring: clamp before applying.

## Dependencies
- Persistence of snaps (Task 05).

## Rollback
- Remove snaps logic; revert handlers to previous simple zoom.

## Notes
- Keep float comparisons tolerant (epsilon ~1e-4) for tests.

## Docs impact
- README.md: Expand viewport section with snap usage and shortcuts.
- pf_synth_preset_editor_frontend_spec.md: Add zoom snap list semantics & fit toggle rules.
- AGENTS.md: Confirm pan/zoom contract referencing snaps & updated double-click behavior.
- CHANGELOG.md: Unreleased: "Enhanced viewport with zoom snaps, fit toggle restoration, and improved cursor-centric zoom." 
