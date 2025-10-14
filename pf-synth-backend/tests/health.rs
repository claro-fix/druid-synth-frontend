use pf_synth_backend::{build_app, config::Config};
use tower::util::ServiceExt; // for `oneshot`
use axum::body::to_bytes;

#[tokio::test]
async fn health_ok() {
    let cfg = Config::from_env();
    let app = build_app(&cfg);

    let response = app
        .oneshot(axum::http::Request::builder().uri("/health").body(axum::body::Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), axum::http::StatusCode::OK);

    let body_bytes = to_bytes(response.into_body(), 16 * 1024).await.unwrap();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(body, serde_json::json!({"ok": true}));
}
