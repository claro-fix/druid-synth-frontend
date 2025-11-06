pub mod config;
pub mod errors;
pub mod middleware;
pub mod routes;
pub mod storage;

use axum::{
    Router,
    routing::get,
    extract::{Path, State},
    Json,
};
use axum::routing::post;
use axum::body::Bytes;
use axum::response::IntoResponse;
use tower_http::trace::TraceLayer;
use axum::middleware as ax_mw;
use tower_http::cors::{CorsLayer, Any, AllowOrigin};
use routes::health;
#[cfg(debug_assertions)]
use routes::force_error;
use crate::storage::{list_presets, read_preset, write_preset, delete_preset, delete_name_mapping, rename_preset, PresetsList, StorageError};
use pf_synth_shared::PfSynthPreset;
use std::sync::Arc;
use crate::errors::{ApiError, ResultAnyhowExt};
use sdif_crate::preset_adapter::{PrimePowerComponent, write_preset_single_frame};
// Placeholder: We'll wire the actual south_north renderer in a follow-up; for now, generate a simple PNG.
use sdif_crate::types::SdifHeader;
// South North rendering API
use south_north::pf_synth_render::render_preset_frame;
use south_north::pf_synth_preset as sn_types;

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
        .route("/api/presets", get(get_list).post(post_preset))
        .route("/api/presets/:hash", get(get_preset).delete(delete_preset_route))
        .route("/api/presets/:hash/sdif", get(export_preset_sdif))
        .route("/api/render", post(render_png))
        .route("/api/presets/import/sdif", post(import_preset_sdif))
        .route("/api/presets/by-name/:name", axum::routing::delete(delete_by_name))
        .route("/api/presets/rename", axum::routing::post(rename_preset_route))
        .with_state(state)
        .layer(TraceLayer::new_for_http())
        .layer(ax_mw::from_fn(middleware::set_trace_id))
        .layer(cors);

    #[cfg(debug_assertions)]
    let router = router
        .route("/test/force_error", get(force_error))
        .route("/test/force_timeout", get(test_force_timeout));
    #[cfg(not(debug_assertions))]
    let router = router;
    router
}
#[derive(serde::Serialize)]
struct LimitsBody {
    max_render_px: u32,
    render_timeout_ms: u64,
}

async fn get_limits(State(state): State<AppState>) -> Result<Json<LimitsBody>, ApiError> {
    Ok(Json(LimitsBody { max_render_px: state.cfg.max_render_px, render_timeout_ms: state.cfg.render_timeout_ms }))
}

#[cfg(debug_assertions)]
async fn test_force_timeout() -> Result<axum::response::Response, ApiError> {
    Err(ApiError::Timeout)
}


#[derive(serde::Deserialize)]
struct ListQuery {
    filter: Option<String>,
    offset: Option<usize>,
    limit: Option<usize>,
}

async fn get_list(State(state): State<AppState>, axum::extract::Query(q): axum::extract::Query<ListQuery>) -> Result<Json<PresetsList>, ApiError> {
    let mut out = list_presets(&state.cfg).internal_ctx("list_presets")?;
    // filter by substring in name if provided
    if let Some(f) = q.filter.as_deref() {
        out.entries.retain(|e| e.name.contains(f));
    }
    let offset = q.offset.unwrap_or(0);
    let limit = q.limit.unwrap_or(out.entries.len());
    let end = offset.saturating_add(limit).min(out.entries.len());
    let slice: Vec<_> = if offset >= out.entries.len() { vec![] } else { out.entries[offset..end].iter().cloned().collect() };
    out.entries = slice;
    Ok(Json(out))
}

async fn get_preset(State(state): State<AppState>, Path(hash): Path<String>) -> Result<Json<PfSynthPreset>, ApiError> {
    match read_preset(&state.cfg, &hash) {
        Ok(p) => Ok(Json(p)),
        Err(StorageError::NotFound) => Err(ApiError::NotFound { code: "not_found".into(), message: "preset not found".into() }),
        Err(e @ StorageError::PresetCorrupt(_)) | Err(e @ StorageError::Io(_)) => {
            Err(ApiError::Internal { detail: Some(format!("get_preset {}: {}", hash, e)) })
        }
        Err(e) => Err(ApiError::Internal { detail: Some(format!("get_preset {}: {}", hash, e)) }),
    }
}

/// Export a preset as a single-frame SDIF using EOSC/EENV.
async fn export_preset_sdif(State(state): State<AppState>, Path(hash): Path<String>) -> Result<axum::response::Response, ApiError> {
    // Load preset
    let preset = match read_preset(&state.cfg, &hash) {
        Ok(p) => p,
        Err(StorageError::NotFound) => return Err(ApiError::NotFound { code: "not_found".into(), message: "preset not found".into() }),
        Err(e) => return Err(ApiError::Internal { detail: Some(format!("export_preset_sdif {}: {}", hash, e)) }),
    };

    // Map preset activation to components.
    // For spike: interpret Binary/Counts activation vectors as amplitudes per prime index (1-based).
    // prime value lookup via prime_lut::list (deterministic, first N primes).
    let mut components: Vec<PrimePowerComponent> = Vec::new();
    // minimal primes list generator; enough to cover expected_l_len
    fn gen_first_n_primes(n: usize) -> Vec<u64> {
        let mut primes: Vec<u64> = Vec::new();
        let mut candidate: u64 = 2;
        while primes.len() < n {
            let mut is_prime = true;
            let limit = (candidate as f64).sqrt() as u64;
            for &p in &primes {
                if p > limit {
                    break;
                }
                if candidate % p == 0 {
                    is_prime = false;
                    break;
                }
            }
            if is_prime {
                primes.push(candidate);
            }
            candidate += 1;
        }
        primes
    }
    let needed = preset.expected_l_len.max(1);
    let primes = gen_first_n_primes(needed);
    match &preset.activation {
        pf_synth_shared::Activation::Binary { v } => {
            for (i, &on) in v.iter().enumerate() {
                if on {
                    let p = *primes
                        .get(i)
                        .ok_or_else(|| ApiError::Invalid { code: "prime_index_oob".into(), message: format!("no prime for index {}", i).into() })?;
                    components.push(PrimePowerComponent { prime: p, exponent: 1, activation: 1.0 });
                }
            }
        }
        pf_synth_shared::Activation::Counts { v } => {
            for (i, &count) in v.iter().enumerate() {
                if count > 0 {
                    let p = *primes
                        .get(i)
                        .ok_or_else(|| ApiError::Invalid { code: "prime_index_oob".into(), message: format!("no prime for index {}", i).into() })?;
                    components.push(PrimePowerComponent { prime: p, exponent: count as i32, activation: 1.0 });
                }
            }
        }
    }

    // Write to an in-memory buffer
    let mut buf = Vec::new();
    let header = SdifHeader { special_frame_size: 8, spec_version: 3 };
    write_preset_single_frame(&mut buf, &header, 1, &components).map_err(|e| ApiError::Internal { detail: Some(format!("sdif write failed: {}", e)) })?;

    // Respond with application/octet-stream (or application/sdif)
    let resp = axum::http::Response::builder()
        .status(axum::http::StatusCode::OK)
        .header(axum::http::header::CONTENT_TYPE, "application/octet-stream")
        .header(axum::http::header::CONTENT_DISPOSITION, format!("attachment; filename=\"{}.sdif\"", hash))
        .body(axum::body::Body::from(buf))
        .unwrap();
    Ok(resp.into_response())
}

/// Import a single-frame SDIF (EENV/EOSC) into a PfSynthPreset JSON without storing it.
async fn import_preset_sdif(body: Bytes) -> Result<Json<PfSynthPreset>, ApiError> {
    use sdif_crate::consumer::EenvReader;

    // Parse events from SDIF
    let reader = EenvReader::new(&body[..]);
    let events = reader.read_all().map_err(|e| ApiError::Invalid { code: "sdif_parse_failed".into(), message: format!("{}", e).into() })?;

    if events.is_empty() {
        return Err(ApiError::Invalid { code: "no_data_frame".into(), message: "no EENV data frame found".into() });
    }
    if events.len() != 1 {
        return Err(ApiError::Invalid { code: "multiple_frames_unsupported".into(), message: format!("expected 1 frame, found {}", events.len()).into() });
    }
    let ev = &events[0];

    // Helpers
    fn approx_integer(x: f64, eps: f64) -> Option<u128> {
        if !x.is_finite() {
            return None;
        }
        let r = x.round();
        if (x - r).abs() <= eps && r >= 0.0 {
            Some(r as u128)
        } else {
            None
        }
    }
    fn first_prime_factor(n: u128) -> Option<u128> {
        if n % 2 == 0 {
            return Some(2);
        }
        let mut f: u128 = 3;
        while f * f <= n {
            if n % f == 0 {
                return Some(f);
            }
            f += 2;
        }
        None
    }
    fn prime_power(n: u128) -> Option<(u128, u32)> {
        if n < 2 {
            return None;
        }
        if let Some(p) = first_prime_factor(n) {
            let mut m = n;
            let mut k: u32 = 0;
            while m % p == 0 {
                m /= p;
                k += 1;
            }
            if m == 1 {
                Some((p, k))
            } else {
                None
            }
        } else {
            // n is prime
            Some((n, 1))
        }
    }
    fn gen_primes_up_to(limit: u64) -> Vec<u64> {
        let mut primes: Vec<u64> = Vec::new();
        let mut cand: u64 = 2;
        while cand <= limit {
            let mut is_p = true;
            let cap = (cand as f64).sqrt() as u64;
            for &p in &primes {
                if p > cap {
                    break;
                }
                if cand % p == 0 {
                    is_p = false;
                    break;
                }
            }
            if is_p {
                primes.push(cand);
            }
            cand += 1;
        }
        primes
    }
    fn prime_index_of(p: u64) -> usize {
        let primes = gen_primes_up_to(p);
        primes.iter().position(|&x| x == p).map(|i| i + 1).unwrap_or(0)
    }

    // Decide activation shape by presence of exponent > 1
    let eps = 1e-9;
    let mut need_counts = false;
    for part in &ev.partials {
        if part.freq < 0.0 {
            return Err(ApiError::Invalid {
                code: "negative_exponent_unsupported".into(),
                message: "negative frequency encodes negative exponent which is not supported by the current preset model".into(),
            });
        }
        let v = approx_integer(part.freq.abs(), eps).ok_or_else(|| ApiError::Invalid {
            code: "freq_not_integer".into(),
            message: format!("frequency {} not within tolerance of integer", part.freq).into(),
        })?;
        if v < 2 {
            return Err(ApiError::Invalid { code: "freq_too_small".into(), message: "frequency must round to integer >= 2".into() });
        }
        let (_p, k) =
            prime_power(v).ok_or_else(|| ApiError::Invalid { code: "not_prime_power".into(), message: format!("{} is not a pure prime power", v).into() })?;
        if k > 1 {
            need_counts = true;
        }
        if !part.amp.is_finite() || part.amp < 0.0 {
            return Err(ApiError::Invalid { code: "invalid_amplitude".into(), message: "amplitude must be finite and >= 0".into() });
        }
    }

    // Build activation vectors
    if need_counts {
        // Counts: set exponent per prime index to the maximum k seen for that prime.
        let mut max_index = 0usize;
        let mut tmp: Vec<(usize, u32)> = Vec::new();
        for part in &ev.partials {
            let v = approx_integer(part.freq.abs(), eps).unwrap();
            let (p, k) = prime_power(v).unwrap();
            let p_u64 = p as u64;
            let idx = prime_index_of(p_u64);
            if idx == 0 {
                return Err(ApiError::Invalid { code: "prime_index_error".into(), message: format!("failed to compute prime index for {}", p_u64).into() });
            }
            max_index = max_index.max(idx);
            tmp.push((idx, k));
        }
        let mut counts = vec![0u32; max_index];
        for (idx, k) in tmp {
            let e = &mut counts[idx - 1];
            *e = (*e).max(k);
        }
        let preset = PfSynthPreset {
            label: None,
            activation: pf_synth_shared::Activation::Counts { v: counts },
            evolution: pf_synth_shared::Pair { alpha: 0.0, beta: 0.0 },
            yarn: pf_synth_shared::Pair { alpha: 0.0, beta: 0.0 },
            resolution: std::num::NonZeroU32::new(1).unwrap(),
            expected_l_len: max_index,
            version: 1,
        };
        Ok(Json(preset))
    } else {
        // Binary: mark primes present
        let mut max_index = 0usize;
        let mut indices: Vec<usize> = Vec::new();
        for part in &ev.partials {
            let v = approx_integer(part.freq.abs(), eps).unwrap();
            let (p, _k) = prime_power(v).unwrap();
            let idx = prime_index_of(p as u64);
            if idx == 0 {
                return Err(ApiError::Invalid { code: "prime_index_error".into(), message: "failed to compute prime index".into() });
            }
            max_index = max_index.max(idx);
            indices.push(idx);
        }
        let mut binary = vec![false; max_index];
        for idx in indices {
            binary[idx - 1] = true;
        }
        let preset = PfSynthPreset {
            label: None,
            activation: pf_synth_shared::Activation::Binary { v: binary },
            evolution: pf_synth_shared::Pair { alpha: 0.0, beta: 0.0 },
            yarn: pf_synth_shared::Pair { alpha: 0.0, beta: 0.0 },
            resolution: std::num::NonZeroU32::new(1).unwrap(),
            expected_l_len: max_index,
            version: 1,
        };
        Ok(Json(preset))
    }
}

#[derive(serde::Deserialize, Debug, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum RenderSizeLegacy {
    Small,
    Medium,
    Large,
}

impl RenderSizeLegacy {
    fn dims(self) -> (usize, usize) {
        match self {
            RenderSizeLegacy::Small => (512, 512),
            RenderSizeLegacy::Medium => (1080, 1080),
            RenderSizeLegacy::Large => (2160, 2160),
        }
    }
}

#[derive(serde::Deserialize)]
struct RenderBody {
    preset: PfSynthPreset,
    /// Preferred new API: exact square size in pixels.
    #[serde(default)]
    size_px: Option<u32>,
    /// Backwards-compat support for prior clients.
    #[serde(default)]
    size: Option<RenderSizeLegacy>,
    #[serde(default = "default_true")]
    include_label: bool,
}

fn default_true() -> bool {
    true
}

/// Render a PNG image from a full preset payload (no persistence required).
async fn render_png(
    State(state): State<AppState>,
    Json(body): Json<RenderBody>,
) -> Result<axum::response::Response, ApiError> {
    // Contract: Use South North to rasterize layers derived from the preset, then encode RGBA as PNG.
    let (w, h) = if let Some(px) = body.size_px {
        let s = (px.max(1) as usize, px.max(1) as usize);
        s
    } else if let Some(sz) = body.size {
        sz.dims()
    } else {
        // Sensible default if neither provided
        (700, 700)
    };

    // Map preset activation → polar dots at evenly spaced angles; radius scales with count.
    // - Angle θ_k = 2π * k / N
    // - Radius r_k = r_min + norm(count_k) * (r_max - r_min)
    // - Color: fixed orange; optional center label
    // Delegate to south_north preset renderer (convert shared preset to SN preset types)
    fn to_sn_preset(p: &pf_synth_shared::PfSynthPreset) -> sn_types::PfSynthPreset {
        let act = match &p.activation {
            pf_synth_shared::Activation::Binary { v } => sn_types::Activation::Binary { v: v.clone() },
            pf_synth_shared::Activation::Counts { v } => sn_types::Activation::Counts { v: v.clone() },
        };
        sn_types::PfSynthPreset {
            label: p.label.clone(),
            activation: act,
            evolution: sn_types::Pair { alpha: p.evolution.alpha, beta: p.evolution.beta },
            yarn: sn_types::Pair { alpha: p.yarn.alpha, beta: p.yarn.beta },
            resolution: p.resolution,
            expected_l_len: p.expected_l_len,
            version: p.version,
        }
    }
    // Enforce max render size from config to avoid excessive CPU/memory use
    let max_px = state.cfg.max_render_px as usize;
    if w > max_px || h > max_px { return Err(ApiError::Invalid { code: "size_too_large".into(), message: format!("max render size is {} px", max_px).into() }); }

    // Do the heavy work off-thread and bound total time
    let cfg = state.cfg.clone();
    let preset_copy = body.preset.clone();
    let include_label = body.include_label;
    let result = tokio::time::timeout(std::time::Duration::from_millis(cfg.render_timeout_ms), tokio::task::spawn_blocking(move || {
        let sn_preset = {
            let p = &preset_copy;
            let act = match &p.activation {
                pf_synth_shared::Activation::Binary { v } => sn_types::Activation::Binary { v: v.clone() },
                pf_synth_shared::Activation::Counts { v } => sn_types::Activation::Counts { v: v.clone() },
            };
            sn_types::PfSynthPreset {
                label: p.label.clone(),
                activation: act,
                evolution: sn_types::Pair { alpha: p.evolution.alpha, beta: p.evolution.beta },
                yarn: sn_types::Pair { alpha: p.yarn.alpha, beta: p.yarn.beta },
                resolution: p.resolution,
                expected_l_len: p.expected_l_len,
                version: p.version,
            }
        };
        let frame = render_preset_frame(&sn_preset, (w, h), include_label);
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
                for i in 0..256 { let mut c = i as u32; for _ in 0..8 { c = if (c & 1) != 0 { (c >> 1) ^ POLY } else { c >> 1 }; } tbl[i] = c; }
                tbl
            });
            let mut c = 0xFFFF_FFFFu32;
            for &b in bytes { c = tbl[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8); }
            !c
        }
        fn write_chunk(dst: &mut Vec<u8>, name: &[u8; 4], data: &[u8]) {
            dst.extend_from_slice(&(data.len() as u32).to_be_bytes()); dst.extend_from_slice(name); dst.extend_from_slice(data);
            let mut tmp = Vec::with_capacity(4 + data.len()); tmp.extend_from_slice(name); tmp.extend_from_slice(data);
            let c = crc32(&tmp); dst.extend_from_slice(&c.to_be_bytes());
        }
        // PNG signature
        png_bytes.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);
        // IHDR
        let mut ihdr = Vec::with_capacity(13);
        ihdr.extend_from_slice(&(w as u32).to_be_bytes()); ihdr.extend_from_slice(&(h as u32).to_be_bytes());
        ihdr.push(8); ihdr.push(6); ihdr.push(0); ihdr.push(0); ihdr.push(0);
        write_chunk(&mut png_bytes, b"IHDR", &ihdr);
        // IDAT
        let stride = w * 4; let mut raw = Vec::with_capacity(h * (1 + stride));
        for y in 0..h { raw.push(0); raw.extend_from_slice(&rgba[y * stride..(y + 1) * stride]); }
        let mut z = Vec::new(); z.push(0x78); z.push(0x01);
        let mut offset = 0usize; while offset < raw.len() {
            let remaining = raw.len() - offset; let this_len = remaining.min(65_535);
            let bfinal = if offset + this_len >= raw.len() { 0x01 } else { 0x00 };
            z.push(bfinal); let len_u16 = this_len as u16; let nlen_u16 = !len_u16;
            z.extend_from_slice(&len_u16.to_le_bytes()); z.extend_from_slice(&nlen_u16.to_le_bytes());
            z.extend_from_slice(&raw[offset..offset + this_len]); offset += this_len;
        }
        let mut s1: u32 = 1; let mut s2: u32 = 0; for &b in &raw { s1 = (s1 + b as u32) % 65521; s2 = (s2 + s1) % 65521; }
        let adler = (s2 << 16) | s1; z.extend_from_slice(&adler.to_be_bytes());
        write_chunk(&mut png_bytes, b"IDAT", &z);
        write_chunk(&mut png_bytes, b"IEND", &[]);
        png_bytes
    })).await;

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

#[derive(serde::Deserialize)]
struct PostBody {
    preset: PfSynthPreset,
    name: String,
}

async fn post_preset(
    State(state): State<AppState>,
    axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>,
    Json(body): Json<PostBody>,
) -> Result<axum::response::Response, ApiError> {
    let fail_on_conflict = q.get("fail_on_conflict").map(|v| v == "1").unwrap_or(false);
    match write_preset(&state.cfg, &body.name, &body.preset, fail_on_conflict) {
        Ok((hash, final_name)) => {
            let status = axum::http::StatusCode::CREATED;
            let path = crate::storage::preset_file(state.cfg.as_ref(), &hash);
            let json = serde_json::json!({"hash":hash, "path": path.to_string_lossy(), "name": final_name});
            Ok((status, Json(json)).into_response())
        }
        Err(StorageError::NameConflict) => Err(ApiError::Conflict { code: "name_conflict".into(), message: "name already exists".into() }),
        Err(StorageError::InvalidPreset(_)) => Err(ApiError::Invalid { code: "invalid_preset".into(), message: "invalid preset".into() }),
        Err(e @ StorageError::IndexCorrupt(_)) | Err(e @ StorageError::Io(_)) | Err(e @ StorageError::PresetCorrupt(_)) => {
            Err(ApiError::Internal { detail: Some(format!("post_preset {}: {}", &body.name, e)) })
        }
        Err(e) => Err(ApiError::Internal { detail: Some(format!("post_preset {}: {}", &body.name, e)) }),
    }
}

async fn delete_preset_route(State(state): State<AppState>, Path(hash): Path<String>) -> Result<Json<serde_json::Value>, ApiError> {
    let _changed = delete_preset(&state.cfg, &hash).internal_ctx(format!("delete_preset {}", hash))?;
    Ok(Json(serde_json::json!({"ok": true})))
}

async fn delete_by_name(State(state): State<AppState>, Path(name): Path<String>) -> Result<Json<serde_json::Value>, ApiError> {
    let _changed = delete_name_mapping(&state.cfg, &name).internal_ctx(format!("delete_name {}", name))?;
    Ok(Json(serde_json::json!({"ok": true})))
}

#[derive(serde::Deserialize)]
struct RenameBody {
    from: String,
    to: String,
}

async fn rename_preset_route(
    State(state): State<AppState>,
    axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>,
    Json(body): Json<RenameBody>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let fail_on_conflict = q.get("fail_on_conflict").map(|v| v == "1").unwrap_or(false);
    match rename_preset(&state.cfg, &body.from, &body.to, fail_on_conflict) {
        Ok(()) => Ok(Json(serde_json::json!({"ok": true}))),
        Err(StorageError::NotFound) => Err(ApiError::NotFound { code: "not_found".into(), message: format!("name '{}' not found", body.from).into() }),
        Err(StorageError::NameConflict) => Err(ApiError::Conflict { code: "name_conflict".into(), message: "name already exists".into() }),
        Err(e) => Err(ApiError::Internal { detail: Some(format!("rename_preset {} -> {}: {}", body.from, body.to, e)) }),
    }
}
