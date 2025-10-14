pub mod config;
pub mod errors;
pub mod routes;
pub mod storage;

use axum::{
    Router,
    routing::get,
    extract::{Path, State},
    Json,
};
use axum::response::IntoResponse;
use tower_http::trace::TraceLayer;
use routes::health;
use crate::storage::{list_presets, read_preset, write_preset, delete_preset, PresetsList};
use pf_synth_shared::PfSynthPreset;
use std::sync::Arc;

#[derive(Clone)]
struct AppState {
    cfg: Arc<config::Config>,
}

pub fn build_app(cfg: &config::Config) -> Router {
    let cors = tower_http::cors::CorsLayer::very_permissive(); // tighten later via env

    let state = AppState { cfg: Arc::new(cfg.clone()) };

    Router::new()
        .route("/health", get(health))
        .route("/api/presets", get(get_list).post(post_preset))
        .route("/api/presets/:hash", get(get_preset).delete(delete_preset_route))
        .with_state(state)
        .layer(TraceLayer::new_for_http())
        .layer(cors)
}

async fn get_list(State(state): State<AppState>) -> Json<PresetsList> {
    let out = list_presets(&state.cfg).expect("list presets");
    Json(out)
}

async fn get_preset(State(state): State<AppState>, Path(hash): Path<String>) -> axum::response::Response {
    match read_preset(&state.cfg, &hash) {
        Ok(p) => Json(p).into_response(),
        Err(_) => (axum::http::StatusCode::NOT_FOUND, Json(serde_json::json!({"code":"not_found","message":"preset not found"}))).into_response(),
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
) -> axum::response::Response {
    let fail_on_conflict = q.get("fail_on_conflict").map(|v| v == "1").unwrap_or(false);
    match write_preset(&state.cfg, &body.name, &body.preset, fail_on_conflict) {
        Ok((hash, final_name)) => {
            let status = axum::http::StatusCode::CREATED;
            let path = crate::storage::preset_file(state.cfg.as_ref(), &hash);
            let json = serde_json::json!({"hash":hash, "path": path.to_string_lossy(), "name": final_name});
            (status, Json(json)).into_response()
        }
        Err(e) if e.to_string() == "name_conflict" => {
            (axum::http::StatusCode::CONFLICT, Json(serde_json::json!({"code":"name_conflict","message":"name already exists"}))).into_response()
        }
        Err(_) => (axum::http::StatusCode::BAD_REQUEST, Json(serde_json::json!({"code":"invalid_preset","message":"invalid preset"}))).into_response(),
    }
}

async fn delete_preset_route(State(state): State<AppState>, Path(hash): Path<String>) -> Json<serde_json::Value> {
    let _changed = delete_preset(&state.cfg, &hash).unwrap_or(false);
    Json(serde_json::json!({"ok": true}))
}
