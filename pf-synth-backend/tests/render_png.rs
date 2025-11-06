use axum::{body::Body, http::Request};
use http_body_util::BodyExt as _;
use tower::ServiceExt;

#[tokio::test(flavor = "current_thread")]
async fn post_render_png_small() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = pf_synth_backend::config::Config {
        data_dir: dir.path().to_path_buf(),
        render_tmp_dir: dir.path().join("renders"),
        index_name: "index-local.json".into(),
        allow_origin: Some("*".into()),
        bind_addr: "127.0.0.1:0".into(),
        fsync_writes: false,
        render_timeout_ms: 10_000,
        max_render_px: 5_600,
    };
    cfg.ensure_dirs().unwrap();
    let app = pf_synth_backend::build_app(&cfg);

    // Minimal preset (binary zeros)
    let preset = pf_synth_shared::PfSynthPreset {
        label: None,
        activation: pf_synth_shared::Activation::Binary { v: vec![false; 8] },
        evolution: pf_synth_shared::Pair { alpha: 0.0, beta: 0.0 },
        yarn: pf_synth_shared::Pair { alpha: 0.0, beta: 0.0 },
        resolution: std::num::NonZeroU32::new(1).unwrap(),
        expected_l_len: 8,
        version: 1,
    };
    let body = serde_json::json!({
        "preset": preset,
        "size": "small",
        "include_label": true
    });

    let req = Request::builder()
        .method("POST")
        .uri("/api/render")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&body).unwrap()))
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), 200);
    let ct = resp.headers().get(axum::http::header::CONTENT_TYPE).unwrap().to_str().unwrap();
    assert_eq!(ct, "image/png");
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    // PNG signature
    let sig = &bytes[..8];
    assert_eq!(sig, &[137, 80, 78, 71, 13, 10, 26, 10]);
    // The payload should be non-trivial (> 1KB) for a 512x512 image with simple content.
    assert!(bytes.len() > 1024);
}

#[tokio::test(flavor = "current_thread")]
async fn oversize_render_is_rejected_quickly() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = pf_synth_backend::config::Config {
        data_dir: dir.path().to_path_buf(),
        render_tmp_dir: dir.path().join("renders"),
        index_name: "index-local.json".into(),
        allow_origin: Some("*".into()),
        bind_addr: "127.0.0.1:0".into(),
        fsync_writes: false,
        render_timeout_ms: 1_000,
        max_render_px: 512,
    };
    cfg.ensure_dirs().unwrap();
    let app = pf_synth_backend::build_app(&cfg);

    let preset = pf_synth_shared::PfSynthPreset {
        label: None,
        activation: pf_synth_shared::Activation::Binary { v: vec![false; 8] },
        evolution: pf_synth_shared::Pair { alpha: 0.0, beta: 0.0 },
        yarn: pf_synth_shared::Pair { alpha: 0.0, beta: 0.0 },
        resolution: std::num::NonZeroU32::new(1).unwrap(),
        expected_l_len: 8,
        version: 1,
    };
    let body = serde_json::json!({
        "preset": preset,
        "size_px": 1024,
        "include_label": false
    });

    let req = Request::builder()
        .method("POST")
        .uri("/api/render")
        .header("content-type", "application/json")
        .body(axum::body::Body::from(serde_json::to_vec(&body).unwrap()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::BAD_REQUEST);
}
