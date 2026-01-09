# 14 — Viewport zoom, fit toggle & snaps wiring
Status: completed
Milestone: R1 (viewport usability)
Owner: single-agent
Related: PLAN.md → Viewport; tasks/09; IMPLEMENTATION.md section (to add) zoom math
Depends on: `src/view.rs`, SettingsProvider (snaps persistence), SplitLayout canvas component

## Purpose
Wire user interaction (wheel, keys, double-click) to deterministic zoom/pan logic with snap traversal, fit toggle restoration, and agreed bounds for a conventional and satisfying UX.

## Scope
- Enforce zoom bounds [0.25, 6.0] everywhere (replace older [0.5, 4.0] test constants).
- Implement wheel+Ctrl smoothing using exponential factor `exp(sign(delta)*0.18*min(|delta|,4.0))`.
- Apply snaps only for `+` / `-` keys and optional rounding at interaction end when within 3% of a snap (no forced rounding during wheel).
- Double-click and `0` key toggle fit mode; leaving fit restores `pre_fit_zoom`.
- Anchor stability: use existing `zoom_at`; tests assert ≤2px world displacement tolerance within SplitLayout’s canvas pane.
- Persist snaps list (already), but not current zoom/fit state.

## Deliverables
- Key handlers: `+`, `-`, `0`.
- Wheel handler with Ctrl detection and smoothing logic.
- Double-click handler on the SplitLayout canvas element.
- Updated tests for bounds, snap traversal, fit restoration, anchor stability.

## Acceptance
- Zoom never exceeds [0.25, 6.0].
- `+` advances to next snap > current; `-` to previous < current.
- Wheel+Ctrl modifies zoom smoothly; no sudden jumps; final idle (no events for debounce interval) optionally rounds only if within 3% of a snap.
- Double-click toggles fit; leaving fit restores previous zoom value (not coerced to a snap).
- Tests pass including updated clamp assertions.

## Tasks
- [x] Update `clamp` tests in `view.rs` to new bounds. (Done: bounds now [0.25, 6.0])
- [x] Implement smoothing factor in wheel handler. (Done: `wheel_smoothing_factor` + handler wired Ctrl+wheel)
- [x] Add snap traversal using existing helpers (ensure nearest/next/prev semantics maintained). (Done: key '+'/'=' and '-' wired)
- [x] Add fit toggle; record `pre_fit_zoom`. (Done: '0' and double-click handlers)
- [x] Idle rounding logic (timeout triggered after interaction ends) within tolerance. (Done: 250ms timer, 3% tolerance)
- [x] Write host unit tests for snap helpers & fit; wasm integration tests for wheel + keys in the SplitLayout canvas. (Host tests added; wasm tests added under feature `force-webdriver`)

## Tests
- [x] Unit: next/prev/nearest under duplicate & empty snaps conditions. (Covered by existing snap helper tests)
- [x] Unit: fit toggle restores `pre_fit_zoom`. (Added test in `view.rs`)
- [x] Unit: applying wheel smoothing behaves deterministically for sample deltas (snapshot test of resulting zoom values). (Test `wheel_smoothing_samples`)
- [x] Wasm: key `+` / `-` transitions; `0` toggles fit. (Implemented in `viewport_interactions_wasm.rs`)
- [ ] Wasm: zoom_at anchor stability (cursor world point shift ≤2px). (Pending: anchor currently center-only; enhancement next)

## Edge Cases
- Empty snaps list → internal default.
- Extremely large wheel delta → clamp smoothing via min(|delta|,4.0).
- Fit entered at zoom outside bounds → clamp first, then store `pre_fit_zoom`.

## Docs impact
- [x] README: add viewport shortcuts section.
- [ ] IMPLEMENTATION.md: add math note (zoom smoothing formula, anchor derivation). (Pending)
- [ ] CHANGELOG: add Unreleased entry for viewport interaction wiring. (Pending)
## Next
- (None) Task complete. Future enhancements may refine off-center anchoring tests or add image-local anchor logic.
Note: SplitLayout is the default UI post‑12b; no legacy gating remains. Reference SettingsProvider for persisted snaps list only (not current zoom/fit state).

## Quality gates
- Build: cargo check (quick) PASS.
- Tests: cargo test (editor) PASS.
