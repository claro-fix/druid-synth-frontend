# Outcome — 10: Easel render controls

Summary
- Added Download and Zoom controls to the Easel header (runtime variant).
- Render button already wired to orchestrator explicit trigger; toolbar now exposes manual render, save snapshot, download, and zoom.
- Zoom handlers update only view state (center/zoom) via `view::apply_zoom`; canvas pixels unchanged. Bounds [0.25, 6.0]. Fit toggle stores/restores pre-fit zoom.
- Download uses latest render object URL and resolves filename as `<label>_<size>.png` (spaces → '-') for now; will hook full resolver in Task 17.

Files
- components/easel_runtime_header.rs — props extended with callbacks; UI buttons added.
- components/split_layout.rs — wired callbacks: download and zoom behavior, passed into header.

Quality gates
- Build: PASS
- Tests: PASS (no new wasm tests added in this slice; to be added alongside Task 14 interactions or Task 17 export resolver tests).
- Lint: unchanged (warnings may remain from prior tasks).

Next
- Task 17: Replace simple filename with deterministic resolver and add wasm test for download.
- Task 14: Integrate snaps and idle rounding with toolbar zoom when view module evolves; add wasm tests for canvas data attributes.
