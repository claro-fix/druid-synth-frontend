# Layer preset picker

- Current seeding method (for the existing 8-trace default layer):
	- In [src/model/layer_meta.rs](src/model/layer_meta.rs#L8-L43), `default_traces()` zips `ALL_THETA_PRESETS` with a mirrored 8-color palette (`SEEDED_TRACE_COLORS`) and builds eight `TraceState`s.
	- Each trace gets `theta_start/theta_end` from `theta_preset_window`, `theta_preset` via `TraceThetaPreset::from_code` (or equivalent helper), ids 1..8, `stroke_width` set to 1.0, `stroke_color` from the palette, and `fill_color` reusing the same RGB with alpha 0.35.
	- Render mode is `Points` for the first four presets and `Stroke` for the last four; `shading` is `None`, `fill` is false, `blend_mode` is `None`.
	- Palette mapping (mirrored across domain): A cyan, B seafoam, C yellow, D magenta, then mirrored E magenta, F yellow, G seafoam, H cyan.
	- `LayerMeta::new` uses `default_traces()` so every new layer starts with this seeded set plus a default replicator fx head.
