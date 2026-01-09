//! Example: render negative and positive halves of the Shadow Domain (SD) range.
//!
//! Demonstrates posting to the backend `/api/render` with explicit `theta_min`/`theta_max`
//! values covering negative, positive, and combined half spans of SD (SD = 2 * pi^3).
//! Saves PNG artifacts to `outcomes/examples/render_halves/` relative to the backend crate root.
//!
//! Run:
//! ```bash
//! cargo run -p pf-synth-backend --example render_halves
//! ```
//!
//! Notes:
//! - Uses an in-file minimal PNG parser only to count non-zero alpha pixels for basic coverage stats.
//! - Adjusts `size_px` (900) to exercise path-render branch (>= 800) without excessive cost.
//! - Intended for manual inspection; not a replacement for automated tests in `tests/render_halves.rs`.

use axum::{body::Body, http::Request};
use http_body_util::BodyExt as _;
use pf_synth_backend::{build_app, config::Config};
use tower::ServiceExt;

fn sd() -> f64 {
    // SD = 2 * pi^3
    let pi = std::f64::consts::PI;
    2.0 * pi * pi * pi
}

// Minimal PNG RGBA8 decoder (non-interlaced, color type 6, filter=0 scanlines, stored zlib blocks)
fn decode_png_rgba(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    assert!(bytes.len() > 8);
    assert_eq!(&bytes[..8], &[137, 80, 78, 71, 13, 10, 26, 10], "PNG signature");
    let mut idx = 8usize;
    let mut w = 0u32;
    let mut h = 0u32;
    let mut idat = Vec::new();
    while idx + 8 <= bytes.len() {
        let len = u32::from_be_bytes([bytes[idx], bytes[idx + 1], bytes[idx + 2], bytes[idx + 3]]) as usize;
        idx += 4;
        let kind = &bytes[idx..idx + 4];
        idx += 4;
        let data = &bytes[idx..idx + len];
        idx += len;
        let _crc = &bytes[idx..idx + 4];
        idx += 4;
        match kind {
            b"IHDR" => {
                w = u32::from_be_bytes([data[0], data[1], data[2], data[3]]);
                h = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
                assert_eq!(data[8], 8, "bit depth must be 8");
                assert_eq!(data[9], 6, "color type must be RGBA (6)");
            }
            b"IDAT" => idat.extend_from_slice(data),
            b"IEND" => break,
            _ => {}
        }
    }
    assert!(idat.len() >= 6, "zlib too small");
    let mut p = 2usize; // skip zlib header
    let expected_raw = (h as usize) * (1 + (w as usize) * 4);
    let mut raw = Vec::with_capacity(expected_raw);
    while raw.len() < expected_raw {
        let bfinal_btype = idat[p];
        p += 1;
        let btype = (bfinal_btype >> 1) & 0x03;
        assert_eq!(btype, 0, "only stored blocks expected");
        let len = u16::from_le_bytes([idat[p], idat[p + 1]]) as usize;
        let nlen = u16::from_le_bytes([idat[p + 2], idat[p + 3]]) as usize;
        assert_eq!((len ^ nlen) & 0xFFFF, 0xFFFF, "LEN vs NLEN mismatch");
        p += 4;
        let end = p + len;
        let take = expected_raw - raw.len();
        let end2 = p + take.min(len);
        raw.extend_from_slice(&idat[p..end2]);
        p = end;
    }
    assert!(idat.len() >= p + 4); // Adler32 present
    let stride = (w as usize) * 4;
    let mut rgba = vec![0u8; (w as usize) * (h as usize) * 4];
    for y in 0..(h as usize) {
        let base = y * (1 + stride);
        assert_eq!(raw[base], 0, "only filter type 0 supported");
        rgba[y * stride..(y + 1) * stride].copy_from_slice(&raw[base + 1..base + 1 + stride]);
    }
    (w, h, rgba)
}

fn count_alpha_nz(rgba: &[u8]) -> usize {
    rgba.chunks_exact(4).filter(|px| px[3] != 0).count()
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cfg = Config::from_env(); // Use env or defaults
    cfg.ensure_dirs()?;
    let app = build_app(&cfg);

    let size_px = 900u32; // path-render branch threshold (>=800)
    let sd = sd();
    let mk_body = |tmin: f64, tmax: f64| {
        serde_json::json!({
            "params": {
                "v": [0.0, 1.0, 1.0],
                "c": 1,
                "y_alpha": 1.0,
                "y_beta": 1.0,
                "e_alpha": 1.0,
                "e_beta": 1.0,
                "r_bias_px": 1.0,
                "r_scale_px": 600.0
            },
            "style": {"stroke_width": 4.0},
            "size_px": size_px,
            "theta_min": tmin,
            "theta_max": tmax
        })
    };

    async fn post(app: &axum::Router, body: serde_json::Value) -> anyhow::Result<(axum::http::StatusCode, Vec<u8>)> {
        let req = Request::builder()
            .method("POST")
            .uri("/api/render")
            .header("content-type", "application/json")
            .body(Body::from(serde_json::to_vec(&body)?))
            .expect("request build");
        let resp = app.clone().oneshot(req).await?;
        let status = resp.status();
        let bytes = resp.into_body().collect().await?.to_bytes().to_vec();
        Ok((status, bytes))
    }

    let out_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("outcomes").join("examples").join("render_halves");
    std::fs::create_dir_all(&out_dir)?;

    let (status_neg, png_neg) = post(&app, mk_body(-sd * 0.5, 0.0)).await?;
    assert_eq!(status_neg, axum::http::StatusCode::OK);
    let (w_neg, h_neg, rgba_neg) = decode_png_rgba(&png_neg);
    let nz_neg = count_alpha_nz(&rgba_neg);
    std::fs::write(out_dir.join("theta_neg_half_sd_to_0.png"), &png_neg)?;

    let (status_pos, png_pos) = post(&app, mk_body(0.0, sd * 0.5)).await?;
    assert_eq!(status_pos, axum::http::StatusCode::OK);
    let (_w_pos, _h_pos, rgba_pos) = decode_png_rgba(&png_pos);
    let nz_pos = count_alpha_nz(&rgba_pos);
    std::fs::write(out_dir.join("theta_0_to_pos_half_sd.png"), &png_pos)?;

    let (status_full, png_full) = post(&app, mk_body(-sd * 0.5, sd * 0.5)).await?;
    assert_eq!(status_full, axum::http::StatusCode::OK);
    let (_w_full, _h_full, rgba_full) = decode_png_rgba(&png_full);
    let nz_full = count_alpha_nz(&rgba_full);
    std::fs::write(out_dir.join("theta_neg_to_pos_full_half_sd.png"), &png_full)?;

    let (status_full, png_full) = post(&app, mk_body(-sd, sd)).await?;
    assert_eq!(status_full, axum::http::StatusCode::OK);
    let (_w_full, _h_full, rgba_full) = decode_png_rgba(&png_full);
    let nz_full = count_alpha_nz(&rgba_full);
    std::fs::write(out_dir.join("theta_neg_to_pos_full_sd.png"), &png_full)?;

    println!("Sizes: neg=({w_neg}x{h_neg}), nz_neg={nz_neg}, nz_pos={nz_pos}, nz_full={nz_full}");
    println!("Coverage invariants: full>=max(neg,pos)={} and full<=neg+pos <= {}", nz_neg.max(nz_pos), nz_neg + nz_pos);

    Ok(())
}
