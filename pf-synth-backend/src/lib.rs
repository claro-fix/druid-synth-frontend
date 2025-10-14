pub mod config;
pub mod errors;
pub mod routes;

use axum::{Router, routing::get};
use tower_http::trace::TraceLayer;
use routes::health;

pub fn build_app(_config: &config::Config) -> Router {
    let cors = tower_http::cors::CorsLayer::very_permissive(); // tighten later via env

    Router::new()
        .route("/health", get(health))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
}
