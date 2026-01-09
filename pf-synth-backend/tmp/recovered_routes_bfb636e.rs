use axum::{response::IntoResponse};
use serde::Serialize;

#[derive(Serialize)]
struct Health {
    ok: bool,
}

pub async fn health() -> impl IntoResponse {
    axum::Json(Health { ok: true })
}
