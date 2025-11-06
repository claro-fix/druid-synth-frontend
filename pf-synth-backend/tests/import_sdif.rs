//! SDIF import integration test (gated by `sdif-tests` feature).
//! Enable via: `cargo test -p pf-synth-backend --features sdif-tests`.
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use tower::ServiceExt;
use pf_synth_backend::{build_app, config::Config};

#[tokio::test]
async fn import_sdif_single_frame_to_preset() {
    // Build a small SDIF buffer with one EENV/EOSC row: Frequency=4.0 (2^2) → Counts with prime index 1 = 2 and exponent >= 2
    let mut buf = Vec::new();
    sdif_crate::writer::Writer::write_header(&mut buf, &sdif_crate::types::SdifHeader { special_frame_size: 8, spec_version: 3 }).unwrap();
    let mut sw = sdif_crate::spectral::SpectralFrameWriter::new(&mut buf);
    sw.declare_default_types().unwrap();
    sw.write_stream_ids(&[(1, "mono")]).unwrap();
    let spec = sdif_crate::spectral::Spectrum::from_iter([sdif_crate::spectral::Partial::new(1, 4.0, 0.5, 0.0)]);
    sw.write_eenv(0.0, 1, &spec).unwrap();

    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().to_path_buf();
    let mut cfg = Config::from_env();
    cfg.data_dir = data_dir;
    cfg.ensure_dirs().unwrap();
    let app = build_app(&cfg);

    let req =
        Request::builder().method("POST").uri("/api/presets/import/sdif").header("content-type", "application/octet-stream").body(Body::from(buf)).unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let preset: serde_json::Value = serde_json::from_slice(&body).unwrap();
    // should be counts with first prime (2) having exponent >= 2 and expected_l_len >= 1
    assert_eq!(preset.get("version").unwrap().as_u64().unwrap(), 1);
    assert!(preset.get("expected_l_len").unwrap().as_u64().unwrap() >= 1);
}
