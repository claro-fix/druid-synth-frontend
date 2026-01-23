#![cfg(all(target_arch = "wasm32", feature = "force-webdriver", feature = "test-api"))]
//! Experimental wasm harness: not run in CI and not part of release coverage. Keep aligned with payload ordering tests, but rely on unit tests for acceptance.

use std::{cell::RefCell, rc::Rc, time::Duration};

use gloo::timers::future::sleep;
use wasm_bindgen_test::*;
use south_north::canvas::{CanvasEntry, CanvasFill, PlacementSpec, RenderMode, StyleSpec, ThetaSpec};
use south_north::math::SD as SN_SD;
use south_north::pf_synth::core::PfSynthArgs;
use south_north::style::Color;
use pf_synth_shared::{CanvasDocument, DEFAULT_THETA_SAMPLES};
use pf_synth_preset_editor::RenderSize;
use pf_synth_preset_editor::model::layer_meta::LayerMeta;
use pf_synth_preset_editor::model::trace::{TraceRenderMode, TraceState};
use pf_synth_preset_editor::render_orchestrator::{apply_activations_and_visibility, assemble_payload, RenderOrchestrator, RenderTrigger, RealClock};
use pf_synth_preset_editor::render_orchestrator::testing::take_last_render_payload;
use pf_synth_preset_editor::{DecodedImageCache, LruCache};
use serde_json;
use yew::prelude::*;

wasm_bindgen_test_configure!(run_in_browser);

#[function_component(PreDispatchHarness)]
fn pre_dispatch_harness() -> Html {
    let preset = use_state(|| pf_synth_shared::PfSynthPreset {
        label: Some("Harness".into()),
        activation: pf_synth_shared::Activation::Binary { v: vec![false; 64] },
        evolution: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
        yarn: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
        resolution: std::num::NonZeroU32::new(1).unwrap(),
        expected_l_len: 64,
        version: 1,
    });
    let include_label = use_state(|| false);
    let domain_mode_state = use_state(|| pf_synth_preset_editor::DomainMode::FullSdFull);
    let r_bias_px = use_state(|| pf_synth_preset_editor::R_BIAS_PX);
    let r_scale_px = use_state(|| 128.0_f64);
    let activations = use_state(|| {
        let mut v = vec![0.0f32; 64];
        v[0] = 1.0;
        v[1] = 1.0;
        v
    });
    let muted = use_state(|| vec![false; 64]);

    let base_entry = {
        let args = PfSynthArgs::with_v((*activations).iter().map(|&x| x as f64).collect());
        let theta = ThetaSpec::path(-SN_SD, SN_SD, DEFAULT_THETA_SAMPLES);
        CanvasEntry {
            args,
            theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 128.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        }
    };
    let doc_state = use_state(|| CanvasDocument { version: "1.0".into(), canvas_size: (128, 128), entries: vec![base_entry] });
    let metas_state = use_state(|| {
        let mut meta = LayerMeta::new("layer-1", "Layer 1");
        let mut t1 = TraceState::default();
        t1.theta_start = -SN_SD / 8.0;
        t1.theta_end = -SN_SD / 4.0;
        t1.render_mode = TraceRenderMode::Points;
        t1.stroke_color = Color::new(0.0, 1.0, 1.0, 1.0);
        t1.stroke_width = 4.0;

        let mut t2 = TraceState::default();
        t2.theta_start = SN_SD / 8.0;
        t2.theta_end = SN_SD / 4.0;
        t2.render_mode = TraceRenderMode::Stroke;
        t2.stroke_color = Color::new(1.0, 0.0, 1.0, 1.0);
        t2.stroke_width = 2.0;

        meta.traces = vec![t1, t2];
        vec![meta]
    });
    let render_size = use_state(|| RenderSize::Custom(128));
    let cache = Rc::new(RefCell::new(LruCache::with_cap(4)));
    let decoded_cache = Rc::new(RefCell::new(DecodedImageCache::new(2)));
    let object_url = use_state(|| None::<String>);
    let loading = use_state(|| false);
    let error = use_state(|| None::<String>);
    let img_decoding = use_state(|| false);
    let last_completed_id = Rc::new(RefCell::new(0u64));

    let orchestrator = use_state(|| {
        RenderOrchestrator::new_rc(
            RealClock,
            0,
            500,
            doc_state.clone(),
            metas_state.clone(),
            preset.clone(),
            render_size.clone(),
            domain_mode_state.clone(),
            include_label.clone(),
            r_bias_px.clone(),
            r_scale_px.clone(),
            cache.clone(),
            decoded_cache.clone(),
            object_url.clone(),
            loading.clone(),
            error.clone(),
            img_decoding.clone(),
            activations.clone(),
            muted.clone(),
            last_completed_id.clone(),
            None,
        )
    });

    {
        let orchestrator_handle = orchestrator.clone();
        let doc = doc_state.clone();
        let metas = metas_state.clone();
        let activations = activations.clone();
        let muted = muted.clone();
        let render_size = render_size.clone();
        let include_label = include_label.clone();
        use_effect_with((), move |_| {
            let expanded = apply_activations_and_visibility(&(*doc), &(*metas), &(*activations), &(*muted));
            let payload = assemble_payload(expanded, *render_size, *include_label);
            let orchestrator_rc = (*orchestrator_handle).clone();
            orchestrator_rc.borrow_mut().request(RenderTrigger::ExplicitUserRequest, payload);
            || ()
        });
    }

    Html::default()
}

#[wasm_bindgen_test(async)]
async fn two_traces_present_before_backend_call() {
    let _ = take_last_render_payload();
    yew::Renderer::<PreDispatchHarness>::new().render();

    let mut captured = None;
    for _ in 0..20 {
        if let Some(p) = take_last_render_payload() {
            captured = Some(p);
            break;
        }
        sleep(Duration::from_millis(50)).await;
    }
    let payload = captured.expect("payload captured pre-dispatch");
    assert_eq!(payload.doc.entries.len(), 2, "two traces should produce two entries pre-dispatch");

    let spans: Vec<(f64, f64, RenderMode)> = payload.doc.entries.iter().map(|e| (e.theta.start, e.theta.end, e.theta.mode)).collect();
    assert!((spans[0].0 - (-SN_SD / 8.0)).abs() < 1e-9, "trace A theta start");
    assert!((spans[0].1 - (-SN_SD / 4.0)).abs() < 1e-9, "trace A theta end");
    assert_eq!(spans[0].2, RenderMode::Points, "trace A render mode");
    assert!((spans[1].0 - (SN_SD / 8.0)).abs() < 1e-9, "trace B theta start");
    assert!((spans[1].1 - (SN_SD / 4.0)).abs() < 1e-9, "trace B theta end");
    assert_eq!(spans[1].2, RenderMode::Path, "trace B render mode");

    let strokes: Vec<(f32, (f32, f32, f32))> = payload
        .doc
        .entries
        .iter()
        .map(|e| {
            let stroke = e.style.stroke.as_ref().expect("stroke present");
            (stroke.width, (stroke.color.r, stroke.color.g, stroke.color.b))
        })
        .collect();
    assert_eq!(strokes[0], (4.0, (0.0, 1.0, 1.0)));
    assert_eq!(strokes[1], (2.0, (1.0, 0.0, 1.0)));

    let json = serde_json::to_string(&payload.doc).expect("serialize document");
    let back: CanvasDocument = serde_json::from_str(&json).expect("deserialize document");
    assert_eq!(back.entries.len(), 2, "json round-trip keeps entries");
    assert_eq!(back.entries[0].theta.mode, RenderMode::Points);
    assert_eq!(back.entries[1].theta.mode, RenderMode::Path);
}

#[function_component(FillPayloadHarness)]
fn fill_payload_harness() -> Html {
    let preset = use_state(|| pf_synth_shared::PfSynthPreset {
        label: Some("Harness".into()),
        activation: pf_synth_shared::Activation::Binary { v: vec![false; 64] },
        evolution: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
        yarn: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
        resolution: std::num::NonZeroU32::new(1).unwrap(),
        expected_l_len: 64,
        version: 1,
    });
    let include_label = use_state(|| false);
    let domain_mode_state = use_state(|| pf_synth_preset_editor::DomainMode::FullSdFull);
    let r_bias_px = use_state(|| pf_synth_preset_editor::R_BIAS_PX);
    let r_scale_px = use_state(|| 128.0_f64);
    let activations = use_state(|| {
        let mut v = vec![0.0f32; 64];
        v[0] = 1.0;
        v[1] = 1.0;
        v
    });
    let muted = use_state(|| vec![false; 64]);

    let base_entry = {
        let args = PfSynthArgs::with_v((*activations).iter().map(|&x| x as f64).collect());
        let theta = ThetaSpec::path(-SN_SD, SN_SD, DEFAULT_THETA_SAMPLES);
        CanvasEntry {
            args,
            theta,
            style: StyleSpec::default(),
            placement: PlacementSpec { output_size: 128.0, offset_x: 0.0, offset_y: 0.0, rotation_deg: 0.0 },
        }
    };
    let doc_state = use_state(|| CanvasDocument { version: "1.0".into(), canvas_size: (128, 128), entries: vec![base_entry] });
    let metas_state = use_state(|| {
        let mut meta = LayerMeta::new("layer-1", "Layer 1");

        let mut stroke_fill = TraceState::default();
        stroke_fill.theta_start = -SN_SD / 6.0;
        stroke_fill.theta_end = -SN_SD / 7.5;
        stroke_fill.render_mode = TraceRenderMode::Stroke;
        stroke_fill.stroke_color = Color::new(0.1, 0.9, 0.1, 0.9);
        stroke_fill.stroke_width = 3.0;
        stroke_fill.fill = true;
        stroke_fill.fill_color = Color::new(0.8, 0.2, 0.6, 0.6);
        stroke_fill.fill_alpha = 0.6;

        let mut points_trace = TraceState::default();
        points_trace.theta_start = SN_SD / 10.0;
        points_trace.theta_end = SN_SD / 5.0;
        points_trace.render_mode = TraceRenderMode::Points;
        points_trace.stroke_color = Color::new(0.2, 0.3, 0.9, 0.8);
        points_trace.stroke_width = 1.5;
        points_trace.fill = false;

        meta.traces = vec![stroke_fill, points_trace];
        vec![meta]
    });
    let render_size = use_state(|| RenderSize::Custom(128));
    let cache = Rc::new(RefCell::new(LruCache::with_cap(4)));
    let decoded_cache = Rc::new(RefCell::new(DecodedImageCache::new(2)));
    let object_url = use_state(|| None::<String>);
    let loading = use_state(|| false);
    let error = use_state(|| None::<String>);
    let img_decoding = use_state(|| false);
    let last_completed_id = Rc::new(RefCell::new(0u64));

    let orchestrator = use_state(|| {
        RenderOrchestrator::new_rc(
            RealClock,
            0,
            doc_state.clone(),
            metas_state.clone(),
            preset.clone(),
            render_size.clone(),
            domain_mode_state.clone(),
            include_label.clone(),
            r_bias_px.clone(),
            r_scale_px.clone(),
            cache.clone(),
            decoded_cache.clone(),
            object_url.clone(),
            loading.clone(),
            error.clone(),
            img_decoding.clone(),
            activations.clone(),
            muted.clone(),
            last_completed_id.clone(),
            None,
        )
    });

    {
        let orchestrator_handle = orchestrator.clone();
        let doc = doc_state.clone();
        let metas = metas_state.clone();
        let activations = activations.clone();
        let muted = muted.clone();
        let render_size = render_size.clone();
        let include_label = include_label.clone();
        use_effect_with((), move |_| {
            let expanded = apply_activations_and_visibility(&(*doc), &(*metas), &(*activations), &(*muted));
            let payload = assemble_payload(expanded, *render_size, *include_label);
            let orchestrator_rc = (*orchestrator_handle).clone();
            orchestrator_rc.borrow_mut().request(RenderTrigger::ExplicitUserRequest, payload);
            || ()
        });
    }

    Html::default()
}

#[wasm_bindgen_test(async)]
async fn fill_fields_present_in_render_payload() {
    let _ = take_last_render_payload();
    yew::Renderer::<FillPayloadHarness>::new().render();

    let mut captured = None;
    for _ in 0..20 {
        if let Some(p) = take_last_render_payload() {
            captured = Some(p);
            break;
        }
        sleep(Duration::from_millis(50)).await;
    }
    let payload = captured.expect("payload captured pre-dispatch");
    assert_eq!(payload.doc.entries.len(), 2, "two traces should produce two entries pre-dispatch");

    let first = &payload.doc.entries[0];
    match &first.style.fill {
        CanvasFill::Flat { color, alpha } => {
            assert!((*alpha - 0.6).abs() < 1e-6, "stroke fill alpha should pass through");
            assert!((color.r - 0.8).abs() < 1e-6);
            assert!((color.g - 0.2).abs() < 1e-6);
            assert!((color.b - 0.6).abs() < 1e-6);
            assert!((color.a - 0.6).abs() < 1e-6, "fill color alpha should be preserved");
        }
        other => panic!("unexpected fill variant: {:?}", other),
    }

    let second = &payload.doc.entries[1];
    match &second.style.fill {
        CanvasFill::Flat { color, alpha } => {
            assert!((*alpha - 1.0).abs() < 1e-6, "points mode should force alpha to 1.0");
            assert!((color.r - 0.2).abs() < 1e-6);
            assert!((color.g - 0.3).abs() < 1e-6);
            assert!((color.b - 0.9).abs() < 1e-6);
            assert!((color.a - 0.8).abs() < 1e-6, "points fill color should reuse stroke alpha");
        }
        other => panic!("unexpected fill variant: {:?}", other),
    }
}
