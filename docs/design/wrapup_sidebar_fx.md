Sidebar & FX Wrap-up 
================================================

Scope
-----
Quick wrap-up of agreements that sit outside the current design docs, for implementation follow-up.

Agreed items not yet reflected elsewhere (with code touchpoints)
---------------------------------------------------------------
- Creator vs Export modes: Canvas sizing and render/export controls live only in Export mode; Creator shows layer authoring only.
	- Code: split the views in src/components/split_layout.rs (PageKind/Easel) so Creator omits canvas/export cards; add a distinct Export mode that hosts them.
- Sidebar shell: desktop min-width 360 px (cannot resize below); expandable wider. Mobile docks the sidebar to the bottom (full-width dock). Sidebar can be hidden and reopened via a tab/handle.
	- Code/CSS: update ui_constants::MIN_LEFT_PX to 360.0; in style/splitlayout.css update `.splitlayout-left` min-width (currently 420 px) and grid vars (`--pfse-left-width`) to align; adjust SplitLayout clamping logic to new min. Replace the @media hide-at-720 rule with a bottom-dock layout and add a hide/show tab control.
- PfSynthArgs exposure: r_bias_px stays internal at 0; do not surface it. Stroke is a single value mirrored in both PfSynthArgs and Style cards (same source, no divergence).
	- Code: in split_layout.rs initialize r_bias_px to 0.0 (currently 1.0) and remove UI for bias. Ensure Style card consumes the stroke from PfSynthArgs without a separate authority.
- Layer stack sequencing: layer tabs at top; selected layer opens a single card with sub-cards: PfSynthArgs → Traces/Slices → Style & Shading → Cartesian Xform → Effect Toolbar. No canvas/export blocks in this view.
	- Code/CSS: compose inside `.splitlayout-left-scroll` using panel styles (style/components.css). Mount the effect rail inside the active layer card (not global).
- Effect rail contract: single Replicator at head; inline arrow-based reorder (no drag/drop); bypass/off keeps boxes in place; add slots at head/mid/tail.
	- Code/CSS: build a horizontal strip with panel chrome for boxes; use inline arrow buttons, no drag handles; keep focus rings on controls; spacing 8–12 px.
- Exhibit A target render: three-layer still (L1 base grayscale line over [-SD, SD]; L2 red points 512 samples over [-π/2, π/2]; L3 line with K=7, per-k +20px X offset, k·π/4 rotation, hue shift (360/7)·k), to serve as first downloadable render once implemented.
	- Code: after CanvasPayload lands, add a fixture (examples/exhibit_a.rs or JSON) instantiating this payload; wire Export mode to download it for validation.

Next actions (implementation-facing)
------------------------------------
- Wire authoring state to the CanvasPayload schema (layers + fx_chain) and ensure the renderer consumes fx_chain[0]=Replicator with effect[j][k] semantics.
- Add a fixture/example instantiating Exhibit A using the CanvasPayload schema once the new types land in code.