use pf_synth_backend::{build_app, config::Config};
use pf_synth_shared::{PfSynthPreset, Activation, Pair};
use axum::{body::to_bytes, Router};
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
        max_render_px: 4096,
        render_timeout_ms: 10_000,
        fsync_writes: false,
    }
}

fn sample_preset(n: u32) -> PfSynthPreset {
    PfSynthPreset {
        label: Some(format!("p{}", n)),
        activation: Activation::Counts { v: vec![1, 2, 3] },
        evolution: Pair { alpha: 0.1, beta: -0.2 },
        yarn: Pair { alpha: 0.3, beta: -0.4 },
        resolution: std::num::NonZeroU32::new(64).unwrap(),
        expected_l_len: 3,
        version: 1,
    }
}

async fn post_json(app: Router, path: &str, json: serde_json::Value) -> axum::http::Response<axum::body::Body> {
    let body = axum::body::Body::from(serde_json::to_vec(&json).unwrap());
    app.oneshot(axum::http::Request::builder().method("POST").uri(path).header("content-type", "application/json").body(body).unwrap()).await.unwrap()
}

async fn get(app: Router, path: &str) -> axum::http::Response<axum::body::Body> {
    app.oneshot(axum::http::Request::builder().uri(path).body(axum::body::Body::empty()).unwrap()).await.unwrap()
}

#[tokio::test]
async fn create_idempotent_conflict_and_delete() {
    let cfg = temp_config();
    let app = build_app(&cfg);

    // create first
    let p1 = sample_preset(1);
    let resp = post_json(app.clone(), "/api/presets", serde_json::json!({"preset": p1, "name": "foo"})).await;
    assert_eq!(resp.status(), axum::http::StatusCode::CREATED);
    let v: serde_json::Value = serde_json::from_slice(&to_bytes(resp.into_body(), 32 * 1024).await.unwrap()).unwrap();
    let hash1 = v.get("hash").and_then(|x| x.as_str()).unwrap().to_string();
    assert_eq!(v.get("name").unwrap(), "foo");

    // idempotent create (same name + same preset) returns same hash and 201
    let p1b = sample_preset(1);
    let resp = post_json(app.clone(), "/api/presets", serde_json::json!({"preset": p1b, "name": "foo"})).await;
    assert_eq!(resp.status(), axum::http::StatusCode::CREATED);
    let v2: serde_json::Value = serde_json::from_slice(&to_bytes(resp.into_body(), 32 * 1024).await.unwrap()).unwrap();
    assert_eq!(v2.get("hash").unwrap(), &serde_json::Value::String(hash1.clone()));
    assert_eq!(v2.get("name").unwrap(), "foo");

    // conflict without flag -> suffixed name
    let mut p2 = sample_preset(2);
    p2.expected_l_len = 4; // change content to ensure different hash
    let resp = post_json(app.clone(), "/api/presets", serde_json::json!({"preset": p2, "name": "foo"})).await;
    assert_eq!(resp.status(), axum::http::StatusCode::CREATED);
    let v3: serde_json::Value = serde_json::from_slice(&to_bytes(resp.into_body(), 32 * 1024).await.unwrap()).unwrap();
    let name2 = v3.get("name").and_then(|x| x.as_str()).unwrap();
    assert!(name2.starts_with("foo-"), "expected suffixed name, got {name2}");

    // conflict with fail_on_conflict=1 -> 409
    let mut p3 = sample_preset(3);
    p3.expected_l_len = 5;
    let resp = post_json(app.clone(), "/api/presets?fail_on_conflict=1", serde_json::json!({"preset": p3, "name": "foo"})).await;
    assert_eq!(resp.status(), axum::http::StatusCode::CONFLICT);

    // delete existing hash -> 200 OK, then 404 on GET
    let resp = app
        .clone()
        .oneshot(
            axum::http::Request::builder()
                .method("DELETE")
                .uri(&format!("/api/presets/{}", hash1))
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::OK);

    let resp = get(app.clone(), &format!("/api/presets/{}", hash1)).await;
    assert_eq!(resp.status(), axum::http::StatusCode::NOT_FOUND);
}
