use axum::{response::IntoResponse};
use serde::Serialize;
use crate::errors::ApiError;

#[derive(Serialize)]
struct Health {
    ok: bool,
}

pub async fn health() -> impl IntoResponse {
    axum::Json(Health { ok: true })
}

#[cfg(debug_assertions)]
pub async fn force_error() -> Result<axum::Json<serde_json::Value>, ApiError> {
    Err(ApiError::Internal { detail: None })
}

// Temporary stub for the editor's initial presets fetch. Returns empty list.
#[derive(Serialize)]
struct PresetsList {
    presets: Vec<serde_json::Value>,
}

pub async fn list_presets() -> impl IntoResponse {
    tracing::info!(target: "pf-backend", "GET /api/presets (stub)");
    axum::Json(PresetsList { presets: vec![] })
}
