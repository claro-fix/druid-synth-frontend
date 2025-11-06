use pf_synth_backend::{build_app, config::Config};
use axum::{body::Body, http::Request};
use http_body_util::BodyExt as _;
use tower::ServiceExt;

#[tokio::test(flavor = "current_thread")]
async fn oversize_render_is_rejected_with_clear_code() {
    let tmp = tempfile::tempdir().unwrap();
    let cfg = Config {
        data_dir: tmp.path().join("data"),
        render_tmp_dir: tmp.path().join("renders"),
        index_name: "index.json".into(),
        allow_origin: None,
        bind_addr: "127.0.0.1:0".into(),
        fsync_writes: true,
        render_timeout_ms: 20_000,
        max_render_px: 700,
    };
    let app = build_app(&cfg);

    // Request with size above max
    let payload = serde_json::json!({
        "preset": {
            "label": null,
            "activation": {"kind": "binary", "v": [false, false, false, false]},
            "evolution": {"alpha": 0.0, "beta": 0.0},
            "yarn": {"alpha": 0.0, "beta": 0.0},
            "resolution": 1,
            "expected_l_len": 4,
            "version": 1
        },
        "size_px": 1024,
        "include_label": true
    });
    let req = Request::builder()
        .method("POST")
        .uri("/api/render")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::BAD_REQUEST);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(v.get("code").unwrap(), "size_too_large");
}
