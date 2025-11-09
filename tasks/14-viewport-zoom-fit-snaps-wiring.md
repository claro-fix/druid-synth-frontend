# 14 — Viewport zoom, fit toggle & snaps wiring
Status: planned
Milestone: R1 (viewport usability)
Owner: single-agent
Related: PLAN.md → Viewport; tasks/09; IMPLEMENTATION.md section (to add) zoom math
Depends on: `src/view.rs`, persistence (zoom_snaps), existing canvas component

## Purpose
Wire user interaction (wheel, keys, double-click) to deterministic zoom/pan logic with snap traversal, fit toggle restoration, and agreed bounds for a conventional and satisfying UX.

## Scope
- Enforce zoom bounds [0.25, 6.0] everywhere (replace older [0.5, 4.0] test constants).
- Implement wheel+Ctrl smoothing using exponential factor `exp(sign(delta)*0.18*min(|delta|,4.0))`.
- Apply snaps only for `+` / `-` keys and optional rounding at interaction end when within 3% of a snap (no forced rounding during wheel).
- Double-click and `0` key toggle fit mode; leaving fit restores `pre_fit_zoom`.
- Anchor stability: use existing `zoom_at`; tests assert ≤2px world displacement tolerance.
- Persist snaps list (already), but not current zoom/fit state.

## Deliverables
- Key handlers: `+`, `-`, `0`.
- Wheel handler with Ctrl detection and smoothing logic.
- Double-click handler on canvas element.
- Updated tests for bounds, snap traversal, fit restoration, anchor stability.

## Acceptance
- Zoom never exceeds [0.25, 6.0].
- `+` advances to next snap > current; `-` to previous < current.
- Wheel+Ctrl modifies zoom smoothly; no sudden jumps; final idle (no events for debounce interval) optionally rounds only if within 3% of a snap.
- Double-click toggles fit; leaving fit restores previous zoom value (not coerced to a snap).
- Tests pass including updated clamp assertions.

## Tasks
- [ ] Update `clamp` tests in `view.rs` to new bounds.
- [ ] Implement smoothing factor in wheel handler.
- [ ] Add snap traversal using existing helpers (ensure nearest/next/prev semantics maintained).
- [ ] Add fit toggle; record `pre_fit_zoom`.
- [ ] Idle rounding logic (timeout triggered after interaction ends) within tolerance.
- [ ] Write host unit tests for snap helpers & fit; wasm integration tests for wheel + keys.

## Tests
- [ ] Unit: next/prev/nearest under duplicate & empty snaps conditions.
- [ ] Unit: fit toggle restores `pre_fit_zoom`.
- [ ] Unit: applying wheel smoothing behaves deterministically for sample deltas (snapshot test of resulting zoom values).
- [ ] Wasm: key `+` / `-` transitions; `0` toggles fit.
- [ ] Wasm: zoom_at anchor stability (cursor world point shift ≤2px).

## Edge Cases
- Empty snaps list → internal default.
- Extremely large wheel delta → clamp smoothing via min(|delta|,4.0).
- Fit entered at zoom outside bounds → clamp first, then store `pre_fit_zoom`.

## Docs impact
- README: add viewport shortcuts section.
- IMPLEMENTATION.md: add math note (zoom smoothing formula, anchor derivation).
- CHANGELOG: add Unreleased entry for viewport interaction wiring.

## Quality gates
- Build: cargo check (quick) PASS.
- Tests: cargo test (editor) PASS.
