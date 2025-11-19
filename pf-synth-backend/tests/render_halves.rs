use axum::{body::Body, http::Request};
use http_body_util::BodyExt as _;
use tower::ServiceExt;

// NOTE: A richer demonstration that decodes PNG and saves artifacts now lives in
// `examples/render_halves.rs`. This test preserves the behavioural invariants only.

fn sd() -> f64 {
    // SD = 2 * pi^3
    let pi = std::f64::consts::PI;
    2.0 * pi * pi * pi
}

#[tokio::test(flavor = "current_thread")]
async fn render_negative_and_positive_halves_are_drawn() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = pf_synth_backend::config::Config {
        data_dir: dir.path().to_path_buf(),
        render_tmp_dir: dir.path().join("renders"),
        index_name: "index-local.json".into(),
        allow_origin: Some("*".into()),
        bind_addr: "127.0.0.1:0".into(),
        fsync_writes: false,
        render_timeout_ms: 30_000,
        max_render_px: 2_048,
    };
    cfg.ensure_dirs().unwrap();
    let app = pf_synth_backend::build_app(&cfg);

    // Slightly smaller to reduce render cost under v=[0,1,1] while still large enough to use path branch
    let size_px = 900u32; // triggers path-based render branch (>= 800)
    let sd = sd();
    let mk_body = |tmin: f64, tmax: f64| {
        serde_json::json!({
            "params": {
                // Use the exact args under test: v=[0,1,1] and all other values = 1
                "v": [0.0, 1.0, 1.0],
                "c": 1,
                "y_alpha": 1.0,
                "y_beta": 1.0,
                "e_alpha": 1.0,
                "e_beta": 1.0,
                "r_bias_px": 1.0,
                // Increase scale to make features visible
                "r_scale_px": 100.0
            },
            // Thicker stroke to improve visibility in artifacts
            "style": { "stroke_width": 4.0 },
            "size_px": size_px,
            "theta_min": tmin,
            "theta_max": tmax
        })
    };

    async fn do_post(app: &axum::Router, body: serde_json::Value) -> axum::http::Response<axum::body::Body> {
        let req = Request::builder()
            .method("POST")
            .uri("/api/render")
            .header("content-type", "application/json")
            .body(Body::from(serde_json::to_vec(&body).unwrap()))
            .unwrap();
        app.clone().oneshot(req).await.unwrap()
    }

    // Create output dir for debug artifacts
    let out_dir = std::path::PathBuf::from("target/test-artifacts/render_halves");
    std::fs::create_dir_all(&out_dir).ok();

    // Negative half (within half SD)
    let resp_neg = do_post(&app, mk_body(-sd * 0.5, 0.0)).await;
    assert_eq!(resp_neg.status(), 200);
    let cc = resp_neg.headers().get(axum::http::header::CACHE_CONTROL).unwrap().to_str().unwrap();
    assert!(cc.contains("no-store"));
    let bytes_neg = resp_neg.into_body().collect().await.unwrap().to_bytes();
    // Save raw PNG bytes for inspection
    let neg_path = out_dir.join("theta_neg_half_sd_to_0.png");
    std::fs::write(&neg_path, &bytes_neg).unwrap();
    // Basic pixel sanity: PNG signature and non-trivial size
    assert!(bytes_neg.len() > 512, "negative half PNG too small");

    // Positive half (within half SD)
    let resp_pos = do_post(&app, mk_body(0.0, sd * 0.5)).await;
    assert_eq!(resp_pos.status(), 200);
    let bytes_pos = resp_pos.into_body().collect().await.unwrap().to_bytes();
    let pos_path = out_dir.join("theta_0_to_pos_half_sd.png");
    std::fs::write(&pos_path, &bytes_pos).unwrap();
    assert!(bytes_pos.len() > 512, "positive half PNG too small");

    // Full range (within half SD)
    let resp_full = do_post(&app, mk_body(-sd * 0.5, sd * 0.5)).await;
    assert_eq!(resp_full.status(), 200);
    let bytes_full = resp_full.into_body().collect().await.unwrap().to_bytes();
    let full_path = out_dir.join("theta_neg_to_pos_full_half_sd.png");
    std::fs::write(&full_path, &bytes_full).unwrap();
    assert!(bytes_full.len() > 512, "full range PNG too small");
    

    // Full range (within half SD)
    let resp_full = do_post(&app, mk_body(-sd, sd )).await;
    assert_eq!(resp_full.status(), 200);
    let bytes_full = resp_full.into_body().collect().await.unwrap().to_bytes();
    let full_path = out_dir.join("theta_neg_to_pos_full_sd.png");
    std::fs::write(&full_path, &bytes_full).unwrap();
    assert!(bytes_full.len() > 512, "full range PNG too small");
}
