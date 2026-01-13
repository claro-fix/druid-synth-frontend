South North Render Types
==================================

Purpose
-------
Document the south_north structs the app relies on today for frame generation. This is the raw rendering surface; client-only wrappers live in `webapp_frontend.md`.

Core structs
------------
- **PfSynthArgs** — Parameter block for a PF Synth shape. Fields: `v: Vec<f64>` (activation values), optional `l` (primes, usually `None`), `c` (exponent bound), `y_alpha`/`y_beta`, `e_alpha`/`e_beta`, `r_bias_px`, `r_scale_px`. Domain is the Shadow Domain (`SD = 8π` radians); negative `r` is mapped to the opposite angle by consumers.
- **ThetaSpec** — Sampling policy per entry. App uses `ThetaSpec::path(start, end, samples)` for stroked paths and `ThetaSpec::points(start, end, samples)` for point clouds. Angles are radians; samples is an explicit count (no adaptive sampling).
- **PlacementSpec** — Per-entry placement: `output_size` (square footprint in px), `offset_x`/`offset_y` (px from canvas center, +X right, +Y up), `rotation_deg` (clockwise degrees). Defaults place the entry centered with `output_size` matching the canvas size.
- **StyleSpec** — Per-entry styling: optional `stroke: Stroke`, `fill: CanvasFill`, `blend_mode`, path join/cap, and alpha filters. `CanvasFill::Stroke` means “stroke only.” Colors are linear floats (0..1) or parsed from hex via `Color::from_hex`. Default style is stroke-only, white, normal blend.
- **CanvasEntry** — Atomic render unit `{ args, theta, style, placement }`. One entry becomes one layer in south_north. Offsets/rotation apply after scaling to `output_size`.
- **CanvasDocument** — Versioned list of entries with a canvas size `(u32, u32)`. Helpers: `single_entry` and `single_entry_with_theta` build a centered, stroke-only entry over `[-SD, SD]` with `DEFAULT_THETA_SAMPLES = 4096`. `hash_hex()` produces a deterministic SHA-256 over the document.


Scope note
----------
This file captures the south_north surface only. Frontend-only envelopes (traces, layer metadata, render payload wrappers) are documented separately in `webapp_frontend.md`.