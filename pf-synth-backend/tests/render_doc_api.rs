use std::io::Cursor;
use std::sync::{Mutex, OnceLock};

use axum::{body::Body, http::Request};
use http_body_util::BodyExt as _;
use pf_synth_backend::{build_app, config::Config};
use pf_synth_shared::{CanvasDocument, DEFAULT_THETA_SAMPLES};
use south_north::canvas::{CanvasEntry, CanvasFill, PlacementSpec, RenderMode, StyleSpec, ThetaSpec};
use south_north::math::SD;
use south_north::pf_synth::core::PfSynthArgs;
use south_north::style::{BlendMode, Color, Stroke};
use tokio::time::sleep;
use tower::ServiceExt;

static ENV_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

struct EnvVarGuard {
    key: &'static str,
    prev: Option<String>,
}

impl EnvVarGuard {
    fn set(key: &'static str, value: &str) -> Self {
        let prev = std::env::var(key).ok();
        std::env::set_var(key, value);
        EnvVarGuard { key, prev }
    }
}

impl Drop for EnvVarGuard {
    fn drop(&mut self) {
        match &self.prev {
            Some(v) => std::env::set_var(self.key, v),
            None => std::env::remove_var(self.key),
        }
    }
}

fn test_cfg(max_render_px: u32) -> Config {
    test_cfg_with(max_render_px, 20_000, 4)
}

fn test_cfg_with(max_render_px: u32, render_timeout_ms: u64, max_render_concurrency: u32) -> Config {
    let tmp = tempfile::tempdir().unwrap();
    Config {
        data_dir: tmp.path().join("data"),
        render_tmp_dir: tmp.path().join("renders"),
        index_name: "index.json".into(),
        allow_origin: None,
        bind_addr: "127.0.0.1:0".into(),
        fsync_writes: true,
        render_timeout_ms,
        max_render_px,
        max_render_concurrency,
    }
}

#[derive(Debug, serde::Deserialize)]
struct RenderQueueSnapshot {
    max_concurrency: u32,
    active_jobs: u64,
    queued_jobs: u64,
}

async fn read_render_queue(app: &axum::Router) -> RenderQueueSnapshot {
    let req = Request::builder().method("GET").uri("/api/render_queue").body(Body::empty()).unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::OK);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice::<RenderQueueSnapshot>(&body).expect("render queue payload")
}

async fn post_render_doc(app: axum::Router, payload: serde_json::Value) -> axum::http::Response<Body> {
    let req = Request::builder()
        .method("POST")
        .uri("/api/render_doc")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();
    app.oneshot(req).await.unwrap()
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

fn decode_png(bytes: &[u8]) -> (u32, u32, Vec<u8>, Vec<(String, String)>) {
    let decoder = png::Decoder::new(Cursor::new(bytes));
    let mut reader = decoder.read_info().expect("decode info");
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("decode frame");
    buf.truncate(info.buffer_size());
    let text = parse_text_chunks(bytes);
    (info.width, info.height, buf, text)
}

fn nonzero_alpha(buf: &[u8]) -> usize {
    buf.chunks_exact(4).filter(|px| px[3] != 0).count()
}

fn parse_text_chunks(bytes: &[u8]) -> Vec<(String, String)> {
    let mut pos = 8; // skip signature
    let mut out = Vec::new();
    while pos + 8 <= bytes.len() {
        let len = u32::from_be_bytes(bytes[pos..pos + 4].try_into().unwrap()) as usize;
        if pos + 12 + len > bytes.len() {
            break;
        }
        let name = &bytes[pos + 4..pos + 8];
        let data_start = pos + 8;
        let data_end = data_start + len;
        if name == b"tEXt" && len > 0 {
            if let Some(split) = bytes[data_start..data_end].iter().position(|&b| b == 0) {
                let key_bytes = &bytes[data_start..data_start + split];
                let val_bytes = &bytes[data_start + split + 1..data_end];
                if let (Ok(k), Ok(v)) = (std::str::from_utf8(key_bytes), std::str::from_utf8(val_bytes)) {
                    out.push((k.to_string(), v.to_string()));
                }
            }
        }
        pos = data_end + 4; // skip CRC
    }
    out
}

fn entry_with_color(color: Color, offset_x: f64) -> CanvasEntry {
    let args = PfSynthArgs { v: vec![1.0], l: None, c: 1, y_alpha: 1.0, y_beta: 1.0, e_alpha: 1.0, e_beta: 1.0, r_bias_px: 0.0, r_scale_px: 180.0 };
    let theta = ThetaSpec { start: -SD, end: SD, mode: RenderMode::Points, samples: 64 };
    let mut style = StyleSpec::default();
    style.stroke = Some(Stroke::new(6.0, color));
    style.fill = CanvasFill::flat_with_alpha(color, 1.0);
    style.blend_mode = BlendMode::Normal;
    CanvasEntry { args, theta, style, placement: PlacementSpec { output_size: 64.0, offset_x, offset_y: 0.0, rotation_deg: 0.0 } }
}

fn count_channel_dominance(buf: &[u8]) -> (usize, usize, usize) {
    let mut r_dom = 0usize;
    let mut g_dom = 0usize;
    let mut b_dom = 0usize;
    for px in buf.chunks_exact(4) {
        let (r, g, b, a) = (px[0] as u32, px[1] as u32, px[2] as u32, px[3]);
        if a == 0 {
            continue;
        }
        if r > g.saturating_add(2).max(b.saturating_add(2)) {
            r_dom += 1;
        } else if b > r.saturating_add(2).max(g.saturating_add(2)) {
            b_dom += 1;
        } else if g > r.saturating_add(2).max(b.saturating_add(2)) {
            g_dom += 1;
        }
    }
    (r_dom, g_dom, b_dom)
}

#[tokio::test(flavor = "current_thread")]
async fn render_doc_rejects_empty_entries() {
    let cfg = test_cfg(512);
    let app = build_app(&cfg);
    let _lock = ENV_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();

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
    let _lock = ENV_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();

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
async fn render_doc_renders_png_and_has_alpha() {
    let cfg = test_cfg(512);
    let app = build_app(&cfg);
    let _lock = ENV_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();

    let doc = minimal_doc();
    let payload = serde_json::json!({
        "document": doc,
        "size": {"width": 64, "height": 48},
        "include_label": false
    });
    let req = Request::builder()
        .method("POST")
        .uri("/api/render_doc")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::OK);
    assert_eq!(resp.headers().get("content-type").unwrap(), "image/png");
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let (w, h, buf, text) = decode_png(&body);
    assert_eq!((w, h), (64, 48));
    assert!(nonzero_alpha(&buf) > 0, "rendered image should have visible pixels");
    assert!(text.iter().all(|(k, _)| k != "pfse:include_label"));
}

#[tokio::test(flavor = "current_thread")]
async fn render_doc_includes_label_text_chunk() {
    let cfg = test_cfg(512);
    let app = build_app(&cfg);
    let _lock = ENV_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();

    let doc = minimal_doc();
    let payload = serde_json::json!({
        "document": doc,
        "size": {"width": 64, "height": 64},
        "include_label": true
    });
    let req = Request::builder()
        .method("POST")
        .uri("/api/render_doc")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::OK);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let (_w, _h, _buf, text) = decode_png(&body);
    assert!(text.iter().any(|(k, v)| k == "pfse:include_label" && v == "true"));
}

#[tokio::test(flavor = "current_thread")]
async fn render_doc_renders_multiple_entries() {
    let cfg = test_cfg(512);
    let app = build_app(&cfg);
    let _lock = ENV_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();

    let left = entry_with_color(Color::new(1.0, 0.0, 0.0, 1.0), -24.0);
    let right = entry_with_color(Color::new(0.0, 0.0, 1.0, 1.0), 24.0);

    let mut single = CanvasDocument { version: "1.0".into(), canvas_size: (96, 64), entries: vec![left.clone()] };
    let mut multi = CanvasDocument { version: "1.0".into(), canvas_size: (96, 64), entries: vec![left, right] };
    single.canvas_size = (96, 64);
    multi.canvas_size = (96, 64);

    let req_single = Request::builder()
        .method("POST")
        .uri("/api/render_doc")
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::to_vec(&serde_json::json!({
                "document": single,
                "size": {"width": 96, "height": 64},
                "include_label": false
            }))
            .unwrap(),
        ))
        .unwrap();

    let req_multi = Request::builder()
        .method("POST")
        .uri("/api/render_doc")
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::to_vec(&serde_json::json!({
                "document": multi,
                "size": {"width": 96, "height": 64},
                "include_label": false
            }))
            .unwrap(),
        ))
        .unwrap();

    let resp_single = app.clone().oneshot(req_single).await.unwrap();
    let resp_multi = app.clone().oneshot(req_multi).await.unwrap();

    assert_eq!(resp_single.status(), axum::http::StatusCode::OK);
    assert_eq!(resp_multi.status(), axum::http::StatusCode::OK);

    let body_single = resp_single.into_body().collect().await.unwrap().to_bytes();
    let body_multi = resp_multi.into_body().collect().await.unwrap().to_bytes();

    let (_w1, _h1, buf_single, _) = decode_png(&body_single);
    let (_w2, _h2, buf_multi, _) = decode_png(&body_multi);

    let alpha_single = nonzero_alpha(&buf_single);
    let alpha_multi = nonzero_alpha(&buf_multi);
    assert!(alpha_multi > alpha_single, "adding a second entry should increase painted pixels");
}

#[tokio::test(flavor = "current_thread")]
async fn render_doc_preserves_distinct_styles() {
    let cfg = test_cfg(512);
    let app = build_app(&cfg);
    let _lock = ENV_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();

    let red = entry_with_color(Color::new(1.0, 0.0, 0.2, 1.0), -18.0);
    let blue = entry_with_color(Color::new(0.1, 0.0, 1.0, 1.0), 18.0);

    let doc = CanvasDocument { version: "1.0".into(), canvas_size: (96, 64), entries: vec![red, blue] };
    let payload = serde_json::json!({
        "document": doc,
        "size": {"width": 96, "height": 64},
        "include_label": false
    });
    let req = Request::builder()
        .method("POST")
        .uri("/api/render_doc")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&payload).unwrap()))
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::OK);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let (_w, _h, buf, _text) = decode_png(&body);
    let (r_dom, _g_dom, b_dom) = count_channel_dominance(&buf);
    assert!(r_dom > 50, "expected red-dominant pixels present");
    assert!(b_dom > 50, "expected blue-dominant pixels present");
}

#[tokio::test(flavor = "current_thread")]
async fn render_doc_applies_fill() {
    let cfg = test_cfg(512);
    let app = build_app(&cfg);
    let _lock = ENV_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();

    let mut stroke_doc = minimal_doc();
    stroke_doc.canvas_size = (96, 96);
    if let Some(entry) = stroke_doc.entries.first_mut() {
        entry.style.stroke = Some(Stroke::new(6.0, Color::new(0.9, 0.2, 0.2, 1.0)));
        entry.style.fill = CanvasFill::Stroke;
        entry.placement.output_size = 80.0;
    }

    let mut fill_doc = stroke_doc.clone();
    if let Some(entry) = fill_doc.entries.first_mut() {
        entry.style.fill = CanvasFill::flat_with_alpha(Color::new(0.9, 0.2, 0.2, 1.0), 0.65);
    }

    let make_req = |doc: CanvasDocument| {
        Request::builder()
            .method("POST")
            .uri("/api/render_doc")
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::to_vec(&serde_json::json!({
                    "document": doc,
                    "size": {"width": 96, "height": 96},
                    "include_label": false
                }))
                .unwrap(),
            ))
            .unwrap()
    };

    let resp_stroke = app.clone().oneshot(make_req(stroke_doc)).await.unwrap();
    let resp_fill = app.clone().oneshot(make_req(fill_doc)).await.unwrap();

    assert_eq!(resp_stroke.status(), axum::http::StatusCode::OK);
    assert_eq!(resp_fill.status(), axum::http::StatusCode::OK);

    let body_stroke = resp_stroke.into_body().collect().await.unwrap().to_bytes();
    let body_fill = resp_fill.into_body().collect().await.unwrap().to_bytes();

    let (_w_stroke, _h_stroke, buf_stroke, _text) = decode_png(&body_stroke);
    let (_w_fill, _h_fill, buf_fill, _text) = decode_png(&body_fill);

    let alpha_stroke = nonzero_alpha(&buf_stroke);
    let alpha_fill = nonzero_alpha(&buf_fill);
    assert!(alpha_fill > alpha_stroke, "fill should add interior coverage beyond stroke-only");

    let (r_dom, _g_dom, _b_dom) = count_channel_dominance(&buf_fill);
    assert!(r_dom > 50, "filled entry should paint its color");
}

#[tokio::test(flavor = "current_thread")]
async fn render_doc_returns_400_on_malformed_json() {
    let cfg = test_cfg(256);
    let app = build_app(&cfg);
    let _lock = ENV_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();

    let req = Request::builder().method("POST").uri("/api/render_doc").header("content-type", "application/json").body(Body::from("not-json")).unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::BAD_REQUEST);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(v.get("code").unwrap(), "invalid_json");
    assert_eq!(v.get("message").unwrap(), "malformed JSON body");
}

#[tokio::test(flavor = "current_thread")]
async fn render_doc_returns_400_on_unknown_blend() {
    let cfg = test_cfg(256);
    let app = build_app(&cfg);
    let _lock = ENV_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();

    let mut payload = serde_json::json!({
        "document": minimal_doc(),
        "size": {"width": 64, "height": 64},
        "include_label": false
    });
    if let Some(entries) = payload["document"]["entries"].as_array_mut() {
        if let Some(first) = entries.first_mut() {
            first["style"] = serde_json::json!({"blend_mode": "unknown_mode"});
        } else {
            panic!("expected at least one entry");
        }
    } else {
        panic!("expected entries array");
    }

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
    assert_eq!(v.get("code").unwrap(), "invalid_json");
    assert_eq!(v.get("message").unwrap(), "malformed JSON body");
}

#[tokio::test(flavor = "current_thread")]
async fn render_doc_returns_500_on_render_failure() {
    let cfg = test_cfg(256);
    let app = build_app(&cfg);

    let _lock = ENV_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();
    let _guard = EnvVarGuard::set("PFSE_RENDER_DOC_FAIL", "panic");

    let payload = serde_json::json!({
        "document": minimal_doc(),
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
    assert_eq!(resp.status(), axum::http::StatusCode::INTERNAL_SERVER_ERROR);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(v.get("code").unwrap(), "render_failed");
    assert_eq!(v.get("message").unwrap(), "render failed");
}

#[tokio::test(flavor = "current_thread")]
async fn render_queue_monitor_has_stable_fields() {
    let cfg = test_cfg_with(512, 20_000, 3);
    let app = build_app(&cfg);
    let _lock = ENV_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();

    let snapshot = read_render_queue(&app).await;
    assert_eq!(snapshot.max_concurrency, 3);
    assert_eq!(snapshot.active_jobs, 0);
    assert_eq!(snapshot.queued_jobs, 0);
}

#[tokio::test(flavor = "current_thread")]
async fn render_doc_respects_max_render_concurrency() {
    let cfg = test_cfg_with(512, 20_000, 2);
    let app = build_app(&cfg);
    let _lock = ENV_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();
    let _delay = EnvVarGuard::set("PFSE_RENDER_DOC_DELAY_MS", "250");

    let payload = serde_json::json!({
        "document": minimal_doc(),
        "size": {"width": 64, "height": 64},
        "include_label": false
    });

    let mut handles = Vec::new();
    for _ in 0..5 {
        let app_clone = app.clone();
        let payload_clone = payload.clone();
        handles.push(tokio::spawn(async move { post_render_doc(app_clone, payload_clone).await.status() }));
    }

    let mut observed_max_active = 0_u64;
    let mut observed_queued = false;
    for _ in 0..10 {
        let snapshot = read_render_queue(&app).await;
        observed_max_active = observed_max_active.max(snapshot.active_jobs);
        observed_queued |= snapshot.queued_jobs > 0;
        sleep(std::time::Duration::from_millis(40)).await;
    }

    for handle in handles {
        let status = handle.await.expect("join render task");
        assert_eq!(status, axum::http::StatusCode::OK);
    }

    sleep(std::time::Duration::from_millis(30)).await;
    let drained = read_render_queue(&app).await;
    assert_eq!(drained.max_concurrency, 2);
    assert!(observed_max_active <= 2, "active jobs exceeded configured concurrency: {}", observed_max_active);
    assert!(observed_queued, "expected queued jobs to be observed during burst");
    assert_eq!(drained.active_jobs, 0);
    assert_eq!(drained.queued_jobs, 0);
}

#[tokio::test(flavor = "current_thread")]
async fn render_queue_monitor_recovers_after_timeout_and_panic() {
    let cfg = test_cfg_with(512, 50, 1);
    let app = build_app(&cfg);
    let _lock = ENV_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();
    let _delay = EnvVarGuard::set("PFSE_RENDER_DOC_DELAY_MS", "200");

    let payload = serde_json::json!({
        "document": minimal_doc(),
        "size": {"width": 64, "height": 64},
        "include_label": false
    });

    let timeout_resp = post_render_doc(app.clone(), payload.clone()).await;
    assert_eq!(timeout_resp.status(), axum::http::StatusCode::GATEWAY_TIMEOUT);

    let queued_req = tokio::spawn({
        let app_clone = app.clone();
        let payload_clone = payload.clone();
        async move { post_render_doc(app_clone, payload_clone).await.status() }
    });
    sleep(std::time::Duration::from_millis(20)).await;

    let in_flight = read_render_queue(&app).await;
    assert_eq!(in_flight.max_concurrency, 1);
    assert_eq!(in_flight.active_jobs, 1);
    assert!(in_flight.queued_jobs >= 1);

    let queued_status = queued_req.await.expect("join queued render request");
    assert_eq!(queued_status, axum::http::StatusCode::GATEWAY_TIMEOUT);

    sleep(std::time::Duration::from_millis(450)).await;
    let recovered_after_timeout = read_render_queue(&app).await;
    assert_eq!(recovered_after_timeout.active_jobs, 0);
    assert_eq!(recovered_after_timeout.queued_jobs, 0);

    let _panic = EnvVarGuard::set("PFSE_RENDER_DOC_FAIL", "panic");
    let panic_resp = post_render_doc(app.clone(), payload).await;
    assert_eq!(panic_resp.status(), axum::http::StatusCode::INTERNAL_SERVER_ERROR);

    sleep(std::time::Duration::from_millis(20)).await;
    let recovered_after_panic = read_render_queue(&app).await;
    assert_eq!(recovered_after_panic.active_jobs, 0);
    assert_eq!(recovered_after_panic.queued_jobs, 0);
}
