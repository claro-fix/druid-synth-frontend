//! SDIF export integration test (gated by `sdif-tests` feature).
//! Enable via: `cargo test -p pf-synth-backend --features sdif-tests`.
use pf_synth_backend::{build_app, config::Config};
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;
use http_body_util::BodyExt;
use pf_synth_shared::{PfSynthPreset, Activation, Pair};

#[tokio::test]
async fn export_preset_as_sdif_single_frame() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().to_path_buf();
    let mut cfg = Config::from_env();
    cfg.data_dir = data_dir;
    cfg.ensure_dirs().unwrap();
    let app = build_app(&cfg);

    // Create a simple preset
    let preset = PfSynthPreset {
        label: Some("test".into()),
        activation: Activation::Binary { v: vec![true, false, true] },
        evolution: Pair { alpha: 0.0, beta: 0.0 },
        yarn: Pair { alpha: 0.0, beta: 0.0 },
        resolution: std::num::NonZeroU32::new(1).unwrap(),
        expected_l_len: 3,
        version: 1,
    };

    let req = Request::builder()
        .method("POST")
        .uri("/api/presets")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&serde_json::json!({"preset": preset, "name": "exp"})).unwrap()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    let hash = json.get("hash").unwrap().as_str().unwrap().to_string();

    // Export as SDIF
    let req2 = Request::builder().method("GET").uri(format!("/api/presets/{}/sdif", hash)).body(Body::empty()).unwrap();
    let res2 = app.oneshot(req2).await.unwrap();
    assert_eq!(res2.status(), StatusCode::OK);
    let body2 = res2.into_body().collect().await.unwrap().to_bytes();
    assert!(body2.len() > 16);
    assert_eq!(&body2[0..4], b"SDIF");
}
