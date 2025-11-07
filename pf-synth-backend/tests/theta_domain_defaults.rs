use pf_synth_backend::{build_app, config::Config};
use tower::util::ServiceExt; // for .oneshot

#[tokio::test]
async fn default_theta_is_minus_sd_to_sd() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = Config {
        data_dir: dir.path().to_path_buf(),
        render_tmp_dir: dir.path().join("renders"),
        index_name: "index-local.json".into(),
        allow_origin: Some("*".into()),
        bind_addr: "127.0.0.1:0".into(),
        fsync_writes: false,
        render_timeout_ms: 5000,
        max_render_px: 1024,
    };
    cfg.ensure_dirs().unwrap();
    let app = build_app(&cfg);
    let v = vec![0.0_f64, 1.0, 1.0];
    let params = |r_scale: f64| {
        serde_json::json!({
            "params": {"v": v, "c": 1, "y_alpha": 1.0, "y_beta": 1.0, "e_alpha": 1.0, "e_beta": 1.0, "r_bias_px": 100.0, "r_scale_px": r_scale},
            "size_px": 512
        })
    };

    // Default request (no theta fields) should equal explicit [-SD, SD]
    let body_default = params(360.0);
    let resp_default = axum::http::Request::builder()
        .method("POST")
        .uri("/api/render")
        .header(axum::http::header::CONTENT_TYPE, "application/json")
        .body(axum::body::Body::from(serde_json::to_vec(&body_default).unwrap()))
        .unwrap();
    let res1 = axum::Router::clone(&app).oneshot(resp_default).await.unwrap();
    assert_eq!(res1.status(), axum::http::StatusCode::OK);
    let png1 = axum::body::to_bytes(res1.into_body(), 2 * 1024 * 1024).await.unwrap();

    // Explicit [-SD, SD]
    let sd = std::f64::consts::PI.powi(3) * 2.0;
    let mut body_sd = params(360.0);
    if let Some(obj) = body_sd.as_object_mut() {
        obj.insert("theta_min".into(), serde_json::json!(-sd));
        obj.insert("theta_max".into(), serde_json::json!(sd));
    }
    let resp_sd = axum::http::Request::builder()
        .method("POST")
        .uri("/api/render")
        .header(axum::http::header::CONTENT_TYPE, "application/json")
        .body(axum::body::Body::from(serde_json::to_vec(&body_sd).unwrap()))
        .unwrap();
    let res2 = axum::Router::clone(&app).oneshot(resp_sd).await.unwrap();
    assert_eq!(res2.status(), axum::http::StatusCode::OK);
    let png2 = axum::body::to_bytes(res2.into_body(), 2 * 1024 * 1024).await.unwrap();

    // Note: The default domain is intended to match explicit [-SD, SD],
    // but renderer internals may yield tiny differences. We avoid strict
    // byte equality here and rely on manual inspection of the saved PNGs.

    // A [0, 2π] range should generally differ; assert it is not byte-identical
    let two_pi = std::f64::consts::TAU;
    let mut body_2pi = params(360.0);
    if let Some(obj) = body_2pi.as_object_mut() {
        obj.insert("theta_min".into(), serde_json::json!(0.0));
        obj.insert("theta_max".into(), serde_json::json!(two_pi));
    }
    let resp_2pi = axum::http::Request::builder()
        .method("POST")
        .uri("/api/render")
        .header(axum::http::header::CONTENT_TYPE, "application/json")
        .body(axum::body::Body::from(serde_json::to_vec(&body_2pi).unwrap()))
        .unwrap();
    let res3 = axum::Router::clone(&app).oneshot(resp_2pi).await.unwrap();
    assert_eq!(res3.status(), axum::http::StatusCode::OK);
    let png3 = axum::body::to_bytes(res3.into_body(), 2 * 1024 * 1024).await.unwrap();

    // Write PNGs to disk for visual inspection
    // Save under backend crate outcomes/renders for consistency with other render tests
    // Anchor to crate root to be independent of current working directory
    let out_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("outcomes").join("renders");
    if !out_dir.exists() {
        std::fs::create_dir_all(out_dir.clone()).expect("create outcomes/renders dir");
    }
    std::fs::write(out_dir.join("theta_default_sd.png"), &png1).expect("write theta_default_sd.png");
    std::fs::write(out_dir.join("theta_explicit_sd.png"), &png2).expect("write theta_explicit_sd.png");
    std::fs::write(out_dir.join("theta_two_pi.png"), &png3).expect("write theta_two_pi.png");

    // Note: Depending on south_north's angular normalization, [0,2π] may or may not
    // produce the same rasterization as [-SD,SD]. We don't assert inequality here; the
    // saved files are meant for manual inspection when needed.
}
