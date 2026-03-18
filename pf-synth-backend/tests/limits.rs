use pf_synth_backend::{build_app, config::Config};
use tower::ServiceExt;
use axum::body::to_bytes;

#[tokio::test]
async fn get_limits_returns_configured_values() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg = Config {
        data_dir: tmp.path().join("data"),
        render_tmp_dir: tmp.path().join("renders"),
        index_name: "index.json".into(),
        allow_origin: None,
        bind_addr: "127.0.0.1:0".into(),
        fsync_writes: true,
        render_timeout_ms: 1234,
        max_render_px: 2048,
        max_render_concurrency: 4,
    };
    let app = build_app(&cfg);
    let resp = app.clone().oneshot(axum::http::Request::builder().uri("/api/limits").body(axum::body::Body::empty()).unwrap()).await.unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::OK);
    let bytes = to_bytes(resp.into_body(), 8 * 1024).await.unwrap();
    let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(v.get("max_render_px").unwrap().as_u64().unwrap(), 2048);
    assert_eq!(v.get("render_timeout_ms").unwrap().as_u64().unwrap(), 1234);
}
