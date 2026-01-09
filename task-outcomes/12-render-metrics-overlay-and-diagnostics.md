# Task 12 – Render Metrics Overlay & Diagnostics

Date: 2025-11-09

Summary
- Implemented a live render metrics overlay and extended orchestrator metrics with a rolling latency window (cap 20) and average latency.
- Added UI toggles (keyboard: `M`) to show/hide the overlay.
- Augmented unit tests to cover latency window capping and average calculation; added a simple overlay render test.
- Verified build and tests for the editor crate.

Changes
- `src/render_orchestrator.rs`
  - Metrics: added `latency_window: Vec<u32>` and `average_latency(&OrchestratorMetrics) -> Option<f32>`.
  - Logic: push latency into the window on `complete`, draining oldest entries to maintain a cap of 20.
  - Tests: `latency_window_caps_and_averages` verifies window size, sample retention, and average.
- `src/components/render_metrics_overlay.rs` (new)
  - Overlay component polling `global_metrics_snapshot()` every ~300ms.
  - Displays: `total_requests`, `executed`, `dropped_stale`, `skipped_hash_match`, `last_latency_ms`, `avg latency`, `in_flight`, and policy name.
  - Visibility toggle via the `M` key; optional `initially_visible` prop.
  - Tests: basic server-side render assertions for hidden/visible states and field labels.
- `src/components/mod.rs`
  - Export `render_metrics_overlay` module.
- `src/components/split_layout.rs`
  - Mounted overlay when Easel page is active, with container prepared for absolute positioning.

Acceptance Criteria Coverage
- Rolling latency window with average: Implemented and tested.
- Overlay displays key metrics and updates deterministically via snapshot polling: Implemented.
- Toggle control (keyboard `M`): Implemented. (On-canvas icon/button can be added in a later polish task.)
- Unit tests: Added for core metrics behavior and overlay visibility.
- Determinism: No wall-clock in tests; overlay polling is UI-only.

Quality Gates
- Build: PASS
- Tests: PASS
- Lint/Clippy: Not run in this pass; no new warnings expected.

Notes / Next
- Styling: Add small CSS to position `.metrics-overlay` top-right with a subtle background and monospace digits.
- Optional fields: If we later expose a truncated render hash or debounce/max-wait values in the snapshot, we can display them here.
- Future refactor: Replace thread-local snapshot with a proper context/provider once new UI state is unified.
