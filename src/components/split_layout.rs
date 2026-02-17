use gloo::timers::callback::Timeout;
use yew::prelude::*;
use crate::app_provider::{RestoreStatus, RestoreStatusContext};
use crate::components::pip_nav::PipNav;
use crate::components::primary_canvas_row::PrimaryCanvasRow;
use crate::components::presets::PRESETS;
use crate::components::history_strip::HistoryStrip;
use crate::snapshots::{SnapshotEntry, SnapshotParams};
use crate::validation::C_MIN;
use web_sys::{HtmlCanvasElement, KeyboardEvent, MouseEvent, WheelEvent};
use wasm_bindgen::JsCast;

const MIN_ZOOM: f64 = 0.25;
const MAX_ZOOM: f64 = 6.0;

fn render_size_from_px(px: u32) -> crate::core::RenderSize {
    match px {
        512 => crate::core::RenderSize::Px512,
        700 => crate::core::RenderSize::Px700,
        1400 => crate::core::RenderSize::Px1400,
        2100 => crate::core::RenderSize::Px2100,
        2800 => crate::core::RenderSize::Px2800,
        5600 => crate::core::RenderSize::Px5600,
        v => crate::core::RenderSize::Custom(v),
    }
}

#[derive(PartialEq, Clone, Copy)]
pub enum PageKind {
    Settings,
    Creator,
    Export,
}

#[function_component(SplitLayout)]
pub fn split_layout() -> Html {
    // crate::log("SplitLayout: render start");
    // Layout sizing state: left pane width in pixels (not persisted)
    // Task 48: authoritative clamp constants (shared also in ui_constants.rs)
    const MIN_LEFT_PX: f64 = crate::ui_constants::MIN_LEFT_PX; // 360px min width (bottom dock spec)
    const MAX_LEFT_FRACTION: f64 = crate::ui_constants::MAX_LEFT_FRACTION; // 0.5 (50%)
    const GUTTER_W: f64 = 8.0;
    let left_px = use_state(|| 420.0_f64);
    let dock_open = use_state(|| true);
    let container_ref = use_node_ref();
    // Default to Creator so users land in the authoring stack first
    let page = use_state(|| PageKind::Creator);
    // Placeholder preset & trigger handles for header integration until full new-UI state wiring lands.
    let preset = use_state(|| pf_synth_shared::PfSynthPreset {
        label: Some("Untitled".to_string()),
        activation: pf_synth_shared::Activation::Counts { v: vec![0; 8] },
        evolution: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
        yarn: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
        resolution: std::num::NonZeroU32::new(1).unwrap(),
        expected_l_len: 8,
        version: 1,
    });
    // Render parameters and orchestrator wiring
    let include_label = use_state(|| true);
    let domain_mode = use_state(|| crate::core::DomainMode::Custom { min: -crate::core::SD * 0.5, max: crate::core::SD * 0.5 });
    // Orchestrator service (must be declared before we derive activation/muted hooks from it)
    let orchestrator_service = crate::render_orchestrator::use_render_orchestrator();
    let render_dispatcher = crate::render_dispatcher::use_render_dispatcher();
    let restore_status_ctx = use_context::<RestoreStatusContext>();
    let restore_status = restore_status_ctx.as_ref().map(|c| c.status()).unwrap_or(RestoreStatus::Skipped);
    // Source of truth for activations/muted now comes from OrchestratorService (AppProvider).
    // Hooks must be top-level; declare fallback then replace if service provides handles.
    // Seed fallback with visible non-zero entries so backend skip-on-zero guard does not fire in dev shells.
    let fallback_activations = use_state(|| {
        let mut v = vec![0.0_f32; 8];
        if !v.is_empty() {
            v[1] = 1.0;
            if v.len() > 3 {
                v[3] = 1.0;
            }
        }
        v
    });
    let fallback_muted = use_state(|| vec![false; 8]);
    let activations =
        if let Some(svc) = orchestrator_service.as_ref() { svc.activations_handle().unwrap_or(fallback_activations) } else { fallback_activations };
    let muted = if let Some(svc) = orchestrator_service.as_ref() { svc.muted_handle().unwrap_or(fallback_muted) } else { fallback_muted };
    let activations_edit = {
        let acts = (*activations).clone();
        use_state(|| acts.iter().map(|v| format!("{:.3}", v)).collect::<Vec<String>>())
    };
    // Activation length normalization: keep edit/muted vectors aligned when resolution changes.
    // Grid resolution mirror (stable hook position). The grid derives primes from activations length, but we pass this for UI completeness.
    let grid_resolution = {
        let len = (*activations).len() as u32;
        use_state(|| len)
    };
    // Keep grid_resolution and activations_edit vector length in sync with activations length changes.
    {
        let activations = activations.clone();
        let activations_edit = activations_edit.clone();
        let grid_resolution = grid_resolution.clone();
        use_effect_with((*activations).len(), move |len: &usize| {
            let len_u = *len as u32;
            if *grid_resolution != len_u {
                grid_resolution.set(len_u);
            }
            if (*activations_edit).len() != *len {
                let mut new_edit = Vec::with_capacity(*len);
                for v in (*activations).iter() {
                    new_edit.push(format!("{:.3}", v));
                }
                activations_edit.set(new_edit);
            }
            || ()
        });
    }
    // Note: activations_edit is kept in sync by grid on commit and via length-sync above.
    // Radius params: bias fixed at 0.0 (hidden), scale from settings with default
    let r_bias_px = use_state(|| 0.0_f64);
    let width_px_state = use_state(|| crate::persistence::get_u32(crate::persistence::keys::DEFAULT_RENDER_PX, 512));
    let height_px_state = use_state(|| crate::persistence::get_u32(crate::persistence::keys::DEFAULT_RENDER_PX, 512));
    let orientation_state = use_state(|| crate::components::canvas_settings_section::Orientation::Square);
    let aspect_value_state = use_state(|| "1:1".to_string());
    let ratio_locked_state = use_state(|| true);
    let scale_px_state = use_state(|| (*width_px_state).max(*height_px_state));
    let checkerboard = use_state(|| false);
    let canvas_store = crate::components::canvas_store::use_canvas_store();
    // UI-only visual toggle: rounded canvas (square vs circle) — not persisted
    let is_rounded = use_state(|| false);
    // UI-only visual toggle: canvas background dark mode (false = light/white, true = dark/black) — not persisted
    // Default changed to dark mode per user preference
    let canvas_bg_dark = use_state(|| true);
    // UI-only download guard: prevent concurrent downloads
    let download_in_progress = use_state(|| false);
    // Parameter C state (placeholder scalar until full pairing logic integrated)
    let c_state = use_state(|| C_MIN);
    // Recent render args log (for dev inspection)
    let render_args_log = use_state(|| Vec::<crate::RenderArgs>::new());
    // Current render size tier derived from scale_px_state
    let render_size = use_state(|| render_size_from_px((*width_px_state).max(*height_px_state)));
    // Shared label state for panels
    let label_handle = use_state(|| preset.label.clone());
    // Mirror of scale_px_state as floating value for radius calculations
    let r_scale_px = use_state(|| (*width_px_state).max(*height_px_state) as f64);
    // Snapshot of orchestrator state (live image URL, status) shared across panels.
    let orchestrator_snapshot = orchestrator_service.as_ref().map(|s| s.snapshot());
    let live_preview_url = orchestrator_snapshot.as_ref().and_then(|s| s.object_url.clone());
    let canvas_loading = orchestrator_snapshot.as_ref().map(|s| s.loading || s.backend_in_flight).unwrap_or(false);
    #[cfg(target_arch = "wasm32")]
    let live_preview_canvas: Option<HtmlCanvasElement> = None;
    #[cfg(not(target_arch = "wasm32"))]
    let live_preview_canvas: Option<HtmlCanvasElement> = None;

    // Keep CanvasDocument canvas_size and placement output sizes in sync with UI dimensions.
    {
        let canvas_store = canvas_store.clone();
        let width_px_state = width_px_state.clone();
        let height_px_state = height_px_state.clone();
        use_effect_with((*width_px_state, *height_px_state), move |(w, h): &(u32, u32)| {
            if let Some(store) = canvas_store.as_ref() {
                let mut doc = (*store.doc).clone();
                let min_dim = (*w).min(*h) as f64;
                let max_dim = (*w).max(*h) as f64;
                doc.canvas_size = (*w, *h);
                for entry in doc.entries.iter_mut() {
                    entry.placement.output_size = min_dim;
                }
                store.doc.set(doc);
                crate::log(&format!("SplitLayout: canvas doc resized -> {}x{} (output {:.2} / scale {:.2})", *w, *h, min_dim, max_dim));
            }
            || ()
        });
    }

    // Keep CanvasDocument args.c in sync with the slider state.
    {
        let canvas_store = canvas_store.clone();
        let c_state = c_state.clone();
        use_effect_with(*c_state, move |c_val: &u32| {
            if let Some(store) = canvas_store.as_ref() {
                let mut doc = (*store.doc).clone();
                let mut changed = false;
                for entry in doc.entries.iter_mut() {
                    if entry.args.c != *c_val {
                        entry.args.c = *c_val;
                        changed = true;
                    }
                }
                if changed {
                    store.doc.set(doc);
                }
            }
            || ()
        });
    }
    let on_execute = {
        let render_args_log = render_args_log.clone();
        Callback::from(move |args: crate::RenderArgs| {
            let mut v = (*render_args_log).clone();
            v.insert(0, args); // newest at front
            if v.len() > 20 {
                v.pop();
            }
            render_args_log.set(v);
        })
    };
    let dispatch_render = {
        let dispatcher = render_dispatcher.clone();
        let canvas_store = canvas_store.clone();
        let activations = activations.clone();
        let muted = muted.clone();
        let include_label = include_label.clone();
        let render_size = render_size.clone();
        Callback::from(move |req: crate::render_dispatcher::RenderRequest| {
            let Some(store) = canvas_store.as_ref() else {
                return;
            };
            let Some(dispatcher) = dispatcher.as_ref() else {
                return;
            };
            let doc_for_render = crate::render_orchestrator::apply_activations_and_visibility(&(*store.doc), &(*store.metas), &(*activations), &(*muted));
            let payload = crate::render_orchestrator::assemble_payload(doc_for_render, *render_size, *include_label);
            dispatcher.dispatch(req, payload);
        })
    };
    let render_trigger = dispatch_render.clone();
    // orchestrator_service already declared above; reuse here for clarity in subsequent sections.
    // Keep r_scale_px and orchestrator size in sync when scale preset changes
    {
        let r_scale_px = r_scale_px.clone();
        let render_size = render_size.clone();
        let orchestrator_service = orchestrator_service.clone();
        let width_px_state = width_px_state.clone();
        let height_px_state = height_px_state.clone();
        let scale_px_state = scale_px_state.clone();
        let render_dispatcher = render_dispatcher.clone();
        let canvas_store = canvas_store.clone();
        let activations = activations.clone();
        let muted = muted.clone();
        let include_label = include_label.clone();
        let restore_status_val = restore_status;
        use_effect_with(((*width_px_state, *height_px_state), restore_status_val), move |((w, h), status): &((u32, u32), RestoreStatus)| {
            let cleanup = || ();
            if matches!(status, RestoreStatus::Pending) {
                return cleanup;
            }
            let min_dim = (*w).min(*h);
            let max_dim = (*w).max(*h);
            if *scale_px_state != max_dim {
                scale_px_state.set(max_dim);
            }
            let rs = render_size_from_px(max_dim);
            if *render_size != rs {
                render_size.set(rs);
            }
            crate::log(&format!("SplitLayout: size selection {}x{} -> {:?} (scale {:.2})", *w, *h, rs, max_dim as f64));
            if let Some(svc) = orchestrator_service.as_ref() {
                svc.set_size(rs);
            }
            crate::persistence::set_u32(crate::persistence::keys::DEFAULT_RENDER_PX, max_dim);
            if let (Some(dispatcher), Some(store)) = (render_dispatcher.as_ref(), canvas_store.as_ref()) {
                let doc_for_render = crate::render_orchestrator::apply_activations_and_visibility(&(*store.doc), &(*store.metas), &(*activations), &(*muted));
                let payload = crate::render_orchestrator::assemble_payload(doc_for_render, rs, *include_label);
                dispatcher.dispatch(crate::render_dispatcher::RenderRequest::auto(crate::render_dispatcher::RenderCause::SizeChanged), payload);
            }
            cleanup
        });
    }
    // Keep document args and orchestrator radius in sync when radial scale changes, and trigger render.
    {
        let canvas_store = canvas_store.clone();
        let r_scale_px = r_scale_px.clone();
        let orchestrator_service = orchestrator_service.clone();
        use_effect_with(*r_scale_px, move |scale: &f64| {
            if let Some(store) = canvas_store.as_ref() {
                let mut doc = (*store.doc).clone();
                for entry in doc.entries.iter_mut() {
                    entry.args.r_scale_px = *scale;
                }
                store.doc.set(doc);
            }
            if let Some(svc) = orchestrator_service.as_ref() {
                svc.set_radius_params(0.0, *scale);
            }
            // carate::log(&format!("SplitLayout: r_scale_px applied -> {:.2}", scale));
            || ()
        });
    }
    // Trigger render when the canvas document or layer metadata (traces/shading) change.
    let composition_debounce = use_mut_ref(|| None::<Timeout>);
    let composition_last_dispatched = use_mut_ref(|| None::<((String, String, bool), RestoreStatus)>);
    let composition_deps = if let Some(store) = canvas_store.as_ref() {
        let doc_serialized = serde_json::to_string(&(*store.doc)).unwrap_or_default();
        let metas_serialized = serde_json::to_string(&(*store.metas)).unwrap_or_default();
        (doc_serialized, metas_serialized, *include_label)
    } else {
        (String::new(), String::new(), *include_label)
    };
    let restore_status_val = restore_status;
    if composition_last_dispatched.borrow().is_none() {
        composition_last_dispatched.borrow_mut().replace((composition_deps.clone(), restore_status_val));
    }
    {
        let dispatch_render_cb = dispatch_render.clone();
        let composition_debounce = composition_debounce.clone();
        let composition_last_dispatched = composition_last_dispatched.clone();
        let restore_status_val = restore_status;
        use_effect_with((composition_deps, restore_status_val), move |(deps, status): &((String, String, bool), RestoreStatus)| {
            let status_copy = *status;
            let cleanup = move || {
                let _ = status_copy;
            };
            if let Some(t) = composition_debounce.borrow_mut().take() {
                t.cancel();
            }

            if matches!(status, RestoreStatus::Pending) {
                return cleanup;
            }

            let deps_cloned = (deps.clone(), *status);
            let already_sent = composition_last_dispatched.borrow().as_ref().map_or(false, |prev| prev == &deps_cloned);
            if already_sent {
                return cleanup;
            }

            let dispatch_render_inner = dispatch_render_cb.clone();
            let composition_last_dispatched_inner = composition_last_dispatched.clone();
            *composition_debounce.borrow_mut() = Some(Timeout::new(250, move || {
                composition_last_dispatched_inner.borrow_mut().replace(deps_cloned.clone());
                crate::log("SplitLayout: composition changed -> render trigger (debounced)");
                dispatch_render_inner.emit(crate::render_dispatcher::RenderRequest::auto(crate::render_dispatcher::RenderCause::CompositionChanged));
            }));

            cleanup
        });
    }
    // Trigger render when activations change (content hash diff). Relies on orchestrator debounce.
    {
        let activations = activations.clone();
        let dispatch_render_cb = dispatch_render.clone();
        let prev_hash = use_mut_ref(|| 0_u64);
        let restore_status_val = restore_status;
        use_effect_with(((*activations).clone(), restore_status_val), move |(acts, status): &(Vec<f32>, RestoreStatus)| {
            let cleanup = || ();
            if matches!(status, RestoreStatus::Pending) {
                return cleanup;
            }
            use std::hash::{Hash, Hasher};
            struct F32Bits<'a>(&'a [f32]);
            impl<'a> Hash for F32Bits<'a> {
                fn hash<H: Hasher>(&self, state: &mut H) {
                    for v in self.0 {
                        state.write_u32(v.to_bits());
                    }
                }
            }
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            F32Bits(acts.as_slice()).hash(&mut hasher);
            let h = hasher.finish();
            if h != *prev_hash.borrow() {
                *prev_hash.borrow_mut() = h;
                crate::log("SplitLayout: activations changed -> render trigger");
                dispatch_render_cb.emit(crate::render_dispatcher::RenderRequest::auto(crate::render_dispatcher::RenderCause::ActivationsChanged));
            }
            cleanup
        });
    }
    // Trigger render when muted state changes (content hash diff).
    {
        let muted = muted.clone();
        let dispatch_render_cb = dispatch_render.clone();
        let prev_hash = use_mut_ref(|| 0_u64);
        let restore_status_val = restore_status;
        use_effect_with(((*muted).clone(), restore_status_val), move |(m, status): &(Vec<bool>, RestoreStatus)| {
            let cleanup = || ();
            if matches!(status, RestoreStatus::Pending) {
                return cleanup;
            }
            use std::hash::{Hash, Hasher};
            struct BoolBits<'a>(&'a [bool]);
            impl<'a> Hash for BoolBits<'a> {
                fn hash<H: Hasher>(&self, state: &mut H) {
                    for v in self.0 {
                        state.write_u8(*v as u8);
                    }
                }
            }
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            BoolBits(m.as_slice()).hash(&mut hasher);
            let h = hasher.finish();
            if h != *prev_hash.borrow() {
                *prev_hash.borrow_mut() = h;
                crate::log("SplitLayout: muted changed -> render trigger");
                dispatch_render_cb.emit(crate::render_dispatcher::RenderRequest::auto(crate::render_dispatcher::RenderCause::MutedChanged));
            }
            cleanup
        });
    }
    // Seeding logic moved to AppProvider; SplitLayout no longer seeds independently.
    let on_sel = {
        let page = page.clone();
        let dispatch_render = dispatch_render.clone();
        Callback::from(move |kind: PageKind| {
            if matches!(kind, PageKind::Export) {
                dispatch_render.emit(crate::render_dispatcher::RenderRequest::auto(crate::render_dispatcher::RenderCause::ExportTab));
            }
            page.set(kind)
        })
    };
    // Grid change callback triggers a settings-changed render (debounced by orchestrator)
    let on_grid_change = {
        let dispatch_render = dispatch_render.clone();
        use_callback((), move |_: (), _| {
            dispatch_render.emit(crate::render_dispatcher::RenderRequest::auto(crate::render_dispatcher::RenderCause::CompositionChanged));
        })
    };
    // Download callbacks (mouse and unit) for reuse
    let toast_api = use_context::<crate::components::toast::ToastApi>();
    let svc_for_download = crate::render_orchestrator::use_render_orchestrator();
    let on_download_mouse: Callback<web_sys::MouseEvent> = {
        let preset = preset.clone();
        let toast_api = toast_api.clone();
        let svc_for_download = svc_for_download.clone();
        let width_px_state = width_px_state.clone();
        let height_px_state = height_px_state.clone();
        Callback::from(move |_evt: web_sys::MouseEvent| {
            let Some(url) = svc_for_download.as_ref().and_then(|s| s.snapshot().object_url.clone()) else {
                if let Some(api) = toast_api.as_ref() {
                    api.add.emit(crate::components::toast::ToastRequest {
                        message: "No image to download yet".into(),
                        action_label: None,
                        on_action: None,
                        kind: Some(crate::components::toast::ToastKind::Info),
                        duration_ms: None,
                    });
                }
                return;
            };
            let render_px = (*width_px_state).min(*height_px_state);
            let include_label = crate::persistence::get_bool(crate::persistence::keys::EXPORT_INCLUDE_LABEL, true);
            let pattern = crate::persistence::get_string(crate::persistence::keys::EXPORT_FILENAME_PATTERN, "{label?}--{hash8}.png");
            let embed_meta = crate::persistence::get_bool(crate::persistence::keys::EXPORT_EMBED_METADATA, false);
            let dpi_val = crate::persistence::get_u32(crate::persistence::keys::EXPORT_DPI, 0);
            let p = (*preset).clone();
            let hash_hex = crate::export::compute_export_hash_hex(&p, render_px, include_label);
            let inputs = crate::export::ExportInputs { preset: &p, include_label, size_px: render_px, hash_hex };
            let fname = crate::export::resolve_filename(&pattern, &inputs);
            let opts = crate::export::ExportOptions { embed_metadata: embed_meta, dpi: if dpi_val == 0 { None } else { Some(dpi_val) } };
            let (pairs, phys) = crate::export::build_export_metadata(&inputs, &opts);
            if embed_meta || phys.is_some() {
                if let Some(api) = toast_api.as_ref() {
                    let note = if embed_meta && phys.is_some() {
                        "Metadata and DPI hint requested; not embedded in this build."
                    } else if embed_meta {
                        "Metadata requested; not embedded in this build."
                    } else {
                        "DPI hint requested; not embedded in this build."
                    };
                    api.add.emit(crate::components::toast::ToastRequest {
                        message: note.into(),
                        action_label: None,
                        on_action: None,
                        kind: Some(crate::components::toast::ToastKind::Info),
                        duration_ms: None,
                    });
                }
                let _ = pairs;
                let _ = phys;
            }
            if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                if let Ok(el) = doc.create_element("a") {
                    if let Ok(a) = el.dyn_into::<web_sys::HtmlAnchorElement>() {
                        a.set_href(&url);
                        a.set_download(&fname);
                        let _ = a.click();
                    }
                }
            }
        })
    };
    let on_download_unit: Callback<()> = {
        let preset = preset.clone();
        let toast_api = toast_api.clone();
        let svc_for_download = svc_for_download.clone();
        let width_px_state = width_px_state.clone();
        let height_px_state = height_px_state.clone();
        Callback::from(move |_unit: ()| {
            let Some(url) = svc_for_download.as_ref().and_then(|s| s.snapshot().object_url.clone()) else {
                if let Some(api) = toast_api.as_ref() {
                    api.add.emit(crate::components::toast::ToastRequest {
                        message: "No image to download yet".into(),
                        action_label: None,
                        on_action: None,
                        kind: Some(crate::components::toast::ToastKind::Info),
                        duration_ms: None,
                    });
                }
                return;
            };
            let render_px = (*width_px_state).min(*height_px_state);
            let include_label = crate::persistence::get_bool(crate::persistence::keys::EXPORT_INCLUDE_LABEL, true);
            let pattern = crate::persistence::get_string(crate::persistence::keys::EXPORT_FILENAME_PATTERN, "{label?}--{hash8}.png");
            let p = (*preset).clone();
            let hash_hex = crate::export::compute_export_hash_hex(&p, render_px, include_label);
            let inputs = crate::export::ExportInputs { preset: &p, include_label, size_px: render_px, hash_hex };
            let fname = crate::export::resolve_filename(&pattern, &inputs);
            if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                if let Ok(el) = doc.create_element("a") {
                    if let Ok(a) = el.dyn_into::<web_sys::HtmlAnchorElement>() {
                        a.set_href(&url);
                        a.set_download(&fname);
                        let _ = a.click();
                    }
                }
            }
        })
    };
    // Top-of-sidebar download button (no toast integration) — guarded by 500ms delay and single-download state.
    let on_download_top: Callback<web_sys::MouseEvent> = {
        let svc_for_download = svc_for_download.clone();
        let download_in_progress = download_in_progress.clone();
        Callback::from(move |_evt: web_sys::MouseEvent| {
            if *download_in_progress {
                return;
            }
            let Some(url) = svc_for_download.as_ref().and_then(|s| s.snapshot().object_url.clone()) else {
                return;
            };
            download_in_progress.set(true);
            let url_for_timer = url.clone();
            let download_in_progress_timer = download_in_progress.clone();
            // Delay at least 500 ms before triggering download
            Timeout::new(500, move || {
                if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                    if let Ok(el) = doc.create_element("a") {
                        if let Ok(a) = el.dyn_into::<web_sys::HtmlAnchorElement>() {
                            a.set_href(&url_for_timer);
                            let iso = js_sys::Date::new_0().to_iso_string().as_string().unwrap_or_else(|| "now".to_string());
                            let safe = iso.replace(":", "-");
                            let fname = format!("cfix_pf_synth_image_{}.png", safe);
                            a.set_download(&fname);
                            let _ = a.click();
                        }
                    }
                }
                download_in_progress_timer.set(false);
            })
            .forget();
        })
    };
    let on_download_json: Callback<web_sys::MouseEvent> = {
        let toast_api = toast_api.clone();
        let canvas_store = canvas_store.clone();
        let preset = preset.clone();
        Callback::from(move |_evt: web_sys::MouseEvent| {
            let Some(store) = canvas_store.as_ref() else {
                if let Some(api) = toast_api.as_ref() {
                    api.add.emit(crate::components::toast::ToastRequest {
                        message: "Canvas not available".into(),
                        action_label: None,
                        on_action: None,
                        kind: Some(crate::components::toast::ToastKind::Error),
                        duration_ms: None,
                    });
                }
                return;
            };
            let doc_snapshot = (*store.doc).clone();
            let json = match serde_json::to_string_pretty(&doc_snapshot) {
                Ok(s) => s,
                Err(err) => {
                    if let Some(api) = toast_api.as_ref() {
                        api.add.emit(crate::components::toast::ToastRequest {
                            message: format!("Failed to serialize canvas: {}", err),
                            action_label: None,
                            on_action: None,
                            kind: Some(crate::components::toast::ToastKind::Error),
                            duration_ms: None,
                        });
                    }
                    return;
                }
            };
            let seq = js_sys::Array::of1(&wasm_bindgen::JsValue::from_str(&json));
            let seq_val: wasm_bindgen::JsValue = seq.into();
            let mut bag = web_sys::BlobPropertyBag::new();
            bag.set_type("application/json");
            let blob = match web_sys::Blob::new_with_str_sequence_and_options(&seq_val, &bag) {
                Ok(b) => b,
                Err(err) => {
                    if let Some(api) = toast_api.as_ref() {
                        api.add.emit(crate::components::toast::ToastRequest {
                            message: format!("Failed to build JSON blob: {:?}", err),
                            action_label: None,
                            on_action: None,
                            kind: Some(crate::components::toast::ToastKind::Error),
                            duration_ms: None,
                        });
                    }
                    return;
                }
            };
            let url = match web_sys::Url::create_object_url_with_blob(&blob) {
                Ok(u) => u,
                Err(err) => {
                    if let Some(api) = toast_api.as_ref() {
                        api.add.emit(crate::components::toast::ToastRequest {
                            message: format!("Failed to create download URL: {:?}", err),
                            action_label: None,
                            on_action: None,
                            kind: Some(crate::components::toast::ToastKind::Error),
                            duration_ms: None,
                        });
                    }
                    return;
                }
            };
            let label = preset.label.clone().unwrap_or_else(|| "untitled".to_string());
            let fname = {
                let mut sanitized = String::with_capacity(label.len());
                let mut prev_dash = false;
                for ch in label.chars() {
                    let ok = ch.is_alphanumeric() || matches!(ch, '-' | '_' | ' ');
                    let mapped = if ok { ch } else { '-' };
                    let is_dash = matches!(mapped, '-' | '_' | ' ');
                    if is_dash {
                        if !prev_dash {
                            sanitized.push('-');
                        }
                        prev_dash = true;
                    } else {
                        sanitized.push(mapped);
                        prev_dash = false;
                    }
                    if sanitized.len() > 80 {
                        break;
                    }
                }
                let trimmed = sanitized.trim_matches('-');
                if trimmed.is_empty() {
                    "canvas".to_string()
                } else {
                    trimmed.to_string()
                }
            };
            if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                if let Ok(el) = doc.create_element("a") {
                    if let Ok(a) = el.dyn_into::<web_sys::HtmlAnchorElement>() {
                        a.set_href(&url);
                        a.set_download(&format!("{}--canvas.json", fname));
                        let _ = a.click();
                    }
                }
            }
            let _ = web_sys::Url::revoke_object_url(&url);
        })
    };

    // Shared setter for evolution/yarn that also syncs the CanvasDocument before triggering render.
    let set_pair = {
        let preset = preset.clone();
        let render_trigger = render_trigger.clone();
        let toast_api = toast_api.clone();
        let canvas_store = canvas_store.clone();
        crate::components::growth_updater::make_set_pair_with_hook(
            preset,
            render_trigger,
            toast_api,
            Some(Callback::from(move |(which, new_a, new_b): (&'static str, f32, f32)| {
                if let Some(store) = canvas_store.as_ref() {
                    let mut doc = (*store.doc).clone();
                    for entry in doc.entries.iter_mut() {
                        if which == "yarn" {
                            entry.args.y_alpha = new_a as f64;
                            entry.args.y_beta = new_b as f64;
                        } else {
                            entry.args.e_alpha = new_a as f64;
                            entry.args.e_beta = new_b as f64;
                        }
                    }
                    store.doc.set(doc);
                }
            })),
        )
    };
    // crate::log("SplitLayout: before left_content match");

    let left_content = match *page {
        PageKind::Settings => html! {
            <div data-testid="panel-settings" class="stack-col">
                <crate::components::presets_panel::PresetsPanel preset={preset.clone()} />
                <crate::components::settings_panel::SettingsPanel />
            </div>
        },
        PageKind::Creator => {
            // crate::log("SplitLayout: building Creator left_content (authoring stack)");
            html! {
                <div data-testid="panel-creator" class="stack-col">
                    <crate::components::layer_list::LayerList />
                    <div class="rail-card rail-card--stack" role="region" aria-label="Synthesizer Controls" data-testid="panel-active-layer">
                        <div class="rail-header">
                            <div class="rail-title">{"Synthesizer Controls"}</div>
                            <div class="canvas-shape-toggle" role="group" aria-label="Canvas shape">
                                <button class="icon-btn" aria-label="Square canvas" onclick={Callback::from({ let is_rounded = is_rounded.clone(); move |_| is_rounded.set(false) })}>{"□"}</button>
                                <button class="icon-btn" aria-label="Round canvas" onclick={Callback::from({ let is_rounded = is_rounded.clone(); move |_| is_rounded.set(true) })}>{"◯"}</button>
                            </div>
                            <div class="canvas-bg-toggle" role="group" aria-label="Canvas background" data-testid="canvas-bg-toggle">
                                <button class="icon-btn" aria-label="Light canvas" onclick={Callback::from({ let canvas_bg_dark = canvas_bg_dark.clone(); move |_| canvas_bg_dark.set(false) })}>{"☀"}</button>
                                <button class="icon-btn" aria-label="Dark canvas" onclick={Callback::from({ let canvas_bg_dark = canvas_bg_dark.clone(); move |_| canvas_bg_dark.set(true) })}>{"☾"}</button>
                            </div>
                            <div class="controls-group" role="group" aria-label="Image size">
                                <label class="label" for="creator-image-size-select">{"Image size"}</label>
                                <select id="creator-image-size-select" class="input input--select" aria-label="Image size" data-testid="image-size-select"
                                    onchange={
                                        Callback::from({
                                            let orientation_state = orientation_state.clone();
                                            let aspect_value_state = aspect_value_state.clone();
                                            let width_px_state = width_px_state.clone();
                                            let height_px_state = height_px_state.clone();
                                            move |e: Event| {
                                                if let Some(sel) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                                                    if let Ok(px) = sel.value().parse::<u32>() {
                                                        let ratio_val = (*aspect_value_state).clone();
                                                        let (rw, rh) = if ratio_val == "golden_tall" {
                                                            (1000.0, 1618.0)
                                                        } else if ratio_val == "golden_wide" {
                                                            (1618.0, 1000.0)
                                                        } else if ratio_val.contains(":") {
                                                            let parts: Vec<&str> = ratio_val.split(':').collect();
                                                            if parts.len() == 2 {
                                                                match (parts[0].parse::<f64>(), parts[1].parse::<f64>()) {
                                                                    (Ok(a), Ok(b)) if b != 0.0 => (a, b),
                                                                    _ => (1.0, 1.0),
                                                                }
                                                            } else {
                                                                (1.0, 1.0)
                                                            }
                                                        } else {
                                                            (1.0, 1.0)
                                                        };
                                                        let ori = *orientation_state;
                                                        let (w, h) = match ori {
                                                            crate::components::canvas_settings_section::Orientation::Square => (px, px),
                                                            crate::components::canvas_settings_section::Orientation::Portrait => {
                                                                let h = px;
                                                                let w = ((h as f64) * (rw / rh)).round() as u32;
                                                                (w, h)
                                                            }
                                                            crate::components::canvas_settings_section::Orientation::Landscape => {
                                                                let w = px;
                                                                let h = ((w as f64) * (rh / rw)).round() as u32;
                                                                (w, h)
                                                            }
                                                        };
                                                        let w = w.clamp(crate::scale_validation::SCALE_MIN, crate::scale_validation::SCALE_MAX);
                                                        let h = h.clamp(crate::scale_validation::SCALE_MIN, crate::scale_validation::SCALE_MAX);
                                                        width_px_state.set(w);
                                                        height_px_state.set(h);
                                                    }
                                                }
                                            }
                                        })
                                    }>
                                    { for PRESETS.iter().map(|px| html!{ <option value={px.to_string()} selected={*px == *scale_px_state}>{ format!("{} px", px) }</option> }) }
                                </select>
                            </div>
                            <button class="btn" data-testid="download-button-top" aria-label="Download" onclick={on_download_top.clone()} disabled={*download_in_progress || canvas_loading || svc_for_download.as_ref().and_then(|s| s.snapshot().object_url.clone()).is_none()}> {"Download"} </button>
                        </div>
                        <crate::components::pf_synth_controls_panel::PfSynthControlsPanel
                            preset={preset.clone()}
                            render_trigger={render_trigger.clone()}
                            set_pair={set_pair.clone()}
                            scale_px_state={scale_px_state.clone()}
                            width_px_state={width_px_state.clone()}
                            height_px_state={height_px_state.clone()}
                            r_scale_px={r_scale_px.clone()}
                            checkerboard={checkerboard.clone()}
                            c_state={c_state.clone()}
                            grid_resolution={grid_resolution.clone()}
                            activations={activations.clone()}
                            activations_edit={activations_edit.clone()}
                            muted={muted.clone()}
                            on_grid_change={on_grid_change.clone()}
                            label_handle={label_handle.clone()}
                            on_label_commit={Callback::from({
                                let preset = preset.clone();
                                let label_handle_commit = label_handle.clone();
                                move |opt: Option<String>| {
                                    let mut np = (*preset).clone();
                                    np.label = opt.clone();
                                    preset.set(np);
                                    label_handle_commit.set(opt);
                                }
                            })}
                            show_canvas_and_render_size={false}
                            embedded={true}
                        />
                        <crate::components::layer_inspector::LayerInspector embedded={true} />
                    </div>
                </div>
            }
        }
        PageKind::Export => {
            // crate::log("SplitLayout: building Export left_content (render/export stack)");
            // Precompute snapshot and flags for cluster outside html! macro to avoid nested macro complexity.
            let snapshot = orchestrator_snapshot.clone();
            let loading = snapshot.as_ref().map(|s| s.loading).unwrap_or(false);
            let last_url = snapshot.as_ref().and_then(|s| s.object_url.clone());
            let error_message = snapshot.as_ref().and_then(|s| s.error_message.clone());
            let can_manual = matches!(crate::persistence::get_render_trigger_policy(), crate::persistence::RenderTriggerPolicy::Manual);
            let on_render_now = dispatch_render.clone();
            let on_download_btn = on_download_mouse.clone();
            html! {
                <div data-testid="panel-export" class="stack-col">
                    <crate::components::canvas_settings_section::CanvasSettingsSection
                        width_px={width_px_state.clone()}
                        height_px={height_px_state.clone()}
                        orientation={orientation_state.clone()}
                        aspect_value={aspect_value_state.clone()}
                        ratio_locked={ratio_locked_state.clone()}
                        checkerboard={checkerboard.clone()}
                        render_trigger={render_trigger.clone()}
                    />
                    <crate::components::render_export_cluster::RenderExportCluster
                        loading={loading}
                        last_object_url={last_url}
                        error_message={error_message}
                        width_px={*width_px_state}
                        height_px={*height_px_state}
                        can_manual_render={can_manual}
                        on_render_now={on_render_now}
                        on_download_png={on_download_btn}
                        on_download_json={on_download_json.clone()}
                    />
                </div>
            }
        }
    };

    // crate::log("SplitLayout: after left_content match");
    let app_settings = use_context::<crate::settings::AppSettingsContext>();
    // Recent-in-canvas feature removed; always treat layout as current-only.
    let recent_enabled = false;
    let history_k = app_settings.as_ref().map(|c| c.settings.history_k).unwrap_or(8).clamp(2, 64);
    let _max_history = app_settings.as_ref().map(|c| c.settings.max_history).unwrap_or(32).clamp(history_k, 256);

    // Selection state (global ring uses u64 ids)
    let selected_id = use_state(|| None::<u64>);

    // Keyboard shortcuts Alt+[ (previous) / Alt+] (next) for snapshot navigation.
    {
        let selected_id = selected_id.clone();
        let history_k_local = history_k;
        use_effect(move || {
            if let Some(win) = web_sys::window() {
                let key_closure = wasm_bindgen::closure::Closure::wrap(Box::new(move |evt: web_sys::KeyboardEvent| {
                    if !evt.alt_key() {
                        return;
                    }
                    let key = evt.key();
                    if key != "[" && key != "]" {
                        return;
                    }
                    // Ignore when focused in input/textarea/contenteditable
                    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                        if let Some(active) = doc.active_element() {
                            let tn = active.tag_name().to_lowercase();
                            let is_editable = tn == "input" || tn == "textarea" || active.get_attribute("contenteditable").is_some();
                            if is_editable {
                                return;
                            }
                        }
                    }
                    // Compute visible ordered items (oldest→newest) similar to items_vec logic
                    let mut vis = crate::history_ring::get_visible_owned(history_k_local);
                    vis.reverse(); // oldest→newest
                    if vis.is_empty() {
                        return;
                    }
                    // Active index: if none, treat newest (last) as active for navigation
                    let current_id_opt = *selected_id;
                    let mut idx = if let Some(cid) = current_id_opt { vis.iter().position(|e| e.id == cid).unwrap_or(vis.len() - 1) } else { vis.len() - 1 };
                    let dir = if key == "[" { -1 } else { 1 };
                    let new_idx = crate::history_helpers::next_index(idx, dir, vis.len());
                    if new_idx != idx {
                        selected_id.set(Some(vis[new_idx].id));
                        evt.prevent_default();
                    }
                }) as Box<dyn FnMut(web_sys::KeyboardEvent)>);
                win.add_event_listener_with_callback("keydown", key_closure.as_ref().unchecked_ref()).ok();
                // NOTE: We intentionally leak the closure (forget) so we cannot remove the listener; acceptable for session lifetime.
                key_closure.forget();
            }
            || ()
        });
    }

    // Derive current and previous (newest/previous)
    // Derive current and previous from ring: newest is entries.last()
    let ring_visible = crate::history_ring::get_visible_owned(history_k);
    // ring_visible is newest→older; current is first, previous is second
    let current_snapshot = ring_visible.first().cloned();
    let previous_snapshot = if ring_visible.len() >= 2 { ring_visible.get(1).cloned() } else { None };

    // One-shot success toast when a new render snapshot becomes current
    {
        let toast_api = use_context::<crate::components::toast::ToastApi>();
        let current_id = current_snapshot.as_ref().map(|e| e.id).unwrap_or(0);
        let last_announced = use_mut_ref(|| 0_u64);
        use_effect_with(current_id, move |id: &u64| {
            if *id != 0 && *id != *last_announced.borrow() {
                *last_announced.borrow_mut() = *id;
                if let Some(api) = toast_api.as_ref() {
                    // api.add.emit(crate::components::toast::ToastRequest {
                    //     message: "Render complete".into(),
                    //     action_label: None,
                    //     on_action: None,
                    //     kind: Some(crate::components::toast::ToastKind::Success),
                    //     duration_ms: None,
                    // });
                }
            }
        });
    }
    // Loading toast lifecycle: announce when orchestrator enters loading state, then success toast (above) supersedes.
    {
        let toast_api = use_context::<crate::components::toast::ToastApi>();
        let orchestrator_service = orchestrator_service.clone();
        let was_loading = use_mut_ref(|| false);
        let loading_flag = orchestrator_service.as_ref().map(|s| s.snapshot().loading).unwrap_or(false);
        use_effect_with(loading_flag, move |is_loading: &bool| {
            if *is_loading && !*was_loading.borrow() {
                *was_loading.borrow_mut() = true;
                if let Some(api) = toast_api.as_ref() {
                    api.add.emit(crate::components::toast::ToastRequest {
                        message: "Rendering...".into(),
                        action_label: None,
                        on_action: None,
                        kind: Some(crate::components::toast::ToastKind::Info),
                        duration_ms: Some(2000),
                    });
                }
            } else if !*is_loading && *was_loading.borrow() {
                *was_loading.borrow_mut() = false;
                // Success toast handled in snapshot effect; no action here.
            }
            || ()
        });
    }

    // Selection-aware preview: when a thumbnail is selected, preview that entry as current
    // and show its immediate older neighbor as previous (if any).
    // Visible window uses K, enforcing K-1 when recent is shown. We slice from the newest end.
    // Build items_vec (oldest→newest) from ring-visible via pure helper for determinism & test coverage.
    let items_res = crate::history_items::build_items_vec(ring_visible.clone(), history_k);
    let mut items_vec = items_res.items_vec.clone();
    let selected_entry: Option<crate::history_ring::Entry> = (*selected_id).and_then(|sid| items_vec.iter().find(|e| e.id == sid).cloned());
    let selected_prev: Option<crate::history_ring::Entry> = if let Some(sel) = selected_entry.as_ref() {
        if let Some(pos) = items_vec.iter().position(|e| e.id == sel.id) {
            if pos >= 1 {
                Some(items_vec[pos - 1].clone())
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };
    let preview_current = selected_entry.clone().or(current_snapshot.clone());
    let preview_previous = selected_prev.or(previous_snapshot.clone());

    // Snapshot creation (Save) – uses current preset parameters and a synthetic hash placeholder; URL captured from the most recent render object URL.
    let on_snapshot = {
        let preset = preset.clone();
        Callback::from(move |_: ()| {
            let _p = (*preset).clone();
            // TODO: Integrate explicit Save to push a tagged entry into the ring (requires params integration into ring entries).
        })
    };

    // Restore previous snapshot parameters (Export mode). Non-destructive: does not create new snapshot until user presses Save.
    // Restore previous: for ring-only entries we lack params; keep existing behavior when previous comes from SnapshotBuffer path (future integration can enrich ring entries with params).
    let on_restore_previous: Callback<web_sys::MouseEvent> = {
        let preset = preset.clone();
        Callback::from(move |_evt: web_sys::MouseEvent| {
            let _ = &preset; // no-op for now
        })
    };
    // View state for the primary canvas pane (intrinsic sizing)
    let canvas_ref = use_node_ref();
    let content_width = (*width_px_state).max(1) as f64;
    let content_height = (*height_px_state).max(1) as f64;
    let view_box = use_state(|| crate::view::ViewBox::new(content_width, content_height));
    let view_state = use_state(|| crate::view::ViewState::new(content_width * 0.5, content_height * 0.5, 1.0));
    let view_cfg = use_state(crate::view::ViewConfig::from_persistence);

    // Clamp or refit when the intrinsic render size changes.
    {
        let view_state = view_state.clone();
        let view_box = view_box.clone();
        let view_cfg = view_cfg.clone();
        let width_px_state = width_px_state.clone();
        let height_px_state = height_px_state.clone();
        use_effect_with((*width_px_state, *height_px_state), move |(w, h): &(u32, u32)| {
            let cw = (*w).max(1) as f64;
            let ch = (*h).max(1) as f64;
            let vb = *view_box;
            let mut s = *view_state;
            if view_cfg.fit_mode {
                let fit = crate::view::fit(vb, cw, ch, 0.0);
                s = crate::view::ViewState { center_x: fit.center_x, center_y: fit.center_y, zoom: fit.zoom };
            } else {
                s = crate::view::clamp(s, MIN_ZOOM, MAX_ZOOM, cw, ch);
            }
            view_state.set(s);
            || ()
        });
    }

    // Measure canvas on mount and on window resize (minimal: measure once on mount)
    {
        let view_box = view_box.clone();
        let canvas_ref = canvas_ref.clone();
        use_effect_with((), move |_| {
            // crate::log("SplitLayout: canvas measure effect");
            if let Some(el) = canvas_ref.cast::<web_sys::HtmlElement>() {
                let w = el.client_width() as f64;
                let h = el.client_height() as f64;
                if w > 0.0 && h > 0.0 {
                    view_box.set(crate::view::ViewBox::new(w, h));
                }
            }
            || ()
        });
    }

    // Canvas attribute updater removed — `PrimaryCanvasRow` is canonical source for data-* attributes.

    // Wheel handler (Ctrl+wheel smoothing)
    let _onwheel = {
        let view_state = view_state.clone();
        let view_box = view_box.clone();
        Callback::from(move |e: WheelEvent| {
            if !e.ctrl_key() {
                return;
            }
            e.prevent_default();
            let vb = *view_box;
            let s = *view_state;
            let factor = crate::view::wheel_smoothing_factor(e.delta_y());
            // Compute precise anchor using element bounding rect; fallback to center if unavailable.
            let (ax, ay) = if let Some(target) = e.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
                let rect = target.get_bounding_client_rect();
                let x = e.client_x() as f64 - rect.x();
                let y = e.client_y() as f64 - rect.y();
                (x.max(0.0).min(vb.width), y.max(0.0).min(vb.height))
            } else {
                (vb.width * 0.5, vb.height * 0.5)
            };
            let next = crate::view::apply_zoom(vb, s, s.zoom * factor, ax, ay, MIN_ZOOM, MAX_ZOOM, content_width, content_height);
            view_state.set(next);
        })
    };

    // Key handler: 0 toggles fit
    let _onkeydown = {
        let view_state = view_state.clone();
        let view_box = view_box.clone();
        let view_cfg = view_cfg.clone();
        Callback::from(move |e: KeyboardEvent| {
            let key = e.key();
            let mut cfg = (*view_cfg).clone();
            let mut s = *view_state;
            match key.as_str() {
                "Escape" => {
                    // Local canvas handler now defers to global shortcut parse; no-op here.
                    return;
                }
                "0" => {
                    if cfg.fit_mode {
                        cfg.fit_mode = false;
                        let target = cfg.pre_fit_zoom.clamp(MIN_ZOOM, MAX_ZOOM);
                        let vb = *view_box;
                        s = crate::view::apply_zoom(vb, s, target, vb.width * 0.5, vb.height * 0.5, MIN_ZOOM, MAX_ZOOM, content_width, content_height);
                    } else {
                        cfg.fit_mode = true;
                        cfg.pre_fit_zoom = s.zoom;
                        let vb = *view_box;
                        let fit_s = crate::view::fit(vb, content_width, content_height, 0.0);
                        s.zoom = fit_s.zoom.clamp(MIN_ZOOM, MAX_ZOOM);
                    }
                    view_cfg.set(cfg);
                    view_state.set(s);
                }
                _ => {}
            }
        })
    };

    // Double-click toggles fit
    let _ondblclick = {
        let view_state = view_state.clone();
        let view_box = view_box.clone();
        let view_cfg = view_cfg.clone();
        Callback::from(move |_e: MouseEvent| {
            let mut cfg = (*view_cfg).clone();
            let mut s = *view_state;
            if cfg.fit_mode {
                cfg.fit_mode = false;
                let target = cfg.pre_fit_zoom.clamp(MIN_ZOOM, MAX_ZOOM);
                let vb = *view_box;
                s = crate::view::apply_zoom(vb, s, target, vb.width * 0.5, vb.height * 0.5, MIN_ZOOM, MAX_ZOOM, content_width, content_height);
            } else {
                cfg.fit_mode = true;
                cfg.pre_fit_zoom = s.zoom;
                let vb = *view_box;
                let fit_s = crate::view::fit(vb, content_width, content_height, 0.0);
                s.zoom = fit_s.zoom.clamp(MIN_ZOOM, MAX_ZOOM);
            }
            view_cfg.set(cfg);
            view_state.set(s);
        })
    };

    // Global shortcuts handler (Alt+1..4 focus; history; render; toggle recent)
    {
        let app_settings = app_settings.clone();
        let selected_id = selected_id.clone();
        let dispatch_render_cb = dispatch_render.clone();
        let on_snapshot_cb = on_snapshot.clone();
        let on_restore_previous_cb = on_restore_previous.clone();
        let page_handle = page.clone();
        let toast_api = use_context::<crate::components::toast::ToastApi>();
        let first_shortcut_seen = use_mut_ref(|| false);
        use_effect_with((), move |_| {
            // crate::log("SplitLayout: install global keydown listener");
            let Some(window) = web_sys::window() else {
                let cleanup: Box<dyn FnOnce()> = Box::new(|| {});
                return cleanup;
            };
            let listener = gloo::events::EventListener::new(&window, "keydown", move |ev| {
                if let Some(ke) = ev.dyn_ref::<web_sys::KeyboardEvent>() {
                    if let Some(sc) = crate::shortcuts::parse_shortcut(ke) {
                        // One-time tip toast
                        if !*first_shortcut_seen.borrow() {
                            *first_shortcut_seen.borrow_mut() = true;
                            if let Some(api) = toast_api.clone() {
                                api.add.emit(crate::components::toast::ToastRequest {
                                    message: "Shortcut active. See Settings tab for list.".into(),
                                    action_label: None,
                                    on_action: None,
                                    kind: Some(crate::components::toast::ToastKind::Info),
                                    duration_ms: None,
                                });
                            }
                        }
                        match sc {
                            crate::shortcuts::Shortcut::ToggleShowRecent => { /* deprecated: no-op */ }
                            crate::shortcuts::Shortcut::HistoryPrev => {
                                ke.prevent_default();
                                // Recompute the current display window (oldest→newest)
                                let mut vis = crate::history_ring::get_visible_owned(history_k);
                                let prev = if vis.len() >= 2 { Some(vis[1].id) } else { None };
                                vis.reverse();
                                // recent-in-canvas removed; no filtering
                                if vis.len() > history_k {
                                    let start = vis.len() - history_k;
                                    vis = vis[start..].to_vec();
                                }
                                let items: Vec<u64> = vis.into_iter().map(|e| e.id).collect();
                                if let Some(sel) = *selected_id {
                                    if let Some(pos) = items.iter().position(|&id| id == sel) {
                                        if pos > 0 {
                                            selected_id.set(Some(items[pos - 1]));
                                        }
                                    }
                                }
                            }
                            crate::shortcuts::Shortcut::HistoryNext => {
                                ke.prevent_default();
                                let mut vis = crate::history_ring::get_visible_owned(history_k);
                                let prev = if vis.len() >= 2 { Some(vis[1].id) } else { None };
                                vis.reverse();
                                // recent-in-canvas removed; no filtering
                                if vis.len() > history_k {
                                    let start = vis.len() - history_k;
                                    vis = vis[start..].to_vec();
                                }
                                let items: Vec<u64> = vis.into_iter().map(|e| e.id).collect();
                                if let Some(sel) = *selected_id {
                                    if let Some(pos) = items.iter().position(|&id| id == sel) {
                                        if pos + 1 < items.len() {
                                            selected_id.set(Some(items[pos + 1]));
                                        }
                                    }
                                }
                            }
                            crate::shortcuts::Shortcut::Region(n) => {
                                let id = match n {
                                    1 => "region-nav",
                                    2 => "region-left",
                                    3 => "region-canvas",
                                    4 => "region-history",
                                    _ => "",
                                };
                                if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                                    if let Some(el) = doc.get_element_by_id(id) {
                                        let _ = el.dyn_into::<web_sys::HtmlElement>().map(|e| e.focus());
                                    }
                                }
                            }
                            crate::shortcuts::Shortcut::RenderNow => {
                                ke.prevent_default();
                                dispatch_render_cb.emit(crate::render_dispatcher::RenderRequest::explicit(crate::render_dispatcher::RenderCause::ManualButton));
                            }
                            crate::shortcuts::Shortcut::Save => {
                                // Save (only meaningful in Export where the canvas is visible)
                                if matches!(*page_handle, PageKind::Export) {
                                    ke.prevent_default();
                                    on_snapshot_cb.emit(());
                                }
                            }
                            crate::shortcuts::Shortcut::Discard => {
                                if matches!(*page_handle, PageKind::Export) {
                                    ke.prevent_default();
                                    if let Some(win) = web_sys::window() {
                                        if win.confirm_with_message("Discard changes and restore previous?").ok().unwrap_or(false) {
                                            if let Ok(evt) = web_sys::MouseEvent::new("click") {
                                                on_restore_previous_cb.emit(evt);
                                            }
                                        }
                                    }
                                }
                            }
                            crate::shortcuts::Shortcut::ClearSelection => {
                                ke.prevent_default();
                                selected_id.set(None);
                            }
                        }
                    }
                }
            });
            let cleanup: Box<dyn FnOnce()> = Box::new(move || drop(listener));
            cleanup
        });
    }

    // Resize helpers
    let clamp_left = {
        let container_ref = container_ref.clone();
        Callback::from(move |desired: f64| {
            let mut max_allowed = 640.0; // fallback default
            if let Some(el) = container_ref.cast::<web_sys::HtmlElement>() {
                let rect = el.get_bounding_client_rect();
                max_allowed = (rect.width() * MAX_LEFT_FRACTION).max(MIN_LEFT_PX + 1.0);
            }
            desired.max(MIN_LEFT_PX).min(max_allowed)
        })
    };

    let on_toggle_dock = {
        let dock_open = dock_open.clone();
        Callback::from(move |_| dock_open.set(!*dock_open))
    };
    let on_show_dock = {
        let dock_open = dock_open.clone();
        Callback::from(move |_| dock_open.set(true))
    };
    let on_hide_dock = {
        let dock_open = dock_open.clone();
        Callback::from(move |_| dock_open.set(false))
    };

    // Drag-to-resize: install temporary listeners on window during drag
    let dragging = use_mut_ref(|| false);
    let on_gutter_mousedown = {
        let container_ref = container_ref.clone();
        let left_px = left_px.clone();
        let clamp_left_cb = clamp_left.clone();
        let drag_flag = dragging.clone();
        Callback::from(move |e: MouseEvent| {
            e.prevent_default();
            *drag_flag.borrow_mut() = true;
            let container_ref2 = container_ref.clone();
            let left_px2 = left_px.clone();
            let clamp_left_cb2 = clamp_left_cb.clone();
            let drag_flag_move = drag_flag.clone();
            let move_listener = gloo::events::EventListener::new(&web_sys::window().unwrap(), "mousemove", move |ev| {
                if !*drag_flag_move.borrow() {
                    return;
                }
                if let Some(me) = ev.dyn_ref::<web_sys::MouseEvent>() {
                    if let Some(el) = container_ref2.cast::<web_sys::HtmlElement>() {
                        let rect = el.get_bounding_client_rect();
                        let rel_x = (me.client_x() as f64 - rect.x()).max(0.0);
                        let target = clamp_left_cb2.emit(rel_x);
                        left_px2.set(target);
                    }
                }
            });
            let drag_flag_up = drag_flag.clone();
            let up_listener = gloo::events::EventListener::new(&web_sys::window().unwrap(), "mouseup", move |_ev| {
                *drag_flag_up.borrow_mut() = false;
            });
            // Leak listeners until mouseup; gloo cleans up with scope end, which is fine for this short handler lifetime.
            std::mem::forget(move_listener);
            std::mem::forget(up_listener);
        })
    };

    // Keyboard resize on the separator
    let on_gutter_keydown = {
        let left_px = left_px.clone();
        let clamp_left_cb = clamp_left.clone();
        Callback::from(move |e: KeyboardEvent| {
            let step = if e.shift_key() { 24.0 } else { 12.0 };
            match e.key().as_str() {
                "ArrowLeft" => {
                    e.prevent_default();
                    left_px.set(clamp_left_cb.emit((*left_px) - step));
                }
                "ArrowRight" => {
                    e.prevent_default();
                    left_px.set(clamp_left_cb.emit((*left_px) + step));
                }
                "Home" => {
                    e.prevent_default();
                    left_px.set(clamp_left_cb.emit(MIN_LEFT_PX));
                }
                "End" => {
                    e.prevent_default();
                    left_px.set(clamp_left_cb.emit(f64::INFINITY));
                }
                _ => {}
            }
        })
    };

    // Derived layout widths for docked/hidden state
    let left_width = if *dock_open { *left_px as f64 } else { 0.0_f64 };
    let gutter_width = if *dock_open { GUTTER_W } else { 0.0 };

    html! {
        <>
            <div class="splitlayout-root" data-testid="splitlayout-root" role="application" aria-label="Preset Editor Application Shell">
                // Region anchors for Alt+1..4 focus jumps
                <crate::components::region_anchor::RegionAnchor id="region-nav" label="Navigation" />
                <crate::components::region_anchor::RegionAnchor id="region-left" label="Left Panels" />
                <crate::components::region_anchor::RegionAnchor id="region-canvas" label="Canvas Row" />
                <crate::components::region_anchor::RegionAnchor id="region-history" label="History Strip" />
                <div
                    class="splitlayout-body"
                    ref={container_ref.clone()}
                    data-layout-cols={format!("{:.0}px,{},1fr", left_width, gutter_width)}
                    style={format!("--pfse-left-width: {:.0}px; --pfse-gutter-width: {:.0}px;", left_width, gutter_width)}
                >
                <div class={classes!("splitlayout-left", if *dock_open { "dock-open" } else { "dock-closed" })} data-min-left={format!("{:.0}", MIN_LEFT_PX)} role="complementary" aria-label="Side Panels">
                    <div class="splitlayout-left-header toolbar" role="navigation" aria-label="Primary Navigation">
                        <PipNav current={*page} on_change={on_sel} />
                        <button class="splitlayout-hide-btn" aria-label="Hide sidebar" onclick={on_hide_dock.clone()}>{"Hide"}</button>
                    </div>
                    <div class="splitlayout-dock-handle">
                        <span class="text-label">{"Sidebar"}</span>
                        <button class="splitlayout-dock-toggle" aria-expanded={dock_open.to_string()} aria-label={if *dock_open { "Hide sidebar" } else { "Show sidebar" }} onclick={on_toggle_dock.clone()}>{ if *dock_open { "Hide" } else { "Show" } }</button>
                    </div>
                    <div class="splitlayout-left-scroll" role="region" aria-label={match *page { PageKind::Settings => "Settings Panel", PageKind::Creator => "Creator Panel", PageKind::Export => "Export Panel" }}>{left_content}</div>
                </div>
                <div
                    class="splitlayout-gutter"
                    role="separator"
                    aria-orientation="vertical"
                    tabindex={0}
                    aria-label="Resize panels"
                    aria-valuemin={(MIN_LEFT_PX as i32).to_string()}
                    aria-valuemax={(
                        if let Some(el) = container_ref.clone().cast::<web_sys::HtmlElement>() {
                            let rect = el.get_bounding_client_rect();
                            (rect.width() * MAX_LEFT_FRACTION).max(MIN_LEFT_PX + 1.0).round() as i32
                        } else { (MIN_LEFT_PX + 320.0).round() as i32 }
                    ).to_string()}
                    aria-valuenow={((*left_px) as i32).to_string()}
                    onmousedown={on_gutter_mousedown}
                    onkeydown={on_gutter_keydown}
                    data-testid="splitlayout-gutter"
                />
                { if !*dock_open {
                    html! {
                        <button class="splitlayout-show-tab" aria-label="Show sidebar" data-testid="splitlayout-show-tab" onclick={on_show_dock.clone()}>{"Show"}</button>
                    }
                } else { html!{} } }
                <div class={classes!("splitlayout-right", "position-relative")} role="main" aria-label="Workspace Area">

                <div class="splitlayout-right-top" data-testid="workspace-top" role="region" aria-label="Primary Canvas Row">
                </div>

                    { if matches!(*page, PageKind::Export | PageKind::Creator) { html!{
                        <PrimaryCanvasRow current={preview_current.clone().map(|e| SnapshotEntry { id: e.id as u32, hash: e.hash8.clone(), url: e.url.unwrap_or_default(), params: SnapshotParams { activation: pf_synth_shared::Activation::Counts { v: vec![] }, evolution: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 }, yarn: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 }, resolution: std::num::NonZeroU32::new(1).unwrap(), label: None } })}
                            show_recent={recent_enabled}
                            loading={canvas_loading}
                            live_url={live_preview_url.clone()}
                            preview_canvas={live_preview_canvas.clone()}
                            content_width={*width_px_state}
                            content_height={*height_px_state}
                            is_rounded={*is_rounded}
                            bg_dark={*canvas_bg_dark} />
                    } } else { html!{} } }
                </div>


            </div>
        </div>
        </>
    }
}
