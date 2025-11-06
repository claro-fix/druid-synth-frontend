use pf_synth_backend::{build_app, config::Config};
use pf_synth_shared::{PfSynthPreset, Activation, Pair};
use axum::body::to_bytes;
use axum::Router;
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
        label: Some("edge".into()),
        activation: Activation::Binary { v: vec![true, false] },
        evolution: Pair { alpha: 0.0, beta: -0.0 },
        yarn: Pair { alpha: 1.23, beta: 4.56 },
        resolution: std::num::NonZeroU32::new(8).unwrap(),
        expected_l_len: 2,
        version: 1,
    }
}

async fn get(app: Router, path: &str) -> axum::http::Response<axum::body::Body> {
    app.oneshot(axum::http::Request::builder().uri(path).body(axum::body::Body::empty()).unwrap()).await.unwrap()
}

async fn delete(app: Router, path: &str) -> axum::http::Response<axum::body::Body> {
    app.oneshot(axum::http::Request::builder().method("DELETE").uri(path).body(axum::body::Body::empty()).unwrap()).await.unwrap()
}

async fn post_raw(app: Router, path: &str, bytes: Vec<u8>, content_type: Option<&str>) -> axum::http::Response<axum::body::Body> {
    let mut req = axum::http::Request::builder().method("POST").uri(path);
    if let Some(ct) = content_type {
        req = req.header("content-type", ct);
    }
    app.oneshot(req.body(axum::body::Body::from(bytes)).unwrap()).await.unwrap()
}

#[tokio::test(flavor = "current_thread")]
async fn get_unknown_and_delete_unknown() {
    let cfg = temp_config();
    let app = build_app(&cfg);

    let resp = get(app.clone(), "/api/presets/unknown-hash").await;
    assert_eq!(resp.status(), axum::http::StatusCode::NOT_FOUND);
    let bytes = to_bytes(resp.into_body(), 16 * 1024).await.unwrap();
    let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(v.get("code"), Some(&serde_json::Value::String("not_found".into())));

    let resp = delete(app.clone(), "/api/presets/unknown-hash").await;
    assert_eq!(resp.status(), axum::http::StatusCode::OK);
    let bytes = to_bytes(resp.into_body(), 16 * 1024).await.unwrap();
    let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(v, serde_json::json!({"ok": true}));
}

#[tokio::test(flavor = "current_thread")]
async fn post_invalid_json_and_wrong_content_type() {
    let cfg = temp_config();
    let app = build_app(&cfg);

    // Wrong content-type -> 415
    let resp = post_raw(app.clone(), "/api/presets", br#"{\"preset\":true}"#.to_vec(), Some("text/plain")).await;
    assert_eq!(resp.status(), axum::http::StatusCode::UNSUPPORTED_MEDIA_TYPE);

    // Invalid JSON with correct content-type -> 400
    let resp = post_raw(app.clone(), "/api/presets", b"not-json".to_vec(), Some("application/json")).await;
    assert_eq!(resp.status(), axum::http::StatusCode::BAD_REQUEST);
}

#[tokio::test(flavor = "current_thread")]
async fn conflict_flag_and_suffix_behavior() {
    let cfg = temp_config();
    let app = build_app(&cfg);

    // First insert under name foo
    let preset = sample_preset();
    let body = serde_json::json!({"preset": preset, "name": "foo"});
    let resp = post_raw(app.clone(), "/api/presets", serde_json::to_vec(&body).unwrap(), Some("application/json")).await;
    assert_eq!(resp.status(), axum::http::StatusCode::CREATED);
    let bytes = to_bytes(resp.into_body(), 32 * 1024).await.unwrap();
    let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let hash = v.get("hash").unwrap().as_str().unwrap().to_string();

    // Different preset same name foo without fail flag -> 201 with suffix
    let mut p2 = sample_preset();
    p2.expected_l_len = 3;
    let resp =
        post_raw(app.clone(), "/api/presets", serde_json::to_vec(&serde_json::json!({"preset": p2, "name": "foo"})).unwrap(), Some("application/json")).await;
    assert_eq!(resp.status(), axum::http::StatusCode::CREATED);
    let bytes = to_bytes(resp.into_body(), 32 * 1024).await.unwrap();
    let v2: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let suffix_name = v2.get("name").unwrap().as_str().unwrap();
    assert!(suffix_name.starts_with("foo-"));

    // Different preset same name with fail_on_conflict=0 should behave like default (not fail)
    let mut p3 = sample_preset();
    p3.expected_l_len = 4;
    let resp = post_raw(
        app.clone(),
        "/api/presets?fail_on_conflict=0",
        serde_json::to_vec(&serde_json::json!({"preset": p3, "name": "foo"})).unwrap(),
        Some("application/json"),
    )
    .await;
    assert_eq!(resp.status(), axum::http::StatusCode::CREATED);

    // Confirm list is sorted by name
    let preset = sample_preset();
    let resp =
        post_raw(app.clone(), "/api/presets", serde_json::to_vec(&serde_json::json!({"preset": preset, "name": "bar"})).unwrap(), Some("application/json"))
            .await;
    assert_eq!(resp.status(), axum::http::StatusCode::CREATED);
    let resp = get(app.clone(), "/api/presets").await;
    let bytes = to_bytes(resp.into_body(), 32 * 1024).await.unwrap();
    let vlist: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let names: Vec<String> = vlist.get("entries").unwrap().as_array().unwrap().iter().map(|e| e.get("name").unwrap().as_str().unwrap().to_string()).collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted);

    // GET by hash returns the preset body
    let resp = get(app.clone(), &format!("/api/presets/{}", hash)).await;
    assert_eq!(resp.status(), axum::http::StatusCode::OK);
    let bytes = to_bytes(resp.into_body(), 32 * 1024).await.unwrap();
    let got: PfSynthPreset = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(got, sample_preset());

    // Check index JSON has expected keys
    let index_path = cfg.data_dir.join(&cfg.index_name);
    let idx_bytes = std::fs::read(index_path).unwrap();
    let idx_json: serde_json::Value = serde_json::from_slice(&idx_bytes).unwrap();
    let map = idx_json.get("nameToHash").unwrap().as_object().unwrap();
    assert!(map.contains_key("foo"));
}

#[tokio::test(flavor = "current_thread")]
async fn write_error_returns_internal_with_trace() {
    let cfg = temp_config();
    let app = build_app(&cfg);

    // Create a directory where index file should be, making save() fail
    let index_path = cfg.data_dir.join(&cfg.index_name);
    std::fs::create_dir_all(&index_path).unwrap();

    let preset = sample_preset();
    let body = serde_json::json!({"preset": preset, "name": "boom"});
    let resp = post_raw(app.clone(), "/api/presets", serde_json::to_vec(&body).unwrap(), Some("application/json")).await;
    assert_eq!(resp.status(), axum::http::StatusCode::INTERNAL_SERVER_ERROR);
    let bytes = to_bytes(resp.into_body(), 16 * 1024).await.unwrap();
    let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(v.get("code"), Some(&serde_json::Value::String("internal".into())));
    assert!(v.get("trace_id").and_then(|t| t.as_str()).is_some());
}

#[tokio::test(flavor = "current_thread")]
async fn idempotent_triple_creates_single_file_and_index_entry() {
    let cfg = temp_config();
    let app = build_app(&cfg);
    let preset = sample_preset();
    for _ in 0..3 {
        let body = serde_json::json!({"preset": preset, "name": "solo"});
        let resp = post_raw(app.clone(), "/api/presets", serde_json::to_vec(&body).unwrap(), Some("application/json")).await;
        assert!(resp.status().is_success());
    }

    // There should be exactly one .json preset file
    let dir = cfg.data_dir.join("presets");
    let mut count = 0;
    if dir.exists() {
        for e in std::fs::read_dir(dir).unwrap() {
            if e.unwrap().path().extension().and_then(|s| s.to_str()) == Some("json") {
                count += 1;
            }
        }
    }
    assert_eq!(count, 1);

    // Index should have a single mapping for name 'solo'
    let index_path = cfg.data_dir.join(&cfg.index_name);
    let idx_bytes = std::fs::read(index_path).unwrap();
    let idx_json: serde_json::Value = serde_json::from_slice(&idx_bytes).unwrap();
    let map = idx_json.get("nameToHash").unwrap().as_object().unwrap();
    assert_eq!(map.len(), 1);
    assert!(map.contains_key("solo"));
}
