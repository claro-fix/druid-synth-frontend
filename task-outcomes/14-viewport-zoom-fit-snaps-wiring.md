## Outcome: Task 14 — Viewport zoom, fit toggle & snaps wiring

Scope
- Wire deterministic viewport interactions on the SplitLayout canvas: Ctrl+wheel smoothing, snap traversal with +/- keys, fit toggle with '0' and double-click, idle rounding, and precise cursor anchoring.

Key changes
- `src/view.rs`: Added `wheel_smoothing_factor`, updated clamp tests to [0.25, 6.0], unit tests for snaps, fit restore, smoothing.
- `src/components/split_layout.rs`: Canvas element with data attributes; handlers for wheel/keys/double-click; idle rounding Timer; precise anchor from bounding rect + clientX/Y; clamped to bounds.
- `tests/viewport_interactions_wasm.rs`: Feature-gated browser tests for key snaps, fit toggle, Ctrl+wheel behavior, idle rounding; anchor stability test (≤2px drift).
- Docs: `AGENTS.md` viewport contract; `README.md` feature bullet; `IMPLEMENTATION.md` Task 14 interaction details.
- Tooling: Enabled `web-sys` DomRect feature.

Contracts upheld
- Determinism: Pure math in `view.rs`; DOM-dependent anchoring has a deterministic fallback and clamped coordinates.
- Performance: Minimal allocations; timers only in UI event path; no hot-loop changes.
- API stability: Internal only; no public API breakage.

Quality gates
- Build PASS; native tests PASS; wasm tests compile and gated via `force-webdriver`.

Notes/Next
- Optional: Extend anchoring to image-local coordinates if the canvas displays offsets; add more granular wasm tests for off-center anchor positions.
