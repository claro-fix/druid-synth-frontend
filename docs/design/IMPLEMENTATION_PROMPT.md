# Implementation Prompt: Sidebar & FX Rail Delivery (Code Session)

**Role:** Expert Rust/Yew/WASM engineer delivering production-quality, maintainable code for the sidebar and effect rail. Follow Rust conventions, small focused modules, and deterministic behavior.

**Focus for this session**
- Implement the wrap-up items: sidebar sizing/dock/hide, Creator vs Export split, PfSynthArgs/stroke mirroring, layer card stack, effect rail contract, and Exhibit A fixture.
- Deliver high-quality Rust + CSS with tests where practical; keep code modular (no god components).

## Required Reading (refresh)
1) `AGENTS.md`
2) `docs/design/creator_sidebar_design.md`
3) `docs/design/layer_effect_toolbar_design.md`
4) `docs/design/visual_synthesis_toolchian.md` (CanvasPayload + Exhibit A)
5) `docs/design/wrapup_sidebar_fx.md`
6) `LLM_CONTEXT.md`

## Targets to implement

- Sidebar shell
  - Desktop min width = 360 px (cannot shrink below); expandable wider.
  - Mobile: dock sidebar to bottom (full-width dock) instead of hiding; add hide/show tab/handle.
  - Update clamps/constants: `ui_constants::MIN_LEFT_PX` → 360.0; CSS `--pfse-left-width`, `.splitlayout-left` min width; adjust grid template and clamping logic in `SplitLayout`.
  - Replace @media hide rule in `style/splitlayout.css` with bottom-dock layout.

- Creator vs Export modes
  - In `SplitLayout` (or routed shell), Creator omits canvas/export cards; Export mode hosts canvas size + render/export controls.
  - Clear toggle between modes; ensure Creator shows only layer authoring stack.

- PfSynthArgs / stroke mirroring
  - Set `r_bias_px` default to 0.0; remove UI for bias.
  - Stroke value is one source of truth in PfSynthArgs; Style card mirrors the same value (read-only or linked). No divergent stroke inputs.

- Layer stack & effect rail placement
  - Layer tabs at top. Active layer card contains sub-cards in order: PfSynthArgs → Traces/Slices → Style & Shading → Cartesian Xform → Effect Toolbar.
  - Effect rail lives inside the active layer card; no global strip.

- Effect rail contract (no drag)
  - Single Replicator at fx_chain[0]; add slots head/mid/tail; inline arrow-based reorder; bypass/off keeps boxes.
  - Use panel chrome (style/components.css), 8–12 px spacing, keyboard focus rings on controls.

- Exhibit A fixture
  - After CanvasPayload schema lands, add a fixture (examples/exhibit_a.rs or JSON) instantiating the three-layer still (L1 grayscale line [-SD, SD]; L2 red points 512 over [-π/2, π/2]; L3 line with K=7, +20px·k X offset, k·π/4 rotation, hue shift (360/7)·k). Wire Export mode to download for validation.

## Quality & conventions
- Must pass: `cargo check --quiet` (workspace) and relevant tests you add.
- Deterministic: no wall-clock in payloads/renders; revoke object URLs when replaced.
- Small modules, clear ownership; prefer pure helpers.
- Rust style: idiomatic ownership/borrows, no unwrap in UI flows; use Result/Option handling gracefully.
- CSS: reuse tokens, respect spacing (16/12/8 px), focus-visible, responsive bottom dock.

## Suggested sequence
1) Update constants/CSS for 360 px min, bottom dock, hide/show tab; clamp logic in SplitLayout.
2) Split Creator vs Export surfaces; move canvas/export controls to Export mode.
3) PfSynthArgs stroke/bias fixes; ensure Style mirrors stroke only.
4) Sidebar stack and effect rail placement; implement rail controls (arrows, bypass, add slots).
5) Add Exhibit A fixture hook (stub if payload not yet in code; gated behind feature or example).
6) Smoke: `cargo check --quiet`; add unit tests for clamps/reorder helper if added.

## Definition of done (this session)
- Sidebar respects 360 px min on desktop; bottom-docks on mobile with hide/show tab.
- Creator mode shows only authoring stack; Export mode holds canvas/render/export.
- r_bias_px fixed to 0 and hidden; stroke mirrored between Args and Style (single source).
- Effect rail inline in layer card with Replicator head, arrow reorder, bypass, add slots.
- Exhibit A fixture path identified or stubbed (ready to wire once payload types are in code).

Keep commits tight and readable. Prioritize maintainability and clarity over shortcuts.
