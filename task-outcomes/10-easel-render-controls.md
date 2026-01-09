# Outcome — Task 10: Easel render controls

Summary
- Implemented Easel toolbar controls for Render, Download, and Zoom (runtime header).
- Render button triggers `RenderTrigger::ExplicitUserRequest` and respects current render policy (disabled in Auto/Debounced as intended).
- Download saves the latest rendered PNG using the most recent object URL; uses a temporary filename `<label>_<size>.png` (spaces → '-') pending Task 17’s resolver.
- Zoom controls (+/−, 100%, Fit) update only the view state via `view::apply_zoom` (center/zoom), not the render size. Bounds [0.25, 6.0]. Fit toggles and restores pre-fit zoom.

Changes
- `src/components/easel_runtime_header.rs`: Added Download and Zoom buttons; extended props with callbacks (`on_download`, `on_zoom_in`, `on_zoom_out`, `on_zoom_reset_100`, `on_zoom_fit_toggle`).
- `src/components/split_layout.rs`: Implemented the download handler (object URL + anchor download) and zoom handlers (invoking `view::apply_zoom`). Passed callbacks into the header.
- `CHANGELOG.md`: Documented Task 10.

Acceptance (verifier checklist)
- [x] Render button triggers a manual render (explicit trigger path; policy-aware disable when auto).
- [x] Download button saves the current image with a resolved filename (simple `<label>_<size>.png` for now).
- [x] Zoom +/− and 100%/Fit update view state only; canvas pixels/render size unchanged.

Quality gates
- Build: PASS
- Tests: PASS (73 unit tests passed; integration harnesses compiled with 0 failures in this slice)
- Lint: No new issues targeted here (some warnings remain from earlier work; non-blocking).

Notes / Rationale
- Determinism maintained: zoom affects only view math; export filename deterministic given current label/size.
- Kept download logic minimal and safe; avoids URL revocation issues by using orchestrator cache and a transient anchor.

Follow-ups
- Task 17: Replace the temporary filename with the deterministic resolver and add wasm tests for download behavior.
- Task 14: Add wasm interaction tests asserting canvas data-attrs after toolbar zoom operations.
