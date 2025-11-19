# PF Synth Render Issue – Sparse Output & Timeouts

## Purpose
Brief for new agent session: diagnose why PF Synth contour renders return either a tiny “dot” PNG (very few non‑zero alpha pixels) or hit 20s HTTP timeouts (504) instead of producing a full contour image.

## Current Symptoms
- Small renders (e.g. 512×512) succeed but `raw_alpha` non‑zero count is extremely low (e.g. `nz=4`). Visual result: a dot.
- Large renders (e.g. 1400×1400) frequently stall and produce `504 Gateway Timeout` after ~20s.
- Demo half‑domain requests (negative half, positive half, combined) still yield sparse or timeout results.

## Request / Response Path Overview
1. **Frontend (Yew)** collects:
   - Activation weights `v` (float array, length up to 64).
   - Radius params: `r_scale_px` (pixel scale), `r_bias_px` (bias; temporarily hardcoded to 1.0 during debugging).
   - Domain window: `theta_min`, `theta_max` (often full ±SD, SD = 2·π³).
   - Size preset `size_px` (mirrors `r_scale_px`).
2. Orchestrator builds payload JSON: `{ params: { v, c, y_alpha, y_beta, e_alpha, e_beta, r_bias_px, r_scale_px }, size_px, theta_min?, theta_max? }`.
3. POST `/api/render` (Axum backend) logs inputs, picks render path.
4. Backend constructs geometry via `south_north::pf_synth_core::pf_synth_geometry(args)`.
5. Renders:
   - For certain sizes it attempts polyline path: sample theta spans into segments, map `(theta, r(theta)) → (x,y)`, build polyline, rasterize.
   - For small sizes, uses points mask renderer.
6. Backend encodes PNG manually (IHDR/IDAT/IEND) and returns bytes.
7. Frontend decodes PNG blob and displays `<img>`.

## Collected Logs (Representative)
```
backend: /api/render input size_px=1400 v.len=64 r_scale_px=1400.00 r_bias_px=1.00 ...
server->south_north: render path layer size=(1400,1400) θ=[-31.006277,31.006277] v.len=64 r_scale_px=1400.00
polyline (large) diagnostics: arcs=2 counts=[2049, 2049] pts=4097 xy=[-1.0,1.0]x[-1.0,1.0] clip=on
... 20s later ...
ERROR ... 504 Gateway Timeout latency=20001 ms
```
Small case:
```
south_north->server: (points) frame 512x512 raw_alpha: nz=4, min=0, max=255
```

## Key Observations
| Aspect | Finding | Implication |
|--------|---------|-------------|
| Alpha coverage | Extremely low `nz` counts | Contour geometry collapses spatially → dot image.
| Scale sync | Now correct (backend sees 1400 when UI selects 1400) | Timeout not due to scale mismatch.
| Polyline sampling | Thousands of samples (2049 / 4097) but bounding box sometimes ±1 | Radius function yields very small radii relative to scale.
| Negative radius mapping | Angles flipped (+π) when `r<0` | May fold geometry into a tight locus.
| Activation vectors | Many zeros or small magnitudes | Could produce near‑zero radius across theta domain.
| Clipping | Large path clamps coordinates | If radii are tiny, clipping irrelevant; if large, may truncate shape.
| Timeouts | Occur after polyline raster attempt | Raster spends time on mostly empty area → HTTP timeout.

## Likely Root Cause
The PF Synth radius function (post activation + params) is generating values that lead to a contour with an extremely small effective spatial footprint—even after applying `r_scale_px`. Thus, the rasterized image has almost no drawn pixels. For large canvases, SDF/polyline rendering spends significant time processing mostly empty space, hitting the 20s timeout. Adjusting sampling density or clipping alone does not fix the underlying radius collapse.

## Hypotheses to Validate
1. **Radius Magnitude**: Max raw radius (before scaling) is too small → scaled coordinates cluster near origin.
2. **Activation Semantics**: Given `v`, `c`, `y_*`, `e_*`, the geometry formula drives radii toward zero for most theta.
3. **Negative Radius Folding**: High proportion of negative radii flips angles and reduces spatial spread.
4. **Sampling & Dedup**: Dedup of near‑identical points removes >90% polyline variance, effectively shrinking geometry.
5. **Bias Hardcode**: Temporary `r_bias_px=1.0` insufficient to enlarge footprint; larger bias may reveal contour.

## Immediate Diagnostic Steps (Non‑branching)
1. Log radius distribution stats before and after scaling: min, max, mean, std dev, negative count ratio.
2. Log dedup ratio: sampled point count vs final polyline point count.
3. Temporarily remove point clipping (for one request) to see if geometry extends beyond the clamp.
4. Test synthetic activation sets (all 1.0, alternating 1/0) and compare radius ranges.
5. Compare HTTP render of parameters from `pf_synth_contour_full.rs` example (size 1600, `v=[0,1,1]`) against direct library render output to spot pipeline divergence.

## Suggested Remediation (After Validation)
- Adjust or document expected scaling: if raw radii live in a very small numeric domain, derive `r_scale_px` from distribution (e.g., target 40–60% of min(canvas width,height)).
- Reconsider negative radius mapping: possible alternate remap (e.g., keep angle, clamp radius, or reflect around origin differently) to avoid extreme concentration.
- Provide a pre‑raster expansion step (uniform scaling up) based on observed `max_r` if below a threshold fraction of canvas, preserving determinism (pure formula).
- Introduce a domain‑adaptive sampling density tied to radius variance rather than fixed segment counts.

## Reasons Prior Attempts Failed
| Attempt | Why it didn’t solve issue |
|---------|---------------------------|
| Hardcode bias=1.0 | Radius still too small; bias shift minimal. |
| Scale sync fix | Correct parameter flow but underlying radii unchanged. |
| Segment reduction | Only changed workload, not geometry spread. |
| Clipping & heuristics | Treat symptom (timeout) without enlarging drawn region. |
| Demo half‑domain button | Theta sub‑ranges still produce collapsed radii. |

## Files Most Relevant
- Backend handler: `pf-synth-backend/src/lib.rs` (`/api/render`).
- Geometry: `south_north::pf_synth_core::pf_synth_geometry`.
- Frontend orchestrator: `pf-synth-preset-editor/src/render_orchestrator/orchestrator.rs`.
- Examples (expected rich output):
  - `south_north/examples/pf_synth_contour_full.rs`
  - `south_north/examples/pf_echo_layers_2.rs`
  - `pf-synth-backend/examples/render_halves.rs`
- Tests:
  - `pf-synth-backend/tests/render_halves.rs`
  - `pf-synth-backend/tests/render_png.rs`
  - `pf-synth-backend/tests/render_params_save.rs`

## Minimal Root Cause Statement
Rendered PNGs are sparse or time out because the PF Synth radius function produces negligible spatial extent under the current parameterization, leading to minimal pixel coverage and long processing time over an almost empty canvas.

## Next Actions for New Agent
1. Implement radius profiling (single pure logging block) in backend before path construction.
2. Run controlled parameter sweeps (vary `v`, `r_scale_px`, `r_bias_px`) and capture stats.
3. Draft a scaling normalization strategy based on desired coverage target.
4. Propose geometry mapping adjustments if negative radii dominate.
5. Validate improvements by re‑running existing tests + a new coverage test (assert nonzero alpha > threshold).

---
_Last updated: 2025-11-19_
