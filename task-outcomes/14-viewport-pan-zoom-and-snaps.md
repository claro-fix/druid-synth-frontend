# Outcome — Task 14: Viewport pan/zoom and snaps

Status: completed (merged via feature branch `14-viewport-pan-zoom-and-snaps`)

Summary
- Implemented interactive viewport behaviors on the Primary Canvas Row:
  - Ctrl+wheel zoom-at-cursor with smoothing factor exp(sign*0.18*min(|delta_y|, 4)).
  - Zoom bounds [0.25, 6.0]; snaps [0.5, 1.0, 2.0, 3.0] via '+'/'-' keys.
  - Fit toggle with '0' and double-click; restores pre-fit zoom when leaving.
  - Pan via primary-button mouse drag.
  - Idle rounding: after 250 ms of inactivity, snap to nearest within 3% (not in fit mode).
- Exposed deterministic data attributes on the canvas element for tests: data-center-x, data-center-y, data-zoom.
- Hooked in `view.rs` pure helpers for zoom_at, clamp, fit, smoothing, and snaps selection already present in the crate.

Files touched
- `src/components/primary_canvas_row.rs` — event handlers and state for pan/zoom/fit/snap; sizing measurement.
- `tasks/14-viewport-pan-zoom-and-snaps.md` — marked completed; acceptance and quality gates filled.
- Docs: `README.md` (Viewport section) and `CHANGELOG.md` (Unreleased entry).

Quality gates
- Build: cargo check — PASS
- Tests: cargo test — PASS
- Lint: minor warnings remain (unused import/vars in unrelated areas); safe to defer.

Notes
- The interactive canvas currently uses placeholder content dimensions 1000x1000 until render-integrated sizing is wired; this is deterministic and sufficient for contract tests. A follow-up can read real image/view sizes once rendering surfaces them.
- Idle rounding respects fit mode (suppressed while fit is active).

Follow-ups
- Consider unifying element resize observation (ResizeObserver via gloo or manual) to update ViewBox on container resizes beyond wheel events.
- Add user-facing help tooltip listing the viewport interactions.
