use pf_synth_backend::{build_app, config::Config};
use tower::util::ServiceExt;

fn temp_config() -> Config {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("data");
    std::fs::create_dir_all(&data_dir).unwrap();
    Config {
        data_dir,
        render_tmp_dir: dir.path().join("renders"),
        index_name: "index-test.json".to_string(),
        allow_origin: None,
        bind_addr: "127.0.0.1:0".to_string(),
        // render limits reasonable defaults for tests
        max_render_px: 4096,
        render_timeout_ms: 10_000,
        fsync_writes: false,
    }
}

#[tokio::test]
async fn list_empty_and_get_404() {
    let cfg = temp_config();
    let app = build_app(&cfg);

    // list is empty
    let resp = app
        .clone()
        .oneshot(
            axum::http::Request::builder()
                .uri("/api/presets")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::OK);
    let body = axum::body::to_bytes(resp.into_body(), 16 * 1024).await.unwrap();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(v, serde_json::json!({"entries": []}));

    // get missing hash -> 404
    let resp = app
        .clone()
        .oneshot(
            axum::http::Request::builder()
                .uri("/api/presets/does-not-exist")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::NOT_FOUND);
}
