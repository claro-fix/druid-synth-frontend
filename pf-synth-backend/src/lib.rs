pub mod config;
pub mod errors;
pub mod middleware;
pub mod routes;
pub mod storage;

use axum::{
    Router,
    routing::get,
    extract::{State, Path, Query},
    Json,
};
use axum::routing::post;
use axum::response::IntoResponse;
use axum::extract::rejection::JsonRejection;
use std::time::Duration;
use tower_http::trace::TraceLayer;
use tower_http::services::ServeDir;
use axum::middleware as ax_mw;
use tower_http::cors::{CorsLayer, Any, AllowOrigin};
use routes::health;
use std::sync::Arc;
use crate::errors::ApiError;
use pf_synth_shared::CanvasDocument;
// South North rendering API (params-only)

#[derive(Clone)]
struct AppState {
    cfg: Arc<config::Config>,
}

pub fn build_app(cfg: &config::Config) -> Router {
    // CORS from config: "*" => any, else comma-separated list of origins
    let cors = match cfg.allow_origin.as_deref() {
        None => CorsLayer::very_permissive(),
        Some("*") => CorsLayer::new().allow_methods(Any).allow_headers(Any).allow_origin(Any),
        Some(list) => {
            let origins: Vec<_> = list.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).filter_map(|s| s.parse().ok()).collect();
            let allow = AllowOrigin::list(origins);
            CorsLayer::new().allow_methods(Any).allow_headers(Any).allow_origin(allow)
        }
    };

    let state = AppState { cfg: Arc::new(cfg.clone()) };

    // Static expected assets for parity debug (PNG files). Directory path relative to working dir.
    let expected_dir = std::path::PathBuf::from("./data/renders/halves_expected");

    let router = Router::new()
        .route("/health", get(health))
        .route("/api/health", get(health))
        // presets API
        .route("/api/presets", get(list_presets_handler).post(post_preset))
        .route("/api/presets/:hash", get(get_preset_by_hash).delete(delete_preset_by_hash))
        .route("/api/limits", get(get_limits))
        .route("/api/render", post(render_png))
        .route("/api/render_doc", post(render_doc))
        // test helpers
        .route("/test/force_error", get(force_error))
        .route("/test/force_timeout", get(force_timeout))
        // Serve expected comparison PNGs (frontend references /data/renders/halves_expected/*.png)
        .nest_service("/data/renders/halves_expected", ServeDir::new(expected_dir))
        .with_state(state)
        .layer(TraceLayer::new_for_http())
        .layer(ax_mw::from_fn(middleware::set_trace_id))
        .layer(cors);
    router
}
/// Limits payload returned by /api/limits
#[derive(serde::Serialize)]
struct LimitsBody {
    max_render_px: u32,
    render_timeout_ms: u64,
}

async fn get_limits(State(state): State<AppState>) -> Result<Json<LimitsBody>, ApiError> {
    Ok(Json(LimitsBody { max_render_px: state.cfg.max_render_px, render_timeout_ms: state.cfg.render_timeout_ms }))
}

// No size enum, only exact size_px is supported.

#[derive(serde::Deserialize, Default, Clone)]
struct StyleBody {
    /// Stroke color as hex (e.g., "#FFFFFF" or "#FFFFFFFF" for RGBA). Default: white.
    #[serde(default)]
    stroke_hex: Option<String>,
    /// Stroke width in pixels. Default: 3.0
    #[serde(default)]
    stroke_width: Option<f32>,
    /// Fill color as hex; if absent, no fill layer is used. Default: none.
    #[serde(default)]
    fill_hex: Option<String>,
    /// Fill alpha multiplier [0..1]; applied if fill_hex is present. Default: use color alpha.
    #[serde(default)]
    fill_alpha: Option<f32>,
    /// Background: "transparent" or "black". Default: black (opaque).
    #[serde(default)]
    background: Option<String>,
}

#[derive(serde::Deserialize)]
struct RenderBody {
    params: SnPfSynthArgs,
    #[serde(default)]
    size_px: Option<u32>,
    /// Optional theta domain in radians; if provided, renderer uses [theta_min, theta_max],
    /// otherwise defaults to [-SD, SD]. SD is 8*pi in south_north.
    #[serde(default)]
    theta_min: Option<f64>,
    #[serde(default)]
    theta_max: Option<f64>,
    /// Optional style overrides.
    #[serde(default)]
    style: Option<StyleBody>,
}

/// Canvas pixel dimensions for `/api/render_doc`.
#[derive(serde::Deserialize)]
struct RenderDocSizeBody {
    width: u32,
    height: u32,
}

/// Request body for `/api/render_doc`.
#[derive(serde::Deserialize)]
struct RenderDocBody {
    /// Shared canvas scene to render (from `pf_synth_shared`).
    document: CanvasDocument,
    /// Target output size in pixels; rectangular allowed and capped per axis.
    size: RenderDocSizeBody,
    /// Optional label overlay; currently ignored in stub (will be consumed in 64b).
    #[serde(default)]
    include_label: bool,
}

// No include_label or implicit defaults.

/// Render a PNG image from a full preset payload (no persistence required).
async fn render_png(State(state): State<AppState>, Json(body): Json<RenderBody>) -> Result<axum::response::Response, ApiError> {
    // Contract: Use South North to rasterize layers derived from the preset, then encode RGBA as PNG.
    let px = body.size_px.unwrap_or(1400).max(1) as usize;
    let (w, h) = (px, px);

    // Enforce max render size from config to avoid excessive CPU/memory use
    let max_px = state.cfg.max_render_px as usize;
    if w > max_px || h > max_px {
        return Err(ApiError::Invalid { code: "size_too_large".into(), message: format!("max render size is {} px", max_px).into() });
    }

    // Do the heavy work off-thread and bound total time
    let cfg = state.cfg.clone();
    let args = body.params.clone();
    // Backend input log (server input)
    tracing::info!(
        target: "pf-backend",
        "backend: /api/render input size_px={} v.len={} r_scale_px={:.2} r_bias_px={:.2} c={} y_a={:.3} y_b={:.3} e_a={:.3} e_b={:.3} style_present={} theta_min={:?} theta_max={:?}",
        px,
        args.v.len(),
        args.r_scale_px,
        args.r_bias_px,
        args.c,
        args.y_alpha,
        args.y_beta,
        args.e_alpha,
        args.e_beta,
        body.style.as_ref().map(|_| true).unwrap_or(false),
        body.theta_min,
        body.theta_max
    );
    let result = tokio::time::timeout(
        std::time::Duration::from_millis(cfg.render_timeout_ms),
        tokio::task::spawn_blocking(move || {
            // Resolve theta domain
            let default_min = -south_north::math::SD;
            let default_max = south_north::math::SD;
            let (tmin, tmax) = match (body.theta_min, body.theta_max) {
                (Some(a), Some(b)) => (a, b),
                (Some(a), None) => (a, default_max),
                (None, Some(b)) => (default_min, b),
                (None, None) => (default_min, default_max),
            };
            // Server -> south_north input log (pre-render, exact values)
            tracing::info!(
                target: "pf-backend",
                "server->south_north: render path layer size=({},{}) θ=[{:.6},{:.6}] v.len={} r_scale_px={:.2}",
                w, h, tmin, tmax, args.v.len(), args.r_scale_px
            );
            tracing::info!(
                target: "pf-backend",
                "server->south_north: effective params size_px={} r_bias_px={:.2} r_scale_px={:.2} c={} y_a={:.3} y_b={:.3} e_a={:.3} e_b={:.3}",
                w, args.r_bias_px, args.r_scale_px, args.c, args.y_alpha, args.y_beta, args.e_alpha, args.e_beta
            );
            // Resolve style
            let (stroke_color, stroke_width, _fill_color_opt, bg_mode_transparent) = {
                let s = body.style.clone().unwrap_or_default();
                // Stroke
                let stroke_width = s.stroke_width.unwrap_or(3.0).max(0.0);
                let stroke_color = match s.stroke_hex.as_deref() {
                    Some(hex) => south_north::style::Color::from_hex(hex).unwrap_or(south_north::style::Color::WHITE),
                    None => south_north::style::Color::WHITE,
                };
                // Fill
                   let mut fill_color_opt = match s.fill_hex.as_deref() {
                       Some(hex) => south_north::style::Color::from_hex(hex).ok(),
                       None => None,
                };
                if let (Some(mut c), Some(a)) = (fill_color_opt, s.fill_alpha) {
                    let a = a.clamp(0.0, 1.0);
                    c.a = a;
                    fill_color_opt = Some(c);
                }
                // Background
                let bg_transparent = matches!(s.background.as_deref(), Some("transparent") );
                (stroke_color, stroke_width, fill_color_opt, bg_transparent)
            };

            // Build a stroked path layer directly (hot path from examples), no south_north edits.
            let base = south_north::pf_synth_core::pf_synth_geometry(&args);
            // Early safe path for small canvases: use masked points_px renderer
            if (w.min(h) as u32) <= 600 {
                let masked = {
                    let base2 = base.clone();
                    let tmin_l = tmin;
                    let tmax_l = tmax;
                    south_north::geometry::arc(move |theta: f64, t: f64| {
                        let sd = south_north::math::SD;
                        let width2 = 2.0 * sd;
                        let theta_proj = (theta + sd).rem_euclid(width2) - sd;
                        if theta_proj < tmin_l || theta_proj > tmax_l { 0.0 } else { base2.r(theta, t) }
                    })
                };
                let layer = south_north::layer::Layer::points_px(1.0, masked, None, Some(stroke_color), south_north::style::BlendMode::Normal, 0);
                // Wrap layers in AssertUnwindSafe to satisfy UnwindSafe bounds
                let layers = std::panic::AssertUnwindSafe(vec![layer]);
                let try_frame = std::panic::catch_unwind(|| {
                    south_north::render::Renderer::render(&*layers, 0.0, (w, h))
                });
                let frame = match try_frame {
                    Ok(f) => f,
                    Err(_panic) => {
                        tracing::warn!(target: "pf-backend", "points_px render panic; returning blank frame {}x{}", w, h);
                        south_north::render::Frame { data: vec![0u8; w * h * 4], width: w, height: h }
                    }
                };
                // south_north -> server output log (raw frame stats)
                let mut rgba = frame.data;
                let mut nonzero_alpha = 0usize;
                let mut min_a: u8 = 255;
                let mut max_a: u8 = 0;
                for px in rgba.chunks(4) {
                    let a = px[3];
                    if a != 0 { nonzero_alpha += 1; }
                    if a < min_a { min_a = a; }
                    if a > max_a { max_a = a; }
                }
                tracing::info!(target: "pf-backend", "south_north->server: (points) frame {}x{} raw_alpha: nz={}, min={}, max={}", w, h, nonzero_alpha, min_a, max_a);
                // Composite against opaque black unless transparency explicitly requested
                if !bg_mode_transparent {
                    for px in rgba.chunks_mut(4) {
                        let sr = px[0] as f32 / 255.0;
                        let sg = px[1] as f32 / 255.0;
                        let sb = px[2] as f32 / 255.0;
                        let sa = px[3] as f32 / 255.0;
                        let r = (sr * sa) * 255.0;
                        let g = (sg * sa) * 255.0;
                        let b = (sb * sa) * 255.0;
                        px[0] = r.clamp(0.0, 255.0) as u8;
                        px[1] = g.clamp(0.0, 255.0) as u8;
                        px[2] = b.clamp(0.0, 255.0) as u8;
                        px[3] = 255;
                    }
                    tracing::info!(target: "pf-backend", "server: composited over black (opaque)");
                }
                // Encode PNG and return early
                let mut png_bytes = Vec::new();
                fn crc32(bytes: &[u8]) -> u32 {
                    use std::sync::OnceLock;
                    const POLY: u32 = 0xEDB88320;
                    static TABLE: OnceLock<[u32; 256]> = OnceLock::new();
                    let tbl = TABLE.get_or_init(|| {
                        let mut tbl = [0u32; 256];
                        for i in 0..256 {
                            let mut c = i as u32;
                            for _ in 0..8 { c = if (c & 1) != 0 { (c >> 1) ^ POLY } else { c >> 1 }; }
                            tbl[i] = c;
                        }
                        tbl
                    });
                    let mut c = 0xFFFF_FFFFu32;
                    for &b in bytes { c = tbl[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8); }
                    !c
                }
                fn write_chunk(dst: &mut Vec<u8>, name: &[u8; 4], data: &[u8]) {
                    dst.extend_from_slice(&(data.len() as u32).to_be_bytes());
                    dst.extend_from_slice(name);
                    dst.extend_from_slice(data);
                    let mut tmp = Vec::with_capacity(4 + data.len());
                    tmp.extend_from_slice(name);
                    tmp.extend_from_slice(data);
                    let c = crc32(&tmp);
                    dst.extend_from_slice(&c.to_be_bytes());
                }
                png_bytes.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);
                let mut ihdr = Vec::with_capacity(13);
                ihdr.extend_from_slice(&(w as u32).to_be_bytes());
                ihdr.extend_from_slice(&(h as u32).to_be_bytes());
                ihdr.push(8); ihdr.push(6); ihdr.push(0); ihdr.push(0); ihdr.push(0);
                write_chunk(&mut png_bytes, b"IHDR", &ihdr);
                let stride = w * 4;
                let mut raw = Vec::with_capacity(h * (1 + stride));
                for y in 0..h { raw.push(0); raw.extend_from_slice(&rgba[y * stride..(y + 1) * stride]); }
                let mut z = Vec::new(); z.push(0x78); z.push(0x01);
                let mut offset = 0usize;
                while offset < raw.len() {
                    let remaining = raw.len() - offset;
                    let this_len = remaining.min(65_535);
                    let bfinal = if offset + this_len >= raw.len() { 0x01 } else { 0x00 };
                    z.push(bfinal);
                    let len_u16 = this_len as u16; let nlen_u16 = !len_u16;
                    z.extend_from_slice(&len_u16.to_le_bytes());
                    z.extend_from_slice(&nlen_u16.to_le_bytes());
                    z.extend_from_slice(&raw[offset..offset + this_len]);
                    offset += this_len;
                }
                let mut s1: u32 = 1; let mut s2: u32 = 0;
                for &b in &raw { s1 = (s1 + b as u32) % 65521; s2 = (s2 + s1) % 65521; }
                let adler = (s2 << 16) | s1; z.extend_from_slice(&adler.to_be_bytes());
                write_chunk(&mut png_bytes, b"IDAT", &z);
                write_chunk(&mut png_bytes, b"IEND", &[]);
                tracing::info!(target: "pf-backend", "server output: png_bytes={} bytes", png_bytes.len());
                return (png_bytes, tmin, tmax);
            }
            // For large canvases, sample full parameter domain and filter by FINAL angle in [tmin,tmax].
            let use_polyline_full = (w.min(h) as u32) >= 800;
            if use_polyline_full {
                // Sample only the provided parameter domain [tmin, tmax]. If that domain crosses
                // zero, split into two arcs [tmin,0] and [0,tmax] and sample each separately.
                let geom = south_north::pf_synth_core::pf_synth_geometry(&args);
                let full = south_north::math::SD;
                let span = (tmax - tmin).abs().max(1e-6);
                // Lower the base segment density to avoid pathological raster loads at very large radii
                let base_segs = 4096.0f64; // was 8192.0
                let mut segs_total = (base_segs * (span / full)).round() as usize;
                let max_segs_by_size = (w.min(h)).saturating_mul(8).max(256);
                segs_total = segs_total.clamp(256, max_segs_by_size);
                let arcs = if tmin < 0.0 && tmax > 0.0 {
                    let a_span = -tmin; let b_span = tmax; let total = a_span + b_span;
                    let segs_a = ((segs_total as f64) * (a_span / total)).round().max(1.0) as usize;
                    let segs_b = segs_total.saturating_sub(segs_a).max(1);
                    vec![
                        south_north::theta::ThetaArc { start: tmin, end: 0.0, sampling: south_north::theta::SamplingPolicy::ByCount { segments: segs_a } },
                        south_north::theta::ThetaArc { start: 0.0, end: tmax, sampling: south_north::theta::SamplingPolicy::ByCount { segments: segs_b } },
                    ]
                } else {
                    vec![south_north::theta::ThetaArc { start: tmin, end: tmax, sampling: south_north::theta::SamplingPolicy::ByCount { segments: segs_total } }]
                };
                // Expand thetas and build points by mapping parameter (theta, r) -> (x,y)
                use std::f64::consts::PI;
                let mut thetas: Vec<f64> = Vec::new();
                let mut arc_counts: Vec<usize> = Vec::with_capacity(arcs.len());
                for arc in &arcs {
                    let ts = arc.expand_thetas();
                    let n = ts.len();
                    if n > 0 { thetas.extend_from_slice(&ts); }
                    arc_counts.push(n);
                }
                let mut pts: Vec<(f64, f64)> = Vec::with_capacity(thetas.len());
                let mut last_xy: Option<(f64, f64)> = None;
                // Clip extreme coordinates to a reasonable view radius to keep raster bounds sane
                let clip_opt: Option<f64> = Some((w.min(h) as f64) * 0.75);
                let mut min_x = f64::INFINITY; let mut max_x = f64::NEG_INFINITY;
                let mut min_y = f64::INFINITY; let mut max_y = f64::NEG_INFINITY;
                for th in thetas {
                    let mut r = geom.r(th, 0.0);
                    if r.is_nan() || !r.is_finite() { continue; }
                    let mut th2 = th;
                    if r < 0.0 { th2 = th + PI; r = -r; }
                    let mut x = r * th2.cos(); let mut y = r * th2.sin();
                    if let Some(clip) = clip_opt { x = x.clamp(-clip, clip); y = y.clamp(-clip, clip); }
                    if Some((x, y)) != last_xy { pts.push((x, y)); last_xy = Some((x, y)); }
                    if x < min_x { min_x = x; }
                    if x > max_x { max_x = x; }
                    if y < min_y { min_y = y; }
                    if y > max_y { max_y = y; }
                }
                tracing::info!(target: "pf-backend", "polyline (large) diagnostics: arcs={} counts={:?} pts={} xy=[{:.1},{:.1}]x[{:.1},{:.1}] clip=on", arcs.len(), arc_counts, pts.len(), min_x, max_x, min_y, max_y);
                let stroke = south_north::style::Stroke::new(stroke_width, stroke_color);
                let mut pstyle = south_north::style::PathStyle::default();
                pstyle.stroke = stroke; pstyle.alpha_filter = 1.0; pstyle.join = south_north::style::PathJoin::Round; pstyle.cap = south_north::style::PathCap::Round;
                let layer = south_north::layer::Layer::polyline_style(&pts, pstyle, south_north::style::BlendMode::Normal, 0, false);
                let layers = std::panic::AssertUnwindSafe(vec![layer]);
                let try_frame = std::panic::catch_unwind(|| {
                    let t0 = std::time::Instant::now();
                    let f = south_north::render::Renderer::render(&*layers, 0.0, (w, h));
                    let dt = t0.elapsed();
                    tracing::info!(target: "pf-backend", "polyline render time: {:?}", dt);
                    f
                });
                // If polyline attempt panicked or took too long downstream, we will fall back below.
                let mut frame = match try_frame {
                    Ok(f) => f,
                    Err(_panic) => {
                        tracing::warn!(target: "pf-backend", "large polyline render panic; falling back to points_px mask renderer");
                        let masked = {
                            let base2 = geom.clone();
                            let tmin_l = tmin; let tmax_l = tmax;
                            south_north::geometry::arc(move |theta: f64, t: f64| {
                                let sd = south_north::math::SD;
                                let width2 = 2.0 * sd;
                                let theta_proj = (theta + sd).rem_euclid(width2) - sd;
                                if theta_proj < tmin_l || theta_proj > tmax_l { 0.0 } else { base2.r(theta, t) }
                            })
                        };
                        let layer = south_north::layer::Layer::points_px(1.0, masked, None, Some(stroke_color), south_north::style::BlendMode::Normal, 0);
                        south_north::render::Renderer::render(&[layer], 0.0, (w, h))
                    }
                };
                // Budget guard: if large polyline took too long end-to-end so far, switch to fast points renderer
                // The outer HTTP timeout is cfg.render_timeout_ms (~20s); we bail much sooner.
                {
                    let _budget_ms = 800u128;
                    // We don't have the exact timing for upstream work here beyond the render call; rely on logged time.
                    // As a coarse guard, if the raster frame has too many zero-alphas (suggesting huge off-canvas extents), fall back.
                    let mut nonzero_alpha = 0usize;
                    for px in frame.data.chunks(4) { if px[3] != 0 { nonzero_alpha += 1; } }
                    if nonzero_alpha == 0 {
                        tracing::warn!(target: "pf-backend", "polyline produced empty frame; falling back to points_px mask renderer");
                        let masked = {
                            let base2 = geom.clone(); let tmin_l = tmin; let tmax_l = tmax;
                            south_north::geometry::arc(move |theta: f64, t: f64| {
                                let sd = south_north::math::SD; let width2 = 2.0 * sd; let theta_proj = (theta + sd).rem_euclid(width2) - sd;
                                if theta_proj < tmin_l || theta_proj > tmax_l { 0.0 } else { base2.r(theta, t) }
                            })
                        };
                        let layer = south_north::layer::Layer::points_px(1.0, masked, None, Some(stroke_color), south_north::style::BlendMode::Normal, 0);
                        frame = south_north::render::Renderer::render(&[layer], 0.0, (w, h));
                    }
                }
                let mut rgba = frame.data;
                let mut nonzero_alpha = 0usize;
                let mut min_a: u8 = 255;
                let mut max_a: u8 = 0;
                for px in rgba.chunks(4) {
                    let a = px[3];
                    if a != 0 { nonzero_alpha += 1; }
                    if a < min_a { min_a = a; }
                    if a > max_a { max_a = a; }
                }
                tracing::info!(target: "pf-backend", "south_north->server: frame {}x{} raw_alpha: nz={}, min={}, max={}", w, h, nonzero_alpha, min_a, max_a);
                // Composite
                if !bg_mode_transparent {
                    for px in rgba.chunks_mut(4) {
                        let sr = px[0] as f32 / 255.0; let sg = px[1] as f32 / 255.0; let sb = px[2] as f32 / 255.0; let sa = px[3] as f32 / 255.0;
                        let r = (sr * sa) * 255.0; let g = (sg * sa) * 255.0; let b = (sb * sa) * 255.0;
                        px[0] = r.clamp(0.0, 255.0) as u8; px[1] = g.clamp(0.0, 255.0) as u8; px[2] = b.clamp(0.0, 255.0) as u8; px[3] = 255;
                    }
                    tracing::info!(target: "pf-backend", "server: composited over black (opaque)");
                }
                // Encode PNG (same minimal encoder as below)
                let mut png_bytes = Vec::new();
                fn crc32(bytes: &[u8]) -> u32 { use std::sync::OnceLock; const POLY: u32 = 0xEDB88320; static TABLE: OnceLock<[u32;256]> = OnceLock::new();
                    let tbl = TABLE.get_or_init(||{ let mut tbl=[0u32;256]; for i in 0..256 { let mut c=i as u32; for _ in 0..8 { c = if (c & 1)!=0 { (c>>1)^POLY } else { c>>1 } } tbl[i]=c; } tbl });
                    let mut c=0xFFFF_FFFFu32; for &b in bytes { c = tbl[((c ^ b as u32) & 0xFF) as usize] ^ (c>>8) } !c }
                fn write_chunk(dst:&mut Vec<u8>, name:&[u8;4], data:&[u8]) { dst.extend_from_slice(&(data.len() as u32).to_be_bytes()); dst.extend_from_slice(name); dst.extend_from_slice(data); let mut tmp=Vec::with_capacity(4+data.len()); tmp.extend_from_slice(name); tmp.extend_from_slice(data); let c=crc32(&tmp); dst.extend_from_slice(&c.to_be_bytes()); }
                png_bytes.extend_from_slice(&[137,80,78,71,13,10,26,10]);
                let mut ihdr=Vec::with_capacity(13); ihdr.extend_from_slice(&(w as u32).to_be_bytes()); ihdr.extend_from_slice(&(h as u32).to_be_bytes()); ihdr.push(8); ihdr.push(6); ihdr.push(0); ihdr.push(0); ihdr.push(0); write_chunk(&mut png_bytes, b"IHDR", &ihdr);
                let stride = w * 4; let mut raw=Vec::with_capacity(h * (1+stride)); for y in 0..h { raw.push(0); raw.extend_from_slice(&rgba[y*stride..(y+1)*stride]); }
                let mut z=Vec::new(); z.push(0x78); z.push(0x01);
                let mut offset=0usize; while offset < raw.len() { let remaining=raw.len()-offset; let this_len=remaining.min(65_535); let bfinal=if offset+this_len>=raw.len(){0x01}else{0x00}; z.push(bfinal); let len_u16=this_len as u16; let nlen_u16=!len_u16; z.extend_from_slice(&len_u16.to_le_bytes()); z.extend_from_slice(&nlen_u16.to_le_bytes()); z.extend_from_slice(&raw[offset..offset+this_len]); offset+=this_len; }
                let mut s1:u32=1; let mut s2:u32=0; for &b in &raw { s1=(s1+b as u32)%65521; s2=(s2+s1)%65521; } let adler=(s2<<16)|s1; z.extend_from_slice(&adler.to_be_bytes());
                write_chunk(&mut png_bytes, b"IDAT", &z); write_chunk(&mut png_bytes, b"IEND", &[]);
                tracing::info!(target: "pf-backend", "server output: png_bytes={} bytes", png_bytes.len());
                return (png_bytes, tmin, tmax);
            }

            // Otherwise, build an explicit polyline (small-to-medium canvases)
            let full = south_north::math::SD;
            let span = (tmax - tmin).abs().max(1e-6);
            let base_segs = 4096.0f64; // segments per full SD
            let mut segs_total = (base_segs * (span / full)).round() as usize;
            let max_segs_by_size = (w.min(h)).saturating_mul(4).max(128);
            segs_total = segs_total.clamp(128, max_segs_by_size);
            let arcs = if tmin < 0.0 && tmax > 0.0 {
                let a_span = -tmin; let b_span = tmax; let total = a_span + b_span;
                let segs_a = ((segs_total as f64) * (a_span / total)).round().max(1.0) as usize;
                let segs_b = segs_total.saturating_sub(segs_a).max(1);
                vec![
                    south_north::theta::ThetaArc { start: tmin, end: 0.0, sampling: south_north::theta::SamplingPolicy::ByCount { segments: segs_a } },
                    south_north::theta::ThetaArc { start: 0.0, end: tmax, sampling: south_north::theta::SamplingPolicy::ByCount { segments: segs_b } },
                ]
            } else {
                vec![south_north::theta::ThetaArc { start: tmin, end: tmax, sampling: south_north::theta::SamplingPolicy::ByCount { segments: segs_total } }]
            };
            // Convert to an explicit polyline.
            // 1) Expand thetas per-arc and collect per-arc counts for diagnostics
            let mut thetas: Vec<f64> = Vec::with_capacity(segs_total + 2);
            let mut arc_counts: Vec<usize> = Vec::with_capacity(arcs.len());
            for arc in &arcs {
                let ts = arc.expand_thetas();
                let n = ts.len();
                if n > 0 {
                    thetas.extend_from_slice(&ts);
                }
                arc_counts.push(n);
            }
            // 2) Map (theta, r) -> (x, y) with negative-radius mapping to opposite angle
            use std::f64::consts::PI;
            let mut pts: Vec<(f64, f64)> = Vec::with_capacity(thetas.len());
            // View clip policy: disable clipping on large canvases to preserve full geometry;
            // keep previous safeguard only for modest sizes.
            let clip_opt: Option<f64> = if (w.min(h) as u32) >= 800 { None } else { Some((w.min(h) as f64) * 0.75) };
            let mut last_xy: Option<(f64, f64)> = None;
            let mut min_x = f64::INFINITY; let mut max_x = f64::NEG_INFINITY;
            let mut min_y = f64::INFINITY; let mut max_y = f64::NEG_INFINITY;
            let mut neg_count = 0usize; let mut pos_count = 0usize;
            for th in thetas {
                let mut r = base.r(th, 0.0);
                let mut th2 = th;
                if r.is_nan() || !r.is_finite() {
                    continue;
                }
                if r < 0.0 {
                    th2 = th + PI;
                    r = -r;
                }
                let mut x = r * th2.cos();
                let mut y = r * th2.sin();
                if let Some(clip) = clip_opt { x = x.clamp(-clip, clip); y = y.clamp(-clip, clip); }
                // Dedup consecutive identical points to avoid zero-length segments
                if Some((x, y)) != last_xy {
                    pts.push((x, y));
                    last_xy = Some((x, y));
                }
                if th < 0.0 { neg_count += 1; } else { pos_count += 1; }
                if x < min_x { min_x = x; }
                if x > max_x { max_x = x; }
                if y < min_y { min_y = y; }
                if y > max_y { max_y = y; }
            }
            tracing::info!(
                target: "pf-backend",
                "polyline diagnostics: arcs={} counts={:?} pts={} neg_th_pts={} pos_th_pts={} xy=[{:.1},{:.1}]x[{:.1},{:.1}] clip={}",
                arcs.len(), arc_counts, pts.len(), neg_count, pos_count, min_x, max_x, min_y, max_y, clip_opt.map(|_| "on").unwrap_or("off")
            );
            // Fallback: if degenerate after clipping, return empty transparent image to avoid panic
            let stroke = south_north::style::Stroke::new(stroke_width, stroke_color);
            let pstyle = south_north::style::PathStyle {
                stroke,
                alpha_filter: 0.85,
                close: false,
                join: south_north::style::PathJoin::Round,
                cap: south_north::style::PathCap::Round,
                pixels_per_seg: None,
            };
            // Build the polyline layer outside the panic boundary and wrap for UnwindSafe
            let layer_poly = south_north::layer::Layer::polyline_style(&pts, pstyle, south_north::style::BlendMode::Normal, 0, false);
            let layers = std::panic::AssertUnwindSafe(vec![layer_poly]);
            // Try polyline path render; if any panic occurs inside south_north SDF/Grid, fall back
            // to safe point rendering masked to [tmin, tmax].
            let try_frame = std::panic::catch_unwind(|| {
                south_north::render::Renderer::render(&*layers, 0.0, (w, h))
            });
            let frame = match try_frame {
                Ok(f) => f,
                Err(_panic) => {
                    tracing::warn!(target: "pf-backend", "polyline raster panic; falling back to points_px mask renderer");
                    // Mask geometry to theta range in Shadow Domain [-SD, SD]
                    let masked = {
                        let base2 = base.clone();
                        let tmin_l = tmin;
                        let tmax_l = tmax;
                        south_north::geometry::arc(move |theta: f64, t: f64| {
                            let sd = south_north::math::SD;
                            let width2 = 2.0 * sd;
                            let theta_proj = (theta + sd).rem_euclid(width2) - sd;
                            if theta_proj < tmin_l || theta_proj > tmax_l { 0.0 } else { base2.r(theta, t) }
                        })
                    };
                    let layer = south_north::layer::Layer::points_px(1.0, masked, None, Some(stroke_color), south_north::style::BlendMode::Normal, 0);
                    // Ensure full opacity in fallback compositing by pre-multiplying via Renderer blend
                    south_north::render::Renderer::render(&[layer.clone()], 0.0, (w, h))
                }
            };
            // south_north -> server output log (raw frame stats)
            let mut rgba = frame.data;
            let mut nonzero_alpha = 0usize;
            let mut min_a: u8 = 255;
            let mut max_a: u8 = 0;
            for px in rgba.chunks(4) {
                let a = px[3];
                if a != 0 { nonzero_alpha += 1; }
                if a < min_a { min_a = a; }
                if a > max_a { max_a = a; }
            }
            tracing::info!(target: "pf-backend", "south_north->server: frame {}x{} raw_alpha: nz={}, min={}, max={}", w, h, nonzero_alpha, min_a, max_a);
            // Composite against opaque black unless transparency explicitly requested
            if !bg_mode_transparent {
                for px in rgba.chunks_mut(4) {
                    let sr = px[0] as f32 / 255.0;
                    let sg = px[1] as f32 / 255.0;
                    let sb = px[2] as f32 / 255.0;
                    let sa = px[3] as f32 / 255.0;
                    // dest = black (0,0,0,1); out = src over dest
                    let r = (sr * sa) * 255.0;
                    let g = (sg * sa) * 255.0;
                    let b = (sb * sa) * 255.0;
                    px[0] = r.clamp(0.0, 255.0) as u8;
                    px[1] = g.clamp(0.0, 255.0) as u8;
                    px[2] = b.clamp(0.0, 255.0) as u8;
                    px[3] = 255;
                }
                tracing::info!(target: "pf-backend", "server: composited over black (opaque)");
            }
            // Encode PNG (RGBA8) with a minimal encoder (signature + IHDR + IDAT + IEND).
            let mut png_bytes = Vec::new();
            // inner helpers copied here
            fn crc32(bytes: &[u8]) -> u32 {
                use std::sync::OnceLock;
                const POLY: u32 = 0xEDB88320;
                static TABLE: OnceLock<[u32; 256]> = OnceLock::new();
                let tbl = TABLE.get_or_init(|| {
                    let mut tbl = [0u32; 256];
                    for i in 0..256 {
                        let mut c = i as u32;
                        for _ in 0..8 {
                            c = if (c & 1) != 0 { (c >> 1) ^ POLY } else { c >> 1 };
                        }
                        tbl[i] = c;
                    }
                    tbl
                });
                let mut c = 0xFFFF_FFFFu32;
                for &b in bytes {
                    c = tbl[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8);
                }
                !c
            }
            fn write_chunk(dst: &mut Vec<u8>, name: &[u8; 4], data: &[u8]) {
                dst.extend_from_slice(&(data.len() as u32).to_be_bytes());
                dst.extend_from_slice(name);
                dst.extend_from_slice(data);
                let mut tmp = Vec::with_capacity(4 + data.len());
                tmp.extend_from_slice(name);
                tmp.extend_from_slice(data);
                let c = crc32(&tmp);
                dst.extend_from_slice(&c.to_be_bytes());
            }
            // PNG signature
            png_bytes.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);
            // IHDR
            let mut ihdr = Vec::with_capacity(13);
            ihdr.extend_from_slice(&(w as u32).to_be_bytes());
            ihdr.extend_from_slice(&(h as u32).to_be_bytes());
            ihdr.push(8);
            ihdr.push(6);
            ihdr.push(0);
            ihdr.push(0);
            ihdr.push(0);
            write_chunk(&mut png_bytes, b"IHDR", &ihdr);
            // IDAT
            let stride = w * 4;
            let mut raw = Vec::with_capacity(h * (1 + stride));
            for y in 0..h {
                raw.push(0);
                raw.extend_from_slice(&rgba[y * stride..(y + 1) * stride]);
            }
            let mut z = Vec::new();
            z.push(0x78);
            z.push(0x01);
            let mut offset = 0usize;
            while offset < raw.len() {
                let remaining = raw.len() - offset;
                let this_len = remaining.min(65_535);
                let bfinal = if offset + this_len >= raw.len() { 0x01 } else { 0x00 };
                z.push(bfinal);
                let len_u16 = this_len as u16;
                let nlen_u16 = !len_u16;
                z.extend_from_slice(&len_u16.to_le_bytes());
                z.extend_from_slice(&nlen_u16.to_le_bytes());
                z.extend_from_slice(&raw[offset..offset + this_len]);
                offset += this_len;
            }
            let mut s1: u32 = 1;
            let mut s2: u32 = 0;
            for &b in &raw {
                s1 = (s1 + b as u32) % 65521;
                s2 = (s2 + s1) % 65521;
            }
            let adler = (s2 << 16) | s1;
            z.extend_from_slice(&adler.to_be_bytes());
            write_chunk(&mut png_bytes, b"IDAT", &z);
            write_chunk(&mut png_bytes, b"IEND", &[]);
            tracing::info!(target: "pf-backend", "server output: png_bytes={} bytes", png_bytes.len());
            (png_bytes, tmin, tmax)
        }),
    )
    .await;

    let (png_bytes, _dbg_tmin, _dbg_tmax) = match result {
        Err(_elapsed) => return Err(ApiError::Timeout),
        Ok(joined) => joined.map_err(|e| ApiError::Internal { detail: Some(format!("render task join error: {}", e)) })?,
    };
    // Optional runtime debug save (env-gated): PFSE_DEBUG_SAVE=1 enables writing PNG to disk.
    // Directory priority:
    // 1) PFSE_DEBUG_SAVE_DIR env var (absolute or relative)
    // 2) OS temp dir + "/pfse-renders"
    if std::env::var("PFSE_DEBUG_SAVE").ok().as_deref() == Some("1") {
        use std::fs;
        use std::path::PathBuf;
        let out_dir: PathBuf = match std::env::var("PFSE_DEBUG_SAVE_DIR") {
            Ok(path) if !path.trim().is_empty() => PathBuf::from(path),
            _ => std::env::temp_dir().join("pfse-renders"),
        };
        if let Err(e) = fs::create_dir_all(&out_dir) {
            tracing::warn!(target = "pf-backend", "debug-save: failed to create dir {:?}: {}", out_dir, e);
        } else {
            // Deterministic filename: render_{hash8}_{size}px.png
            let size_px = w.min(h) as u32;
            // Compute stable hash of bytes for naming; short 8 hex chars
            let hash8 = {
                use sha2::{Digest, Sha256};
                let mut hasher = Sha256::new();
                hasher.update(&png_bytes);
                let full = hasher.finalize();
                let hex = hex::encode(full);
                hex[..8].to_string()
            };
            let fname = format!("render_{}_{}px.png", hash8, size_px);
            let out_path = out_dir.join(&fname);
            match fs::write(&out_path, &png_bytes) {
                Ok(_) => tracing::info!(target = "pf-backend", "debug-save: wrote {:?}", out_path),
                Err(e) => tracing::warn!(target = "pf-backend", "debug-save: failed to write {:?}: {}", out_path, e),
            }
        }
    }
    let resp = axum::http::Response::builder()
        .status(axum::http::StatusCode::OK)
        .header(axum::http::header::CONTENT_TYPE, "image/png")
        .header(axum::http::header::CONTENT_DISPOSITION, "inline; filename=render.png")
        .header(axum::http::header::CACHE_CONTROL, "no-store, no-cache, must-revalidate, proxy-revalidate, max-age=0")
        .body(axum::body::Body::from(png_bytes))
        .unwrap();
    Ok(resp.into_response())
}

/// Validate and render a document-based canvas to PNG bytes.
///
/// Rules:
/// - JSON only; malformed payload → `invalid_json` (400)
/// - width/height must be > 0 and <= `max_render_px` per axis; oversize → 413 (`size_too_large`)
/// - document must contain at least one entry; empty → 400 (`empty_document`)
/// - include_label toggles a deterministic metadata tEXt chunk (`pfse:include_label=true`)
async fn render_doc(State(state): State<AppState>, payload: Result<Json<RenderDocBody>, JsonRejection>) -> Result<axum::response::Response, ApiError> {
    let Json(body) = payload.map_err(|_| ApiError::Invalid { code: "invalid_json".into(), message: "malformed JSON body".into() })?;

    let max_px = state.cfg.max_render_px;
    if body.size.width == 0 || body.size.height == 0 {
        return Err(ApiError::Invalid { code: "size_non_positive".into(), message: "width and height must be > 0".into() });
    }
    if body.size.width > max_px || body.size.height > max_px {
        return Err(ApiError::TooLarge { code: "size_too_large".into(), message: format!("max render size is {} px per axis", max_px).into() });
    }
    if body.document.entries.is_empty() {
        return Err(ApiError::Invalid { code: "empty_document".into(), message: "document must contain at least one entry".into() });
    }

    let include_label = body.include_label;
    let doc = body.document;
    let size = (body.size.width as usize, body.size.height as usize);
    let timeout_ms = state.cfg.render_timeout_ms;

    enum RenderDocFailure {
        Panic,
        Encode,
    }

    let render_task = tokio::task::spawn_blocking(move || -> Result<(Vec<u8>, usize, usize), RenderDocFailure> {
        if std::env::var("PFSE_RENDER_DOC_FAIL").ok().as_deref() == Some("panic") {
            panic!("forced render_doc panic");
        }

        let mut canvas = south_north::canvas::Canvas::new(size);
        for entry in doc.entries {
            canvas.add(entry);
        }

        let frame = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| canvas.render())) {
            Ok(f) => f,
            Err(_) => return Err(RenderDocFailure::Panic),
        };

        if frame.width == 0 || frame.height == 0 || frame.data.len() != frame.width * frame.height * 4 {
            return Err(RenderDocFailure::Encode);
        }

        let mut text_chunks = Vec::new();
        if include_label {
            text_chunks.push(("pfse:include_label".to_string(), "true".to_string()));
        }

        let png_bytes = encode_png_rgba(frame.width, frame.height, &frame.data, &text_chunks);
        Ok((png_bytes, frame.width, frame.height))
    });

    let (png_bytes, _w, _h) = match tokio::time::timeout(Duration::from_millis(timeout_ms), render_task).await {
        Err(_elapsed) => return Err(ApiError::Timeout),
        Ok(joined) => match joined {
            Ok(Ok(res)) => res,
            Ok(Err(RenderDocFailure::Panic)) => return Err(ApiError::RenderFailed { code: "render_failed".into(), message: "render failed".into() }),
            Ok(Err(RenderDocFailure::Encode)) => return Err(ApiError::RenderFailed { code: "render_failed".into(), message: "render failed".into() }),
            Err(e) => {
                if e.is_panic() {
                    return Err(ApiError::RenderFailed { code: "render_failed".into(), message: "render failed".into() });
                }
                return Err(ApiError::Internal { detail: Some(format!("render task join error: {}", e)) });
            }
        },
    };

    let resp = axum::http::Response::builder()
        .status(axum::http::StatusCode::OK)
        .header(axum::http::header::CONTENT_TYPE, "image/png")
        .header(axum::http::header::CONTENT_DISPOSITION, "inline; filename=render_doc.png")
        .header(axum::http::header::CACHE_CONTROL, "no-store, no-cache, must-revalidate, proxy-revalidate, max-age=0")
        .body(axum::body::Body::from(png_bytes))
        .unwrap();

    Ok(resp.into_response())
}

type SnPfSynthArgs = south_north::pf_synth_core::PfSynthArgs;

// Read-only preset endpoints (list + get by hash)
async fn list_presets_handler(State(state): State<AppState>) -> Result<Json<crate::storage::PresetsList>, ApiError> {
    match crate::storage::list_presets(&state.cfg) {
        Ok(list) => Ok(Json(list)),
        Err(e) => Err(storage_err_to_api(e)),
    }
}

async fn get_preset_by_hash(State(state): State<AppState>, Path(hash): Path<String>) -> Result<Json<pf_synth_shared::PfSynthPreset>, ApiError> {
    match crate::storage::read_preset(&state.cfg, &hash) {
        Ok(p) => Ok(Json(p)),
        Err(e) => Err(storage_err_to_api(e)),
    }
}

#[derive(serde::Deserialize)]
struct PostPresetBody {
    preset: pf_synth_shared::PfSynthPreset,
    name: String,
}

#[derive(serde::Deserialize, Default)]
struct PostPresetQuery {
    #[serde(default)]
    fail_on_conflict: Option<u8>,
}

async fn post_preset(
    State(state): State<AppState>,
    Query(q): Query<PostPresetQuery>,
    Json(body): Json<PostPresetBody>,
) -> Result<axum::response::Response, ApiError> {
    let fail = matches!(q.fail_on_conflict, Some(v) if v != 0);
    match crate::storage::write_preset(&state.cfg, &body.name, &body.preset, fail) {
        Ok((hash, final_name)) => {
            let resp_body = serde_json::json!({"hash": hash, "name": final_name});
            let resp = axum::http::Response::builder()
                .status(axum::http::StatusCode::CREATED)
                .header(axum::http::header::CONTENT_TYPE, "application/json")
                .body(axum::body::Body::from(serde_json::to_vec(&resp_body).unwrap()))
                .unwrap();
            Ok(resp)
        }
        Err(e) => Err(storage_err_to_api(e)),
    }
}

async fn delete_preset_by_hash(State(state): State<AppState>, Path(hash): Path<String>) -> Result<axum::response::Response, ApiError> {
    match crate::storage::delete_preset(&state.cfg, &hash) {
        Ok(true) => Ok(axum::http::Response::builder().status(axum::http::StatusCode::OK).body(axum::body::Body::empty()).unwrap()),
        Ok(false) => Err(ApiError::NotFound { code: "not_found".into(), message: "preset not found".into() }),
        Err(e) => Err(storage_err_to_api(e)),
    }
}

fn storage_err_to_api(e: crate::storage::StorageError) -> ApiError {
    use crate::storage::StorageError as SE;
    match e {
        SE::NotFound => ApiError::NotFound { code: "not_found".into(), message: "preset not found".into() },
        SE::NameConflict => ApiError::Conflict { code: "name_conflict".into(), message: "conflicting preset name".into() },
        SE::InvalidPreset(msg) => ApiError::Invalid { code: "invalid_preset".into(), message: msg.into() },
        SE::PresetCorrupt(msg) => ApiError::Invalid { code: "preset_corrupt".into(), message: msg.into() },
        SE::IndexCorrupt(msg) => ApiError::Invalid { code: "index_corrupt".into(), message: msg.into() },
        SE::Io(msg) => ApiError::Internal { detail: Some(format!("storage io: {}", msg)) },
    }
}

fn encode_png_rgba(width: usize, height: usize, rgba: &[u8], text_chunks: &[(String, String)]) -> Vec<u8> {
    assert_eq!(rgba.len(), width * height * 4, "RGBA buffer must match dimensions");

    fn crc32(bytes: &[u8]) -> u32 {
        use std::sync::OnceLock;
        const POLY: u32 = 0xEDB88320;
        static TABLE: OnceLock<[u32; 256]> = OnceLock::new();
        let tbl = TABLE.get_or_init(|| {
            let mut tbl = [0u32; 256];
            for i in 0..256 {
                let mut c = i as u32;
                for _ in 0..8 {
                    c = if (c & 1) != 0 { (c >> 1) ^ POLY } else { c >> 1 };
                }
                tbl[i] = c;
            }
            tbl
        });
        let mut c = 0xFFFF_FFFFu32;
        for &b in bytes {
            c = tbl[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8);
        }
        !c
    }

    fn write_chunk(dst: &mut Vec<u8>, name: &[u8; 4], data: &[u8]) {
        dst.extend_from_slice(&(data.len() as u32).to_be_bytes());
        dst.extend_from_slice(name);
        dst.extend_from_slice(data);
        let mut tmp = Vec::with_capacity(4 + data.len());
        tmp.extend_from_slice(name);
        tmp.extend_from_slice(data);
        let c = crc32(&tmp);
        dst.extend_from_slice(&c.to_be_bytes());
    }

    let mut png_bytes = Vec::new();
    png_bytes.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&(width as u32).to_be_bytes());
    ihdr.extend_from_slice(&(height as u32).to_be_bytes());
    ihdr.push(8);
    ihdr.push(6);
    ihdr.push(0);
    ihdr.push(0);
    ihdr.push(0);
    write_chunk(&mut png_bytes, b"IHDR", &ihdr);

    for (key, val) in text_chunks {
        let mut data = Vec::with_capacity(key.len() + 1 + val.len());
        data.extend_from_slice(key.as_bytes());
        data.push(0);
        data.extend_from_slice(val.as_bytes());
        write_chunk(&mut png_bytes, b"tEXt", &data);
    }

    let stride = width * 4;
    let mut raw = Vec::with_capacity(height * (1 + stride));
    for y in 0..height {
        raw.push(0);
        raw.extend_from_slice(&rgba[y * stride..(y + 1) * stride]);
    }

    let mut z = Vec::new();
    z.push(0x78);
    z.push(0x01);
    let mut offset = 0usize;
    while offset < raw.len() {
        let remaining = raw.len() - offset;
        let this_len = remaining.min(65_535);
        let bfinal = if offset + this_len >= raw.len() { 0x01 } else { 0x00 };
        z.push(bfinal);
        let len_u16 = this_len as u16;
        let nlen_u16 = !len_u16;
        z.extend_from_slice(&len_u16.to_le_bytes());
        z.extend_from_slice(&nlen_u16.to_le_bytes());
        z.extend_from_slice(&raw[offset..offset + this_len]);
        offset += this_len;
    }
    let mut s1: u32 = 1;
    let mut s2: u32 = 0;
    for &b in &raw {
        s1 = (s1 + b as u32) % 65521;
        s2 = (s2 + s1) % 65521;
    }
    let adler = (s2 << 16) | s1;
    z.extend_from_slice(&adler.to_be_bytes());
    write_chunk(&mut png_bytes, b"IDAT", &z);
    write_chunk(&mut png_bytes, b"IEND", &[]);

    png_bytes
}

// Removed preset write endpoints entirely.

// Test routes used by config tests
async fn force_error() -> Result<axum::response::Response, ApiError> {
    Err(ApiError::Internal { detail: Some("forced".into()) })
}

async fn force_timeout() -> Result<axum::response::Response, ApiError> {
    Err(ApiError::Timeout)
}
