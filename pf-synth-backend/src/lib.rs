pub mod config;
pub mod errors;
pub mod middleware;
pub mod routes;
pub mod storage;

use axum::{Router, routing::get, extract::State, Json};
use axum::routing::post;
use axum::response::IntoResponse;
use tower_http::trace::TraceLayer;
use axum::middleware as ax_mw;
use tower_http::cors::{CorsLayer, Any, AllowOrigin};
use routes::health;
use std::sync::Arc;
use crate::errors::ApiError;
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

    let router = Router::new()
        .route("/health", get(health))
        .route("/api/health", get(health))
        .route("/api/limits", get(get_limits))
        .route("/api/render", post(render_png))
        // test helpers
        .route("/test/force_error", get(force_error))
        .route("/test/force_timeout", get(force_timeout))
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

// No legacy size enum, only exact size_px is supported.

#[derive(serde::Deserialize)]
struct RenderBody {
    params: SnPfSynthArgs,
    #[serde(default)]
    size_px: Option<u32>,
}

// No include_label or legacy defaults.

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
    let result = tokio::time::timeout(
        std::time::Duration::from_millis(cfg.render_timeout_ms),
        tokio::task::spawn_blocking(move || {
            let slices = [south_north::pf_synth_core::ThetaRangeStyle {
                theta_min: -south_north::math::SD,
                theta_max: south_north::math::SD,
                point_px: None,
                stroke: Some(south_north::style::Stroke::new(2.0, south_north::style::Color::WHITE)),
                fill: Some(south_north::style::Color::new(0.2, 0.8, 1.0, 0.35)),
                blend: south_north::style::BlendMode::Overlay,
                z: 0,
            }];
            let frame = south_north::pf_synth_core::render_pf_synth_frame(args, &slices, (w, h), false);
            // Encode PNG (RGBA8) with a minimal encoder (signature + IHDR + IDAT + IEND).
            let rgba = frame.data;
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
            png_bytes
        }),
    )
    .await;

    let png_bytes = match result {
        Err(_elapsed) => return Err(ApiError::Timeout),
        Ok(joined) => joined.map_err(|e| ApiError::Internal { detail: Some(format!("render task join error: {}", e)) })?,
    };
    let resp = axum::http::Response::builder()
        .status(axum::http::StatusCode::OK)
        .header(axum::http::header::CONTENT_TYPE, "image/png")
        .header(axum::http::header::CONTENT_DISPOSITION, "inline; filename=render.png")
        .body(axum::body::Body::from(png_bytes))
        .unwrap();
    Ok(resp.into_response())
}

type SnPfSynthArgs = south_north::pf_synth_core::PfSynthArgs;

// Removed preset CRUD endpoints entirely.

// Test routes used by config tests
async fn force_error() -> Result<axum::response::Response, ApiError> {
    Err(ApiError::Internal { detail: Some("forced".into()) })
}

async fn force_timeout() -> Result<axum::response::Response, ApiError> {
    Err(ApiError::Timeout)
}
