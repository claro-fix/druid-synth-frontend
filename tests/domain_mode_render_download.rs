#![cfg(not(target_arch = "wasm32"))]
//! Integration test: simulate user selecting DomainMode presets (HalfSdLeft, HalfSdFull, HalfSdRight)
//! and downloading the resulting PNG renders. Leaves output files under
//! `target/test-artifacts/domain_mode/` for manual inspection.
//!
//! This exercises end-to-end: build backend app -> POST /api/render_doc with explicit theta_min/theta_max
//! -> write PNG bytes to disk.

use axum::http::Request;
use axum::body::Body;
use http_body_util::BodyExt as _;
use pf_synth_shared::{CanvasDocument, DEFAULT_THETA_SAMPLES};
use south_north::canvas::{CanvasEntry, PlacementSpec, StyleSpec, ThetaSpec};
use south_north::pf_synth::core::PfSynthArgs;
use south_north::style::{Color, Stroke};
use tower::ServiceExt; // for oneshot

fn sd() -> f64 {
    let pi = std::f64::consts::PI;
    2.0 * pi * pi * pi
}

// Decode minimal RGBA size for basic assertions (reuse logic similar to backend tests but trimmed)
fn decode_png(bytes: &[u8]) -> (u32, u32) {
    assert!(bytes.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]));
    let mut i = 8usize;
    let mut w = 0u32;
    let mut h = 0u32;
    while i + 12 <= bytes.len() {
        let len = u32::from_be_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]) as usize;
        i += 4;
        let kind = &bytes[i..i + 4];
        i += 4;
        let data = &bytes[i..i + len];
        i += len;
        i += 4; // skip CRC
        if kind == b"IHDR" {
            w = u32::from_be_bytes([data[0], data[1], data[2], data[3]]);
            h = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
            break;
        }
    }
    (w, h)
}

#[tokio::test(flavor = "current_thread")]
async fn domain_modes_render_and_download() {
    // Config with temp data dir; outputs go to target/test-artifacts/domain_mode
    let temp = tempfile::tempdir().unwrap();
    let cfg = pf_synth_backend::config::Config {
        data_dir: temp.path().to_path_buf(),
        render_tmp_dir: temp.path().join("renders"),
        index_name: "index-local.json".into(),
        allow_origin: Some("*".into()),
        bind_addr: "127.0.0.1:0".into(),
        fsync_writes: false,
        render_timeout_ms: 30_000,
        max_render_px: 1_600,
        max_render_concurrency: 4,
    };
    cfg.ensure_dirs().unwrap();
    let app = pf_synth_backend::build_app(&cfg);

    let out_dir = std::path::PathBuf::from("target/test-artifacts/domain_mode");
    std::fs::create_dir_all(&out_dir).unwrap();

    // Shared params baseline (smallish size for speed but path branch): use 900px (>800 path branch threshold in backend)
    let size_px = 900u32;
    let base_args =
        PfSynthArgs { v: vec![0.0, 1.0, 1.0], l: None, c: 1, y_alpha: 1.0, y_beta: 1.0, e_alpha: 1.0, e_beta: 1.0, r_bias_px: 0.0, r_scale_px: 220.0 };

    struct Case {
        name: &'static str,
        tmin: f64,
        tmax: f64,
    }
    let sd = sd();
    let cases = [
        Case { name: "half_left", tmin: -sd * 0.5, tmax: 0.0 },
        Case { name: "half_full", tmin: -sd * 0.5, tmax: sd * 0.5 },
        Case { name: "half_right", tmin: 0.0, tmax: sd * 0.5 },
        Case { name: "full_left", tmin: -sd, tmax: 0.0 },
        Case { name: "full_full", tmin: -sd, tmax: sd },
        Case { name: "full_right", tmin: 0.0, tmax: sd },
    ];

    for c in cases.iter() {
        let theta = ThetaSpec::path(c.tmin, c.tmax, DEFAULT_THETA_SAMPLES);
        let mut style = StyleSpec::default();
        style.stroke = Some(Stroke::new(4.0, Color::WHITE));
        let entry = CanvasEntry {
            args: base_args.clone(),
            theta,
            style,
            placement: PlacementSpec { output_size: size_px as f64, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        };
        let doc = CanvasDocument { version: "1.0".into(), canvas_size: (size_px, size_px), entries: vec![entry] };
        let body = serde_json::json!({
            "document": doc,
            "size": {"width": size_px, "height": size_px},
            "include_label": false
        });
        let req = Request::builder()
            .method("POST")
            .uri("/api/render_doc")
            .header("content-type", "application/json")
            .body(Body::from(serde_json::to_vec(&body).unwrap()))
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), 200, "render failed for {}", c.name);
        let bytes = resp.into_body().collect().await.unwrap().to_bytes();
        assert!(bytes.len() > 200, "PNG too small for {}", c.name);
        let (w, h) = decode_png(&bytes);
        assert_eq!(w, size_px);
        assert_eq!(h, size_px);
        let path = out_dir.join(format!("domain_mode_{}_θ_{:.3}_{:.3}.png", c.name, c.tmin, c.tmax));
        std::fs::write(&path, &bytes).unwrap();
        // Basic distinctness heuristic: hash file content differs across modes
    }

    // Verify files exist
    let mut written = 0usize;
    for entry in std::fs::read_dir(&out_dir).unwrap() {
        let e = entry.unwrap();
        if e.path().extension().map(|x| x == "png").unwrap_or(false) {
            written += 1;
        }
    }
    assert_eq!(written, cases.len(), "Expected {} PNG outputs, found {}", cases.len(), written);
}
