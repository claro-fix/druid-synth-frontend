pub mod config;
pub mod errors;
pub mod middleware;
pub mod routes;
pub mod storage;
pub mod validation;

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
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use crate::errors::ApiError;
use pf_synth_shared::CanvasDocument;
// South North rendering API (params-only)

#[derive(Clone)]
struct AppState {
    cfg: Arc<config::Config>,
    render_gate: Arc<tokio::sync::Semaphore>,
    render_active_jobs: Arc<AtomicUsize>,
    render_queued_jobs: Arc<AtomicUsize>,
}

fn decrement_counter(counter: &AtomicUsize) -> usize {
    loop {
        let current = counter.load(Ordering::SeqCst);
        if current == 0 {
            return 0;
        }
        if counter.compare_exchange(current, current - 1, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
            return current - 1;
        }
    }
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

    let state = AppState {
        cfg: Arc::new(cfg.clone()),
        render_gate: Arc::new(tokio::sync::Semaphore::new(cfg.max_render_concurrency as usize)),
        render_active_jobs: Arc::new(AtomicUsize::new(0)),
        render_queued_jobs: Arc::new(AtomicUsize::new(0)),
    };

    // Static expected assets for parity debug (PNG files). Directory path relative to working dir.
    let expected_dir = std::path::PathBuf::from("./data/renders/halves_expected");

    let router = Router::new()
        .route("/health", get(health))
        .route("/api/health", get(health))
        // presets API
        .route("/api/presets", get(list_presets_handler).post(post_preset))
        .route("/api/presets/:hash", get(get_preset_by_hash).delete(delete_preset_by_hash))
        .route("/api/limits", get(get_limits))
        .route("/api/render_queue", get(get_render_queue))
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

#[derive(serde::Serialize)]
struct RenderQueueBody {
    max_concurrency: u32,
    active_jobs: usize,
    queued_jobs: usize,
}

async fn get_limits(State(state): State<AppState>) -> Result<Json<LimitsBody>, ApiError> {
    Ok(Json(LimitsBody { max_render_px: state.cfg.max_render_px, render_timeout_ms: state.cfg.render_timeout_ms }))
}

async fn get_render_queue(State(state): State<AppState>) -> Result<Json<RenderQueueBody>, ApiError> {
    Ok(Json(RenderQueueBody {
        max_concurrency: state.cfg.max_render_concurrency,
        active_jobs: state.render_active_jobs.load(Ordering::SeqCst),
        queued_jobs: state.render_queued_jobs.load(Ordering::SeqCst),
    }))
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

    // Validate all activation vectors in the document (all entries must be non-empty and not all zero)
    use crate::validation::validate_activations;
    for entry in &body.document.entries {
        validate_activations(&entry.args.v)?;
    }

    let include_label = body.include_label;
    let doc = body.document;
    let size = (body.size.width as usize, body.size.height as usize);
    let timeout_ms = state.cfg.render_timeout_ms;
    let max_concurrency = state.cfg.max_render_concurrency;

    let queued_now = state.render_queued_jobs.fetch_add(1, Ordering::SeqCst) + 1;
    tracing::info!(
        target: "pf-backend",
        queued_jobs = queued_now,
        active_jobs = state.render_active_jobs.load(Ordering::SeqCst),
        max_concurrency,
        "render_doc queue_enter"
    );

    let permit = match state.render_gate.clone().acquire_owned().await {
        Ok(p) => p,
        Err(_) => {
            decrement_counter(state.render_queued_jobs.as_ref());
            return Err(ApiError::Internal { detail: Some("render gate unavailable".into()) });
        }
    };
    let queued_after = decrement_counter(state.render_queued_jobs.as_ref());
    let active_after_acquire = state.render_active_jobs.fetch_add(1, Ordering::SeqCst) + 1;
    tracing::info!(
        target: "pf-backend",
        queued_jobs = queued_after,
        active_jobs = active_after_acquire,
        max_concurrency,
        "render_doc permit_acquired"
    );

    enum RenderDocFailure {
        Panic,
        Encode,
    }

    tracing::info!(
        target: "pf-backend",
        width = size.0,
        height = size.1,
        include_label,
        "render_doc render_start"
    );

    let render_task = tokio::task::spawn_blocking(move || -> Result<(Vec<u8>, usize, usize), RenderDocFailure> {
        if std::env::var("PFSE_RENDER_DOC_FAIL").ok().as_deref() == Some("panic") {
            panic!("forced render_doc panic");
        }

        if let Some(delay_ms) = std::env::var("PFSE_RENDER_DOC_DELAY_MS").ok().and_then(|s| s.parse::<u64>().ok()) {
            if delay_ms > 0 {
                std::thread::sleep(Duration::from_millis(delay_ms));
            }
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

    let (join_tx, join_rx) = tokio::sync::oneshot::channel::<Result<Result<(Vec<u8>, usize, usize), RenderDocFailure>, tokio::task::JoinError>>();
    let active_jobs = state.render_active_jobs.clone();
    tokio::spawn(async move {
        let joined = render_task.await;
        let active_after_finish = decrement_counter(active_jobs.as_ref());
        tracing::info!(
            target: "pf-backend",
            active_jobs = active_after_finish,
            "render_doc render_finish"
        );
        let _ = join_tx.send(joined);
        drop(permit);
    });

    let (png_bytes, _w, _h) = match tokio::time::timeout(Duration::from_millis(timeout_ms), join_rx).await {
        Err(_elapsed) => {
            tracing::warn!(
                target: "pf-backend",
                active_jobs = state.render_active_jobs.load(Ordering::SeqCst),
                queued_jobs = state.render_queued_jobs.load(Ordering::SeqCst),
                timeout_ms,
                "render_doc timeout"
            );
            return Err(ApiError::Timeout);
        }
        Ok(Err(_closed)) => {
            tracing::warn!(target: "pf-backend", "render_doc join channel closed");
            return Err(ApiError::Internal { detail: Some("render task join channel closed".into()) });
        }
        Ok(Ok(joined)) => match joined {
            Ok(Ok(res)) => res,
            Ok(Err(RenderDocFailure::Panic)) => {
                tracing::warn!(target: "pf-backend", "render_doc panic during render");
                return Err(ApiError::RenderFailed { code: "render_failed".into(), message: "render failed".into() });
            }
            Ok(Err(RenderDocFailure::Encode)) => {
                tracing::warn!(target: "pf-backend", "render_doc encode validation failure");
                return Err(ApiError::RenderFailed { code: "render_failed".into(), message: "render failed".into() });
            }
            Err(e) => {
                if e.is_panic() {
                    tracing::warn!(target: "pf-backend", "render_doc join panic");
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

    tracing::info!(
        target: "pf-backend",
        active_jobs = state.render_active_jobs.load(Ordering::SeqCst),
        queued_jobs = state.render_queued_jobs.load(Ordering::SeqCst),
        "render_doc response_ok"
    );

    Ok(resp.into_response())
}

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
    // Validate activation values before writing preset
    use crate::validation::validate_activations;
    // Accept both variants, but treat as f64 for validation (Binary: 1.0/0.0, Counts: as f64)
    let activations: Vec<f64> = match &body.preset.activation {
        pf_synth_shared::Activation::Counts { v } => v.iter().map(|&x| x as f64).collect(),
        pf_synth_shared::Activation::Binary { v } => v.iter().map(|&b| if b { 1.0 } else { 0.0 }).collect(),
    };
    validate_activations(&activations)?;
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
