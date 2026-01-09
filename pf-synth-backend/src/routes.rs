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

// No-op: preset list handler now lives in lib.rs with full storage-backed impl.
