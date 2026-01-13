# 64b — Backend CanvasDocument render implementation
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: 64-render-doc-endpoint (epic), 64a-render-doc-endpoint-api, 64c-backend-docs-and-errors
Depends on: 64a-render-doc-endpoint-api

Branch: 64b-backend-canvas-render
Task file: tasks/64b-backend-canvas-render.md
Outcome file: task-outcomes/64b-backend-canvas-render.md
Next:
- Implement CanvasDocument → south_north CanvasEntry conversion (layers, styles)
- Wire rendering to existing raster/export pipeline returning PNG bytes
- Add tests covering multi-trace docs, colors, blend modes

## Purpose
Deliver the functional backend path for `/api/render_doc`: parse a validated `CanvasDocument`, map layers/entries into south_north `CanvasEntry` inputs, and return a rendered PNG consistent with the existing params-based renderer.

## Scope
- In-scope: conversion from shared `CanvasDocument` to south_north canvas inputs; invoking renderer; encoding PNG response; honoring include_label; zoom/size handling identical to params path; basic timing/logging if already present.
- Out-of-scope: API contract/stub (64a), frontend wiring (66), docs/error wording (64c except inline comments).

## Assumptions & constraints
- `CanvasDocument` fields (theta, style) map 1:1 to south_north `CanvasEntry` and `StyleSpec` as documented.
- Size caps already validated in 64a; here we assume validated input but still guard panics.
- Deterministic renderer; no streaming; PNG output only.

## Invariants & contracts
- Determinism: rendering output depends solely on document, size, include_label; no wall-clock.
- Memory hygiene: revoke object URLs handled on frontend; backend ensures no leaks and bounded allocations.
- Fit to existing renderer: use same scale/clamp rules as params renderer.

## Deliverables
- Code: conversion function(s) and handler implementation returning PNG bytes for `/api/render_doc`.
- Tests: backend integration/unit tests covering multi-layer docs, color propagation, blend modes, theta overrides.
- (Optional) small benchmark or log to ensure path is not slower than params path for comparable inputs.

## Conversion details
- Map `CanvasDocument.entries` → `CanvasEntry` preserving order (layer → trace → replica).
- Style mapping: stroke_color/width → stroke; fill_color → fill; point_size → point radius; blend → south_north blend enum; opacity respected; unknown blend → validation error (400) surfaced via 64c.
- Placement mapping: `placement.offset_x/y`, `rotation_deg`, `scale` (if present) passed through to `PlacementSpec`.
- Label flag: include_label toggles label rendering like params path.
- Defaults: if blend missing, use existing default from params renderer.

## Rendering expectations
- Rectangular sizes allowed; enforce max_render_px per axis (same cap as limits endpoint) to match 64a.
- Use same render config and clamp behavior as params endpoint for parity when size is square.
- PNG response with `Content-Type: image/png`; body is bytes only (no JSON envelope).
- On render failure, surface typed error (for 64c to map) rather than panic.

## Acceptance (verifier checklist)
- [ ] `/api/render_doc` returns a PNG for valid docs (HTTP 200, correct MIME).
- [ ] Multi-trace documents render distinct colors/styles per layer.
- [ ] Blend modes and include_label respected when present.
- [ ] Size/zoom behavior matches params-based renderer for equivalent inputs.
- [ ] Tests cover at least: multi-layer happy path, unsupported blend -> graceful handling/error, label flag.

## Tasks
- [ ] Implement `CanvasDocument` → `Vec<CanvasEntry>` conversion (style, placement, theta).
- [ ] Integrate conversion into `/api/render_doc` handler and call renderer.
- [ ] Encode PNG response with proper headers; surface render errors as typed errors.
- [ ] Add tests (unit/integration) for multi-layer, color, blend, label, failure path.

## Test focus
- Happy path multi-layer doc renders distinct colors and stroke/fill.
- Blend modes applied or rejected per contract; unsupported values handled deterministically.
- include_label toggles label visibility.
- Size parity with params renderer for same theta/style when collapsed to single entry.

## Tests
- Backend:
	- `render_doc_renders_multi_layer_colors`
	- `render_doc_respects_blend_mode`
	- `render_doc_honors_label_flag`
	- `render_doc_rejects_unknown_blend` (if validated here)

## Edge cases
- Unknown blend mode → return validation error (400) via shared responder.
- Empty style arrays (should be precluded by 64a; assert defensively).
- Extremely small canvas or extreme zoom still handled deterministically.

## Quality gates (fill before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test (backend) — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Risk: style mismatch with south_north expectations → cross-check against `docs/api/south_north.md`.
- Risk: performance regression → reuse renderer path and avoid extra allocations.

## Rollback / roll-forward
- Rollback: disable `/api/render_doc` handler in router; keep conversion code gated.
- Roll-forward: optimize renderer or add caching once correctness validated.

## Docs impact
- Inline code comments; main docs handled in 64c.

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Outcome file authored
- [ ] Task “Next” cleared or follow-ups filed
