#![cfg(target_arch = "wasm32")]

use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use wasm_bindgen_test::*;
use js_sys::{Array, Uint8Array};
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, HtmlImageElement, Url, window};
use south_north::canvas::{CanvasEntry, PlacementSpec, RenderMode, StyleSpec, ThetaSpec};
use south_north::math::SD as SN_SD;
use south_north::pf_synth::core::PfSynthArgs;
use south_north::style::Color;
use pf_synth_shared::{CanvasDocument, DEFAULT_THETA_SAMPLES};
use pf_synth_preset_editor::render_orchestrator::apply_activations_and_visibility;
use pf_synth_preset_editor::model::layer_meta::LayerMeta;
use pf_synth_preset_editor::model::trace::{TraceRenderMode, TraceState};

wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

// Ensure the pre-dispatch document contains both traces with stable ordering and distinct styles.
#[wasm_bindgen_test]
fn two_traces_present_before_backend_call() {
    let args = PfSynthArgs::with_v(vec![0.0, 1.0]);
    let theta = ThetaSpec::path(-SN_SD, SN_SD, DEFAULT_THETA_SAMPLES);
    let entry = CanvasEntry {
        args,
        theta,
        style: StyleSpec::default(),
        placement: PlacementSpec { output_size: 128.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
    };
    let doc = CanvasDocument { version: "1.0".into(), canvas_size: (128, 128), entries: vec![entry] };

    let mut meta = LayerMeta::new("layer-1", "Layer 1");
    let mut t1 = TraceState::default();
    t1.theta_start = -SN_SD / 8.0;
    t1.theta_end = -SN_SD / 4.0;
    t1.render_mode = TraceRenderMode::Points;
    t1.stroke_color = Color::new(0.0, 1.0, 1.0, 1.0); // cyan
    t1.stroke_width = 4.0; // point size ≈ 4 px

    let mut t2 = TraceState::default();
    t2.theta_start = SN_SD / 8.0;
    t2.theta_end = SN_SD / 4.0;
    t2.render_mode = TraceRenderMode::Stroke;
    t2.stroke_color = Color::new(1.0, 0.0, 1.0, 1.0); // magenta
    t2.stroke_width = 2.0;

    meta.traces = vec![t1, t2];

    let expanded = apply_activations_and_visibility(&doc, &[meta], &[1.0, 1.0], &[false, false]);
    assert_eq!(expanded.entries.len(), 2, "two traces should produce two entries pre-dispatch");

    // Ordering and theta spans
    let spans: Vec<(f64, f64, RenderMode)> = expanded
        .entries
        .iter()
        .map(|e| (e.theta.start, e.theta.end, e.theta.mode))
        .collect();
    assert_eq!(spans[0], (-SN_SD / 8.0, -SN_SD / 4.0, RenderMode::Points));
    assert_eq!(spans[1], (SN_SD / 8.0, SN_SD / 4.0, RenderMode::Path));

    // Style (stroke width/color) per entry
    let strokes: Vec<(f32, (f32, f32, f32))> = expanded
        .entries
        .iter()
        .map(|e| {
            let stroke = e.style.stroke.as_ref().expect("stroke present");
            (
                stroke.width,
                (stroke.color.r, stroke.color.g, stroke.color.b),
            )
        })
        .collect();
    assert_eq!(strokes[0], (4.0, (0.0, 1.0, 1.0)));
    assert_eq!(strokes[1], (2.0, (1.0, 0.0, 1.0)));

    // Round-trip serialization preserves both entries
    let json = serde_json::to_string(&expanded).expect("serialize document");
    let back: CanvasDocument = serde_json::from_str(&json).expect("deserialize document");
    assert_eq!(back.entries.len(), 2, "json round-trip keeps entries");
    assert_eq!(back.entries[0].theta.mode, RenderMode::Points);
    assert_eq!(back.entries[1].theta.mode, RenderMode::Path);

    // Always attempt a real render and drop a preview + download link so opening the test page shows the output.
    if let Some(win) = window() {
        let doc_for_render = expanded.clone();
        spawn_local(async move {
            let (w, h) = doc_for_render.canvas_size;
            match pf_synth_preset_editor::api::render_doc(&doc_for_render, w, h, false).await {
                Ok(bytes) => {
                    let array = Uint8Array::from(bytes.as_slice());
                    let blob_parts = Array::new();
                    blob_parts.push(&array);
                    let mut opts = BlobPropertyBag::new();
                    opts.set_type("image/png");
                    let blob = Blob::new_with_u8_array_sequence_and_options(&blob_parts, &opts).unwrap();
                    let url = Url::create_object_url_with_blob(&blob).unwrap_or_default();

                    if let Some(doc) = win.document() {
                        // Inline preview for quick visual check.
                        let img = HtmlImageElement::new().unwrap();
                        img.set_src(&url);
                        img.set_id("render-doc-preview");
                        img.set_attribute("style", "max-width: 90vw; max-height: 90vh; display: block; margin-top: 12px;").ok();
                        if let Some(body) = doc.body() {
                            let _ = body.append_child(&img);
                        }

                        // Auto-download so the artifact is saved when the page opens.
                        if let Ok(link) = doc
                            .create_element("a")
                            .and_then(|el| el.dyn_into::<HtmlAnchorElement>().map_err(|e| e.into()))
                        {
                            link.set_href(&url);
                            link.set_download("two-trace.png");
                            link.set_id("render-doc-download");
                            link.set_attribute("style", "display: none;").ok();
                            if let Some(body) = doc.body() {
                                let _ = body.append_child(&link);
                                link.click();
                            }
                        }
                    }
                }
                Err(e) => {
                    web_sys::console::error_1(&format!("render_doc error: {}", e).into());
                }
            }
        });
    }
}
