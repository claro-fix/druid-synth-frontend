use pf_synth_backend::{build_app, config::Config};
use pf_synth_shared::{PfSynthPreset, Activation, Pair};
use axum::{body::to_bytes, Router};
use tower::util::ServiceExt; // oneshot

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
        fsync_writes: false,
        render_timeout_ms: 10_000,
        max_render_px: 5_600,
    }
}

fn sample_preset() -> PfSynthPreset {
    PfSynthPreset {
        label: Some("test".into()),
        activation: Activation::Counts { v: vec![1, 2, 3] },
        evolution: Pair { alpha: 0.1, beta: -0.2 },
        yarn: Pair { alpha: 3.14, beta: -2.71 },
        resolution: std::num::NonZeroU32::new(64).unwrap(),
        expected_l_len: 3,
        version: 1,
    }
}

async fn get(app: Router, path: &str) -> axum::http::Response<axum::body::Body> {
    app.oneshot(axum::http::Request::builder().uri(path).body(axum::body::Body::empty()).unwrap()).await.unwrap()
}

async fn post_json(app: Router, path: &str, json: serde_json::Value) -> axum::http::Response<axum::body::Body> {
    let body = axum::body::Body::from(serde_json::to_vec(&json).unwrap());
    app.oneshot(axum::http::Request::builder().method("POST").uri(path).header("content-type", "application/json").body(body).unwrap()).await.unwrap()
}

#[tokio::test(flavor = "current_thread")]
async fn presets_flow() {
    let cfg = temp_config();
    let app = build_app(&cfg);

    // list empty
    let resp = get(app.clone(), "/api/presets").await;
    assert_eq!(resp.status(), axum::http::StatusCode::OK);
    let bytes = to_bytes(resp.into_body(), 32 * 1024).await.unwrap();
    let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(v, serde_json::json!({"entries": []}));

    // post preset (first time) -> 201
    let preset = sample_preset();
    let body = serde_json::json!({"preset": preset, "name": "foo"});
    let resp = post_json(app.clone(), "/api/presets", body).await;
    assert_eq!(resp.status(), axum::http::StatusCode::CREATED);
    let bytes = to_bytes(resp.into_body(), 32 * 1024).await.unwrap();
    let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let hash = v.get("hash").and_then(|x| x.as_str()).unwrap().to_string();
    let name = v.get("name").and_then(|x| x.as_str()).unwrap();
    assert_eq!(name, "foo");

    // list has one entry
    let resp = get(app.clone(), "/api/presets").await;
    let bytes = to_bytes(resp.into_body(), 32 * 1024).await.unwrap();
    let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(v, serde_json::json!({"entries": [{"name":"foo","hash":hash}]}));

    // idempotent post with same name+preset -> 201 again (we accept 201 with same name)
    let preset = sample_preset();
    let body = serde_json::json!({"preset": preset, "name": "foo"});
    let resp = post_json(app.clone(), "/api/presets", body).await;
    assert_eq!(resp.status(), axum::http::StatusCode::CREATED);
    let bytes = to_bytes(resp.into_body(), 32 * 1024).await.unwrap();
    let v2: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(v2.get("hash").unwrap(), &serde_json::Value::String(hash.clone()));
    assert_eq!(v2.get("name").unwrap(), "foo");

    // conflict name with different preset -> returns 201 with suffixed name by default
    let mut new_p = sample_preset();
    new_p.expected_l_len = 4; // change content so hash differs
    let resp = post_json(app.clone(), "/api/presets", serde_json::json!({"preset": new_p, "name": "foo"})).await;
    assert_eq!(resp.status(), axum::http::StatusCode::CREATED);
    let bytes = to_bytes(resp.into_body(), 32 * 1024).await.unwrap();
    let v3: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let name2 = v3.get("name").and_then(|x| x.as_str()).unwrap();
    assert!(name2.starts_with("foo-"));

    // conflict with fail_on_conflict=1 -> 409
    let mut another = sample_preset();
    another.expected_l_len = 5;
    let resp = post_json(app.clone(), "/api/presets?fail_on_conflict=1", serde_json::json!({"preset": another, "name": "foo"})).await;
    assert_eq!(resp.status(), axum::http::StatusCode::CONFLICT);
    let bytes = to_bytes(resp.into_body(), 32 * 1024).await.unwrap();
    let v4: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(v4.get("code").unwrap(), "name_conflict");

    // get by hash
    let resp = get(app.clone(), &format!("/api/presets/{}", hash)).await;
    assert_eq!(resp.status(), axum::http::StatusCode::OK);

    // delete by hash
    let resp = app
        .clone()
        .oneshot(axum::http::Request::builder().method("DELETE").uri(&format!("/api/presets/{}", hash)).body(axum::body::Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::OK);

    // subsequent get is 404
    let resp = get(app.clone(), &format!("/api/presets/{}", hash)).await;
    assert_eq!(resp.status(), axum::http::StatusCode::NOT_FOUND);
}
