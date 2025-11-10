use axum::{body::Body, http::Request};
use http_body_util::BodyExt as _;
use tower::ServiceExt;

fn sd() -> f64 {
    // SD = 2 * pi^3
    let pi = std::f64::consts::PI;
    2.0 * pi * pi * pi
}

// Minimal PNG RGBA8 decoder matching the server's encoder (non-interlaced, color type 6, zlib with stored blocks)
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
                assert_eq!(len, 13);
                w = u32::from_be_bytes([data[0], data[1], data[2], data[3]]);
                h = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
                let bit_depth = data[8];
                let color_type = data[9];
                assert_eq!(bit_depth, 8, "bit depth must be 8");
                assert_eq!(color_type, 6, "color type must be RGBA (6)");
            }
            b"IDAT" => {
                idat.extend_from_slice(data);
            }
            b"IEND" => break,
            _ => {}
        }
    }
    // Decompress zlib stream composed of stored blocks (0x78 0x01 header)
    assert!(idat.len() >= 6, "zlib too small");
    // Skip zlib header (2 bytes)
    let mut p = 2usize;
    let expected_raw = (h as usize) * (1 + (w as usize) * 4);
    let mut raw = Vec::with_capacity(expected_raw);
    while raw.len() < expected_raw {
        assert!(p < idat.len());
        let bfinal_btype = idat[p];
        p += 1;
        let btype = (bfinal_btype >> 1) & 0x03;
        assert_eq!(btype, 0, "only stored blocks expected");
        assert!(p + 4 <= idat.len());
        let len = u16::from_le_bytes([idat[p], idat[p + 1]]) as usize;
        let nlen = u16::from_le_bytes([idat[p + 2], idat[p + 3]]) as usize;
        assert_eq!((len ^ nlen) & 0xFFFF, 0xFFFF, "LEN vs NLEN mismatch");
        p += 4;
        assert!(p + len <= idat.len());
        let end = p + len;
        let take = expected_raw - raw.len();
        let end2 = p + take.min(len);
        raw.extend_from_slice(&idat[p..end2]);
        p = end;
    }
    // Verify Adler-32 trailer exists (we don't recompute)
    assert!(idat.len() >= p + 4);
    // Unfilter (filter=0 per scanline)
    let stride = (w as usize) * 4;
    assert_eq!(raw.len(), (h as usize) * (1 + stride));
    let mut rgba = vec![0u8; (w as usize) * (h as usize) * 4];
    for y in 0..(h as usize) {
        let base_raw = y * (1 + stride);
        assert_eq!(raw[base_raw], 0, "only filter 0 supported");
        let src = &raw[base_raw + 1..base_raw + 1 + stride];
        let dst = &mut rgba[y * stride..(y + 1) * stride];
        dst.copy_from_slice(src);
    }
    (w, h, rgba)
}

fn count_alpha_nz(rgba: &[u8]) -> usize {
    rgba.chunks_exact(4).filter(|px| px[3] != 0).count()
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
    let (w, h, rgba_neg) = decode_png_rgba(&bytes_neg);
    assert_eq!(w, size_px);
    assert_eq!(h, size_px);
    let nz_neg = count_alpha_nz(&rgba_neg);
    assert!(nz_neg > 10, "negative half should draw some pixels, got {}", nz_neg);

    // Positive half (within half SD)
    let resp_pos = do_post(&app, mk_body(0.0, sd * 0.5)).await;
    assert_eq!(resp_pos.status(), 200);
    let bytes_pos = resp_pos.into_body().collect().await.unwrap().to_bytes();
    let pos_path = out_dir.join("theta_0_to_pos_half_sd.png");
    std::fs::write(&pos_path, &bytes_pos).unwrap();
    let (_w2, _h2, rgba_pos) = decode_png_rgba(&bytes_pos);
    let nz_pos = count_alpha_nz(&rgba_pos);
    assert!(nz_pos > 10, "positive half should draw some pixels, got {}", nz_pos);

    // Full range (within half SD)
    let resp_full = do_post(&app, mk_body(-sd * 0.5, sd * 0.5)).await;
    assert_eq!(resp_full.status(), 200);
    let bytes_full = resp_full.into_body().collect().await.unwrap().to_bytes();
    let full_path = out_dir.join("theta_neg_to_pos_full_half_sd.png");
    std::fs::write(&full_path, &bytes_full).unwrap();
    let (_w3, _h3, rgba_full) = decode_png_rgba(&bytes_full);
    let nz_full = count_alpha_nz(&rgba_full);

    // Basic invariants: full coverage must be at least either half, and at most sum (overlap possible)
    assert!(nz_full >= nz_neg.max(nz_pos), "full nz {} should be >= max({}, {})", nz_full, nz_neg, nz_pos);
    let total_px = (size_px as usize) * (size_px as usize);
    assert!(nz_full <= (nz_neg + nz_pos).min(total_px));

    // Halves should not be identical images
    assert_ne!(rgba_neg, rgba_pos, "negative and positive halves should differ visually");
}
