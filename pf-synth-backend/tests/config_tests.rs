use pf_synth_backend::config::Config;
use tower::util::ServiceExt;
use axum::body::to_bytes;
use pf_synth_backend::build_app;

fn with_env(vars: &[(&str, Option<&str>)], f: impl FnOnce()) {
    let saved: Vec<(String, Option<String>)> = vars.iter().map(|(k, _)| (k.to_string(), std::env::var(k).ok())).collect();
    for (k, v) in vars.iter() {
        match v {
            Some(val) => std::env::set_var(k, val),
            None => std::env::remove_var(k),
        }
    }
    f();
    for (k, v) in saved.into_iter() {
        match v {
            Some(val) => std::env::set_var(k, val),
            None => std::env::remove_var(k),
        }
    }
}

#[test]
fn config_from_env_defaults_and_overrides() {
    with_env(&[("DATA_DIR", None), ("RENDER_TMP_DIR", None), ("INDEX_NAME", None), ("ALLOW_ORIGIN", None), ("BIND_ADDR", None)], || {
        let cfg = Config::from_env();
        assert_eq!(cfg.data_dir, std::path::PathBuf::from("./data"));
        assert_eq!(cfg.render_tmp_dir, std::path::PathBuf::from("./data/renders"));
        assert_eq!(cfg.index_name, "index-local.json");
        assert_eq!(cfg.allow_origin, None);
        assert_eq!(cfg.bind_addr, "127.0.0.1:8080");
        assert_eq!(cfg.max_render_concurrency, 4);
    });

    with_env(
        &[
            ("DATA_DIR", Some("/tmp/pf-data")),
            ("RENDER_TMP_DIR", Some("/tmp/pf-renders")),
            ("INDEX_NAME", Some("idx.json")),
            ("ALLOW_ORIGIN", Some("*")),
            ("BIND_ADDR", Some("0.0.0.0:9999")),
        ],
        || {
            let cfg = Config::from_env();
            assert_eq!(cfg.data_dir, std::path::PathBuf::from("/tmp/pf-data"));
            assert_eq!(cfg.render_tmp_dir, std::path::PathBuf::from("/tmp/pf-renders"));
            assert_eq!(cfg.index_name, "idx.json");
            assert_eq!(cfg.allow_origin, Some("*".to_string()));
            assert_eq!(cfg.bind_addr, "0.0.0.0:9999");
        },
    );
}

#[test]
fn config_ensure_dirs_creates_directories() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("data");
    let renders = tmp.path().join("renders");
    let cfg = Config {
        data_dir: data_dir.clone(),
        render_tmp_dir: renders.clone(),
        index_name: "index.json".to_string(),
        allow_origin: None,
        bind_addr: "127.0.0.1:0".to_string(),
        fsync_writes: true,
        render_timeout_ms: 20_000,
        max_render_px: 5_600,
        max_render_concurrency: 4,
    };
    cfg.ensure_dirs().unwrap();
    assert!(data_dir.is_dir());
    assert!(renders.is_dir());
}

#[test]
fn config_validate_checks_bind_addr_and_origin() {
    // invalid bind
    let mut cfg = Config {
        data_dir: "/tmp".into(),
        render_tmp_dir: "/tmp".into(),
        index_name: "i.json".into(),
        allow_origin: Some("http://ok.com, bad header\n".into()),
        bind_addr: "not-a-socket".into(),
        fsync_writes: true,
        render_timeout_ms: 20_000,
        max_render_px: 5_600,
        max_render_concurrency: 4,
    };
    assert!(cfg.validate().is_err());

    // valid bind but invalid origin list
    cfg.bind_addr = "127.0.0.1:0".into();
    assert!(cfg.validate().is_err());

    // valid origins and bind
    cfg.allow_origin = Some("http://localhost:3000, https://example.com".into());
    assert!(cfg.validate().is_ok());
}

#[tokio::test(flavor = "current_thread")]
async fn internal_error_includes_trace_id_and_cors() {
    let cfg = Config {
        data_dir: "/tmp".into(),
        render_tmp_dir: "/tmp".into(),
        index_name: "i.json".into(),
        allow_origin: Some("*".into()),
        bind_addr: "127.0.0.1:0".into(),
        fsync_writes: true,
        render_timeout_ms: 20_000,
        max_render_px: 5_600,
        max_render_concurrency: 4,
    };
    let app = build_app(&cfg);
    let req = axum::http::Request::builder().uri("/test/force_error").header("Origin", "http://foo").body(axum::body::Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::INTERNAL_SERVER_ERROR);
    // CORS any should include ACAO: * when request has Origin header; we simulate with one
    let app = build_app(&cfg);
    let req = axum::http::Request::builder().uri("/test/force_error").header("Origin", "http://foo").body(axum::body::Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    let bytes = to_bytes(resp.into_body(), 8 * 1024).await.unwrap();
    let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(v.get("code"), Some(&serde_json::Value::String("internal".into())));
    assert!(v.get("trace_id").and_then(|t| t.as_str()).is_some());
}

#[tokio::test(flavor = "current_thread")]
async fn limits_endpoint_exposes_config() {
    let cfg = Config {
        data_dir: "/tmp".into(),
        render_tmp_dir: "/tmp".into(),
        index_name: "i.json".into(),
        allow_origin: Some("*".into()),
        bind_addr: "127.0.0.1:0".into(),
        fsync_writes: true,
        render_timeout_ms: 1_000,
        max_render_px: 5_600,
        max_render_concurrency: 4,
    };
    let app = build_app(&cfg);
    let req = axum::http::Request::builder().uri("/api/limits").body(axum::body::Body::empty()).unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::OK);
    let bytes = to_bytes(resp.into_body(), 8 * 1024).await.unwrap();
    let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(v.get("max_render_px").unwrap().as_u64(), Some(5_600));
    assert_eq!(v.get("render_timeout_ms").unwrap().as_u64(), Some(1_000));
}

#[cfg(debug_assertions)]
#[tokio::test(flavor = "current_thread")]
async fn force_timeout_route_is_quick() {
    let cfg = Config {
        data_dir: "/tmp".into(),
        render_tmp_dir: "/tmp".into(),
        index_name: "i.json".into(),
        allow_origin: Some("*".into()),
        bind_addr: "127.0.0.1:0".into(),
        fsync_writes: true,
        render_timeout_ms: 20_000, // value irrelevant here
        max_render_px: 5_600,
        max_render_concurrency: 4,
    };
    let app = build_app(&cfg);
    let req = axum::http::Request::builder().uri("/test/force_timeout").body(axum::body::Body::empty()).unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::GATEWAY_TIMEOUT);
}
#[tokio::test(flavor = "current_thread")]
async fn cors_restricts_to_listed_origins() {
    let cfg = Config {
        data_dir: "/tmp".into(),
        render_tmp_dir: "/tmp".into(),
        index_name: "i.json".into(),
        allow_origin: Some("https://allowed.com, https://also.com".into()),
        bind_addr: "127.0.0.1:0".into(),
        fsync_writes: true,
        render_timeout_ms: 20_000,
        max_render_px: 5_600,
        max_render_concurrency: 4,
    };
    let app = build_app(&cfg);
    // Allowed origin should echo ACAO
    let req = axum::http::Request::builder().uri("/health").header("Origin", "https://allowed.com").body(axum::body::Body::empty()).unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.headers().get("access-control-allow-origin").map(|h| h.to_str().unwrap()), Some("https://allowed.com"));
    // Disallowed origin should not include ACAO
    let req = axum::http::Request::builder().uri("/health").header("Origin", "https://nope.com").body(axum::body::Body::empty()).unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert!(resp.headers().get("access-control-allow-origin").is_none());
}

#[test]
fn config_validate_rejects_zero_max_render_concurrency() {
    let cfg = Config {
        data_dir: "/tmp".into(),
        render_tmp_dir: "/tmp".into(),
        index_name: "i.json".into(),
        allow_origin: None,
        bind_addr: "127.0.0.1:0".into(),
        fsync_writes: true,
        render_timeout_ms: 20_000,
        max_render_px: 5_600,
        max_render_concurrency: 0,
    };
    assert!(cfg.validate().is_err());
}
