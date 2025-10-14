pub mod config;
pub mod errors;
pub mod routes;
pub mod storage;
pub mod middleware;

use axum::{ Router, routing::get, extract::{Path, State}, Json };
use axum::response::IntoResponse;
use tower_http::trace::TraceLayer;
use axum::middleware as ax_mw;
use tower_http::cors::{CorsLayer, Any, AllowOrigin};
use routes::health;
#[cfg(debug_assertions)]
use routes::force_error;
use crate::storage::{list_presets, read_preset, write_preset, delete_preset, PresetsList, StorageError};
use pf_synth_shared::PfSynthPreset;
use std::sync::Arc;
use crate::errors::{ApiError, ResultAnyhowExt};

#[derive(Clone)]
struct AppState {
    cfg: Arc<config::Config>,
}

pub fn build_app(cfg: &config::Config) -> Router {
    // CORS from config: "*" => any, else comma-separated list of origins
    let cors = match cfg.allow_origin.as_deref() {
        None => CorsLayer::very_permissive(),
        Some("*") => CorsLayer::new()
            .allow_methods(Any)
            .allow_headers(Any)
            .allow_origin(Any),
        Some(list) => {
            let origins: Vec<_> = list
                .split(',')
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .filter_map(|s| s.parse().ok())
                .collect();
            let allow = AllowOrigin::list(origins);
            CorsLayer::new().allow_methods(Any).allow_headers(Any).allow_origin(allow)
        }
    };

    let state = AppState { cfg: Arc::new(cfg.clone()) };

    let router = Router::new()
        .route("/health", get(health))
        .route("/api/presets", get(get_list).post(post_preset))
        .route("/api/presets/:hash", get(get_preset).delete(delete_preset_route))
        .with_state(state)
    .layer(TraceLayer::new_for_http())
    .layer(ax_mw::from_fn(middleware::set_trace_id))
        .layer(cors);

    #[cfg(debug_assertions)]
    let router = router.route("/test/force_error", get(force_error));
    #[cfg(not(debug_assertions))]
    let router = router;
    router
}

async fn get_list(State(state): State<AppState>) -> Result<Json<PresetsList>, ApiError> {
    let out = list_presets(&state.cfg).internal_ctx("list_presets")?;
    Ok(Json(out))
}

async fn get_preset(State(state): State<AppState>, Path(hash): Path<String>) -> Result<Json<PfSynthPreset>, ApiError> {
    match read_preset(&state.cfg, &hash) {
        Ok(p) => Ok(Json(p)),
        Err(StorageError::NotFound) => Err(ApiError::NotFound { code: "not_found".into(), message: "preset not found".into() }),
    Err(e @ StorageError::PresetCorrupt(_)) | Err(e @ StorageError::Io(_)) => Err(ApiError::Internal { detail: Some(format!("get_preset {}: {}", hash, e)) }),
    Err(e) => Err(ApiError::Internal { detail: Some(format!("get_preset {}: {}", hash, e)) }),
    }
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
