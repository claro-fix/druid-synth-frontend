# 71 — Canvas sizing upgrade
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Depends on: 69-fix-api-style-construction

Branch: 71-canvas-sizing-upgrade
Task file: tasks/71-canvas-sizing-upgrade.md
Outcome file (on completion): task-outcomes/71-canvas-sizing-upgrade.md

Next:
- Add a fundamental canvas orientation selector (Square, Portrait, Landscape) and derive aspect ratios from it.
- Provide an aspect-ratio picker with common social/poster ratios (e.g., 1:1, 4:5, 3:4, 9:16, 16:9, 3:2, golden ratio) — avoid banners/ultra-wide formats for now.
- Keep dimensions rational until scaled: aspect ratio is applied, then scaled by the existing size dropdown (e.g., 128, 256, 512, 768, 1024, 1400, 1920, 2560, 3840, 4096, 5120, 5600).
- Allow non-square canvases; post-render Cartesian transforms may offset layers/traces, so arbitrary width/height must be preserved.
- Update the Canvas panel UI (Yew) as the primary touchpoint — starting point is the current markup under `data-testid="panel-export"` / `data-testid="canvas-settings"` shown in the provided HTML snippet.
- Ensure checkerboard/background toggle still works and messaging clarifies that rendering no longer forces square (remove or adjust "Rendering stays square" hint).
- Document the new sizing flow (orientation + aspect + scale) and update tests/ARIA labels as needed.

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
