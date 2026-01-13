use axum::{body::Body, http::Request};
use http_body_util::BodyExt as _;
use pf_synth_backend::{build_app, config::Config};
use pf_synth_shared::{CanvasDocument, DEFAULT_THETA_SAMPLES};
use south_north::canvas::{CanvasEntry, PlacementSpec, StyleSpec, ThetaSpec};
use south_north::math::SD;
use south_north::pf_synth::core::PfSynthArgs;
use tower::ServiceExt;

fn test_cfg(max_render_px: u32) -> Config {
    let tmp = tempfile::tempdir().unwrap();
    Config {
        data_dir: tmp.path().join("data"),
        render_tmp_dir: tmp.path().join("renders"),
        index_name: "index.json".into(),
        allow_origin: None,
        bind_addr: "127.0.0.1:0".into(),
        fsync_writes: true,
        render_timeout_ms: 20_000,
        max_render_px,
    }
}

fn minimal_doc() -> CanvasDocument {
    let args = PfSynthArgs { v: vec![1.0], l: None, c: 1, y_alpha: 1.0, y_beta: 1.0, e_alpha: 1.0, e_beta: 1.0, r_bias_px: 0.0, r_scale_px: 256.0 };
    let theta = ThetaSpec::path(-SD, SD, DEFAULT_THETA_SAMPLES);
    let entry = CanvasEntry {
        args,
        theta,
        style: StyleSpec::default(),
        placement: PlacementSpec { output_size: 64.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
    };
    CanvasDocument { version: "1.0".into(), canvas_size: (64, 64), entries: vec![entry] }
}

#[tokio::test(flavor = "current_thread")]
async fn render_doc_rejects_empty_entries() {
    let cfg = test_cfg(512);
    let app = build_app(&cfg);

    let mut doc = minimal_doc();
    doc.entries.clear();

    let payload = serde_json::json!({
        "document": doc,
        "size": {"width": 64, "height": 64},
        "include_label": false
    });
    let req = Request::builder()
        .method("POST")
        .uri("/api/render_doc")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::BAD_REQUEST);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(v.get("code").unwrap(), "empty_document");
}

#[tokio::test(flavor = "current_thread")]
async fn render_doc_rejects_oversize_canvas() {
    let cfg = test_cfg(128);
    let app = build_app(&cfg);

    let doc = minimal_doc();
    let payload = serde_json::json!({
        "document": doc,
        "size": {"width": 256, "height": 64},
        "include_label": false
    });
    let req = Request::builder()
        .method("POST")
        .uri("/api/render_doc")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::PAYLOAD_TOO_LARGE);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(v.get("code").unwrap(), "size_too_large");
}

#[tokio::test(flavor = "current_thread")]
async fn render_doc_accepts_minimal_doc_returns_stub() {
    let cfg = test_cfg(512);
    let app = build_app(&cfg);

    let doc = minimal_doc();
    let payload = serde_json::json!({
        "document": doc,
        "size": {"width": 64, "height": 64},
        "include_label": false
    });
    let req = Request::builder()
        .method("POST")
        .uri("/api/render_doc")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::NOT_IMPLEMENTED);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(v.get("code").unwrap(), "not_implemented");
}
