# Outcome — Task 20: Recent-in-canvas and split view

Status: delivered
Branch: 20-recent-in-canvas-and-split-view

What changed
- PrimaryCanvasRow now enables a two-up layout (Current + Previous) when Show Recent is enabled and the container width ≥ 1100 px.
- Below the threshold, we keep a single canvas and render a small non-intrusive "Recent" chip overlay as a reminder (no extra images).
- A deterministic constant TWO_UP_THRESHOLD_PX controls the switch; no timers or randomness.
- No extra renders are triggered by layout changes; logic is purely presentational and reuses existing snapshot URLs and state.

Why
- Quick visual comparison without a manual splitter. Deterministic threshold and light DOM ensure stability.

Verification
- Build: cargo check — PASS
- Tests: cargo test — PASS (unit: threshold boundary sanity)
- Manual: toggled Show Recent; resized window around 1100 px; observed split switching without triggering new renders.

Follow-ups
- Consider exposing the split ratio in R2 and adding a WASM interaction test once the browser runner is wired for resize-driven cases.
