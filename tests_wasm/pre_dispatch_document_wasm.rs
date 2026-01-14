#![cfg(target_arch = "wasm32")]

use wasm_bindgen_test::*;
use south_north::canvas::{CanvasEntry, PlacementSpec, StyleSpec, ThetaSpec};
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
    t1.theta_start = -1.0;
    t1.theta_end = 0.0;
    t1.render_mode = TraceRenderMode::Stroke;
    t1.stroke_color = Color::new(1.0, 0.0, 0.0, 1.0);

    let mut t2 = TraceState::default();
    t2.theta_start = 2.0;
    t2.theta_end = 3.0;
    t2.render_mode = TraceRenderMode::Stroke;
    t2.stroke_color = Color::new(0.0, 0.0, 1.0, 1.0);

    meta.traces = vec![t1, t2];

    let expanded = apply_activations_and_visibility(&doc, &[meta], &[1.0, 1.0], &[false, false]);
    assert_eq!(expanded.entries.len(), 2, "two traces should produce two entries pre-dispatch");
    let starts: Vec<f64> = expanded.entries.iter().map(|e| e.theta.start).collect();
    assert_eq!(starts, vec![-1.0, 2.0], "traces must stay ordered before backend dispatch");

    let colors: Vec<(f64, f64, f64)> = expanded
        .entries
        .iter()
        .map(|e| {
            let stroke = e.style.stroke.as_ref().expect("stroke present");
            (
                stroke.color.r as f64,
                stroke.color.g as f64,
                stroke.color.b as f64,
            )
        })
        .collect();
    assert_eq!(colors[0], (1.0, 0.0, 0.0));
    assert_eq!(colors[1], (0.0, 0.0, 1.0));
}
