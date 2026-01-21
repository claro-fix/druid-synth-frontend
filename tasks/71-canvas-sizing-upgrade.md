# 71 — Canvas sizing upgrade
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Depends on: 69-fix-api-style-construction

Branch: 71-canvas-sizing-upgrade
Task file: tasks/71-canvas-sizing-upgrade.md
Outcome file (on completion): task-outcomes/71-canvas-sizing-upgrade.md

Next:
- Implement orientation selector (Square, Portrait, Landscape) that filters available aspect ratios.
- Add aspect ratio selector with the catalog below; no banners/ultra-wide formats.
- Use existing size presets as the long edge; compute the other edge from the ratio (keep square equal). Presets: 128, 256, 512, 768, 1024, 1400, 1920, 2560, 3840, 4096, 5120, 5600.
- Allow non-square canvases end-to-end; remove the square-only hint and keep the checkerboard toggle functional.
- Update the Canvas panel UI (Yew) in the `panel-export` / `canvas-settings` section; adjust ARIA/labels/hints accordingly.
- Keep ratio locked when users edit width/height (unless we add an explicit unlock). Validate 12..5600 px; disable render/export on invalid.
- Add tests for ratio math, preset scaling, validation, and non-square serialization.

## Aspect ratio catalog
- Square: 1:1
- Portrait: 4:5, 3:4, 2:3, 9:16, golden tall (1:1.618), 5:7
- Landscape: 5:4, 4:3, 3:2, 16:9, golden wide (1.618:1), 7:5

## Dimension rules
- Orientation → filters ratios.
- Scale preset is the long edge: Portrait → height=preset; Landscape → width=preset; Square → both.
- Compute the short edge by applying the ratio and rounding to nearest px.
- Manual width/height edit recomputes the paired edge to maintain the chosen ratio; reject/flag values outside 12..5600.

## Acceptance
- Orientation selector present; ratio list filtered by orientation.
- Ratio selector uses the catalog above only.
- Scale preset scales the long edge and derives the other edge; square stays equal.
- Width/height reflect computed values; invalid inputs are caught (12..5600) and block render/export.
- Hint updated to state non-square is preserved; checkerboard toggle intact.
- Non-square dimensions propagate to render payloads (no min-clamp to square).
- Tests cover ratio math, preset scaling, validation, and serialization.

## Audit / touch points
- Canvas panel UI: [src/components/canvas_settings_section.rs](src/components/canvas_settings_section.rs) — current presets, width/height inputs, checkerboard toggle, and square-only hint; will host orientation/aspect controls and hint change.
- Split layout sync: [src/components/split_layout.rs#L90-L153](src/components/split_layout.rs#L90-L153) — syncs `doc.canvas_size` and forces `placement.output_size` to `min(width,height)`; needs review to preserve non-square output and decide whether to keep min() or orientation-aware scaling.
- Canvas store defaults: [src/components/canvas_store.rs](src/components/canvas_store.rs) — default document and placement sizes initialized as square; update for orientation/aspect defaults.
- Canvas store defaults: [src/components/canvas_store.rs](src/components/canvas_store.rs) — default document and placement sizes initialized as square; set default to Square 1:1 at 512 px.
- Render assembly/hash: [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs) — consumes `canvas_size`; ensure new dimensions flow through hashes/payload without clamping assumptions in tests.
- Orchestrator wiring/tests: [src/render_orchestrator/orchestrator.rs](src/render_orchestrator/orchestrator.rs) and [tests/domain_mode_render_download.rs](tests/domain_mode_render_download.rs) — check any size assumptions and update fixtures if they assume square.
- Validation bounds: [src/scale_validation.rs](src/scale_validation.rs) (SCALE_MIN/SCALE_MAX) used by canvas inputs; keep 12..5600 enforcement aligned.

## Purpose
Expose flexible, orientation-aware canvas sizing with rational aspect selection scaled by existing size presets, supporting common social/poster image formats without forcing square outputs.

## Scope
- In-scope: Canvas settings UI (Yew component in the Export/Canvas panel), aspect/orientation selection, size preset integration, ARIA/labels/help text, serialization of non-square sizes.
- Out-of-scope: Banner/ultra-wide ratios, new download formats, persistence changes, or WASM viewport fitting logic.

## Acceptance
- Users can choose orientation (Square/Portrait/Landscape) then pick an aspect ratio from common social/poster options; ratios apply to both width and height fields.
- Size preset dropdown scales the chosen aspect ratio rationally (no baked absolute defaults beyond the preset list).
- Non-square dimensions are respected end-to-end (no auto-square clamping); checkerboard/background toggle remains functional.
- UI labels/ARIA describe the new flow; hint text no longer claims renders are forced square.

## Tests
- Unit/UI tests updated or added to assert: aspect ratio selection updates width/height consistently with presets; non-square values survive serialization.
- Existing render/export tests remain green.

## Quality gates
- Build: cargo check — pending
- Tests: cargo test — pending

## Risks & mitigations
- Risk: legacy assumption that min(width,height) is used; mitigate by removing/adjusting hint and ensuring non-square sizes flow through payloads.
- Risk: confusing dual scaling (aspect vs preset); mitigate with clear labels and orientation defaults.

## Notes
- Work rationally (ratios first, then scale) rather than hardcoded dimension pairs.
- Keep the preset list limited to common social/poster/artwork/thumbnails; omit banners/oblong formats for now.
