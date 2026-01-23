When I create a second new layer with distinct PF synth args, it only ever renders the top laer. 

pf-synth-backend has these logs 

1.00 alpha=0.75 join=Miter cap=Butt
2026-01-22T18:44:16.263951Z ERROR tower_http::trace::on_failure: response failed classification=Status code: 504 Gateway Timeout latency=20002 ms
2026-01-22T18:44:17.853022Z  INFO south_north: pf_synth_geometry: v.len=64 c=1 y_a=1.000 y_b=1.000 e_a=1.000 e_b=1.000 r_bias_px=0.00 r_scale_px=5600.00
2026-01-22T18:44:17.853143Z  INFO south_north: pf_synth_geometry: v.len=64 c=1 y_a=1.000 y_b=1.000 e_a=1.000 e_b=1.000 r_bias_px=0.00 r_scale_px=5600.00
2026-01-22T18:44:17.853227Z  INFO south_north: render Path: size=(5600,5600) arcs=1 theta=[-25.132741,25.132741] crosses_zero=true mode=Entire stroke_w=1.00 alpha=0.75 join=Miter cap=Butt
2026-01-22T18:44:19.799975Z ERROR tower_http::trace::on_failure: response failed classification=Status code: 504 Gateway Timeout latency=20002 ms
2026-01-22T18:44:20.345020Z  INFO south_north: pf_synth_geometry: v.len=64 c=1 y_a=1.000 y_b=1.000 e_a=1.000 e_b=1.000 r_bias_px=0.00 r_scale_px=5600.00
2026-01-22T18:44:20.345112Z  INFO south_north: pf_synth_geometry: v.len=64 c=1 y_a=1.000 y_b=1.000 e_a=1.000 e_b=1.000 r_bias_px=0.00 r_scale_px=5600.00
2026-01-22T18:44:20.345195Z  INFO south_north: render Path: size=(5600,5600) arcs=1 theta=[-25.132741,25.132741] crosses_zero=true mode=Entire stroke_w=1.00 alpha=0.75 join=Miter cap=Butt
2026-01-22T18:44:21.777193Z ERROR tower_http::trace::on_failure: response failed classification=Status code: 504 Gateway Timeout latency=20001 ms
2026-01-22T18:44:22.344531Z  INFO south_north: pf_synth_geometry: v.len=64 c=1 y_a=1.000 y_b=1.000 e_a=1.000 e_b=1.000 r_bias_px=0.00 r_scale_px=5600.00
2026-01-22T18:44:22.348842Z  INFO south_north: pf_synth_geometry: v.len=64 c=1 y_a=1.000 y_b=1.000 e_a=1.000 e_b=1.000 r_bias_px=0.00 r_scale_px=5600.00
2026-01-22T18:44:22.348927Z  INFO south_north: render Path: size=(5600,5600) arcs=1 theta=[-25.132741,25.132741] crosses_zero=true mode=Entire stroke_w=1.00 alpha=0.75 join=Miter cap=Butt
2026-01-22T18:44:23.547902Z ERROR tower_http::trace::on_failure: response failed classification=Status code: 504 Gateway Timeout latency=20002 ms
2026-01-22T18:44:23.972002Z ERROR tower_http::trace::on_failure: response failed classification=Status code: 504 Gateway Timeout latency=20002 ms

# Findings (frontend/backend)
- render_doc payload carries multiple `CanvasEntry` items; south_north keeps them and sorts layers by `order` only—no code drops later layers. The apparent “only top layer” is due to timeouts when rendering giant frames.
- Backend defaults: `MAX_RENDER_PX=5600`, `RENDER_TIMEOUT_MS=20000`. Two 5600×5600 layers routinely exceed the 20s limit, returning 504 before a composed image is delivered.
- Path renders ignore `CanvasFill::Flat` in south_north, so lower layers that rely on fill appear invisible even when the request succeeds (tracked in task 77b).

# Next (frontend/backend coordination)
- Exercise a multi-layer render_doc call at moderate size (e.g., 640–1024 px) to confirm both layers appear; add/align integration coverage.
- Consider capping frontend preview size when stacking layers, or surface a warning if size × layer_count risks timeout; optionally expose a per-request size limit tighter than `MAX_RENDER_PX`.
- Coordinate with south_north 77a/77b fixes: ensure path fills render and multi-layer composition test passes at small sizes; then revisit perf/timeout for large canvases.

