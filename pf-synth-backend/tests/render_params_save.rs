use pf_synth_backend::build_app;
use pf_synth_backend::config::Config;
use tower::util::ServiceExt;
use axum::body::to_bytes;

async fn render_and_save(v: &[f64], name: &str) {
    let cfg = Config {
        data_dir: "/tmp".into(),
        render_tmp_dir: "/tmp".into(),
        index_name: "i.json".into(),
        allow_origin: Some("*".into()),
        bind_addr: "127.0.0.1:0".into(),
        fsync_writes: true,
        render_timeout_ms: 20_000,
        max_render_px: 5_600,
    };
    let app = build_app(&cfg);
    let payload = serde_json::json!({
        "params": {
            "v": v,
            "c": 1,
            "y_alpha": 1.0,
            "y_beta": 1.0,
            "e_alpha": 1.0,
            "e_beta": 1.0,
            "r_bias_px": 100.0,
            "r_scale_px": 0.72_f64 * 1400.0
        },
        "size_px": 1400
    });
    let req = axum::http::Request::builder()
        .method("POST")
        .uri("/api/render")
        .header("Content-Type", "application/json")
        .body(axum::body::Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::OK);
    let bytes = to_bytes(resp.into_body(), 20 * 1024 * 1024).await.unwrap();
    // Ensure it's a PNG by signature
    assert!(bytes.len() > 8);
    assert_eq!(&bytes[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    // Write to outcomes/renders for inspection (anchor to crate root)
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("outcomes").join("renders");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{}.png", name));
    std::fs::write(&path, &bytes).unwrap();
    eprintln!("wrote {} ({} bytes)", path.display(), bytes.len());
}

#[tokio::test(flavor = "current_thread")]
async fn render_v_1() {
    render_and_save(&[1.0], "v_1").await;
}

#[tokio::test(flavor = "current_thread")]
async fn render_v_0_1() {
    render_and_save(&[0.0, 1.0], "v_0_1").await;
}

#[tokio::test(flavor = "current_thread")]
async fn render_v_0_1_1() {
    render_and_save(&[0.0, 1.0, 1.0], "v_0_1_1").await;
}

#[tokio::test(flavor = "current_thread")]
async fn render_v_0_1_0_1() {
    render_and_save(&[0.0, 1.0, 0.0, 1.0], "v_0_1_0_1").await;
}
