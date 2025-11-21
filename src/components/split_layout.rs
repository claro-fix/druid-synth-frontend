use yew::prelude::*;
use crate::components::pip_nav::PipNav;
use crate::components::primary_canvas_row::PrimaryCanvasRow;
use crate::components::history_strip::HistoryStrip;
use crate::snapshots::{SnapshotEntry, SnapshotParams};
use crate::components::easel_runtime_header::EaselRuntimeHeader;
use web_sys::{WheelEvent, KeyboardEvent, MouseEvent};
use wasm_bindgen::JsCast;

const MIN_ZOOM: f64 = 0.25;
const MAX_ZOOM: f64 = 6.0;

#[derive(PartialEq, Clone, Copy)]
pub enum PageKind {
    Gallery,
    Easel,
    Info,
}

#[function_component(SplitLayout)]
pub fn split_layout() -> Html {
    crate::log("SplitLayout: render start");
    // Layout sizing state: left pane width in pixels (not persisted)
    // Task 48: authoritative clamp constants (shared also in ui_constants.rs)
    const MIN_LEFT_PX: f64 = crate::ui_constants::MIN_LEFT_PX; // 304px (A4/A5 spec band)
    const MAX_LEFT_FRACTION: f64 = crate::ui_constants::MAX_LEFT_FRACTION; // 0.5 (50%)
    const GUTTER_W: f64 = 8.0;
    let left_px = use_state(|| 320.0_f64);
    let container_ref = use_node_ref();
    // Default to Easel so users immediately see parameter controls and render panel
    let page = use_state(|| PageKind::Easel);
    // Placeholder preset & trigger handles for header integration until full new-UI state wiring lands.
    let preset = use_state(|| pf_synth_shared::PfSynthPreset {
        label: Some("Untitled".to_string()),
        activation: pf_synth_shared::Activation::Binary { v: vec![false; 8] },
        evolution: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
        yarn: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
        resolution: std::num::NonZeroU32::new(1).unwrap(),
        expected_l_len: 8,
        version: 1,
    });
    // Render parameters and orchestrator wiring
    let include_label = use_state(|| true);
    let domain_mode = use_state(|| crate::core::DomainMode::HalfSdFull);
    // Orchestrator service (must be declared before we derive activation/muted hooks from it)
    let orchestrator_service = crate::render_orchestrator::use_render_orchestrator();
    // Source of truth for activations/muted now comes from OrchestratorService (AppProvider).
    // Hooks must be top-level; declare fallback then replace if service provides handles.
    let fallback_activations = use_state(|| vec![0.0_f32; 8]);
    let fallback_muted = use_state(|| vec![false; 8]);
    let activations = if let Some(svc) = orchestrator_service.as_ref() { svc.activations_handle().unwrap_or(fallback_activations) } else { fallback_activations };
    let muted = if let Some(svc) = orchestrator_service.as_ref() { svc.muted_handle().unwrap_or(fallback_muted) } else { fallback_muted };
    let activations_edit = {
        let acts = (*activations).clone();
        use_state(|| acts.iter().map(|v| format!("{:.3}", v)).collect::<Vec<String>>())
    };
    // Token to reset ActivationsGrid undo/redo and per-cell histories when baseline restores
    let acts_reset_token = use_state(|| 0_u64);
    // If baseline restore or future panel changes adjust activation length, update edit/muted accordingly in one place.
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
        let acts_reset_token = acts_reset_token.clone();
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
                acts_reset_token.set((*acts_reset_token).wrapping_add(1));
            }
            || ()
        });
    }
    // Note: activations_edit is kept in sync by grid on commit and via length-sync above.
    // Radius params: bias fixed at 1.0 (hidden), scale from settings with default
    let r_bias_px = use_state(|| 1.0_f64);
    let scale_px_state = use_state(|| crate::persistence::get_u32(crate::persistence::keys::DEFAULT_RENDER_PX, 1400));
    // Parameter C state (placeholder scalar until full pairing logic integrated)
    let c_state = use_state(|| 1_u32);
    // Baseline snapshot state
    let baseline_snapshot = use_state(|| None::<crate::snapshots::baseline::BaselineSnapshot>);
    // Recent render args log (for dev inspection)
    let render_args_log = use_state(|| Vec::<crate::RenderArgs>::new());
    // Current render size tier derived from scale_px_state
    let render_size = use_state(|| crate::core::RenderSize::Px1400);
    // Shared label state for panels
    let label_handle = use_state(|| preset.label.clone());
    // Save baseline callback
    let on_save_baseline = {
        let preset = preset.clone();
        let scale_px_state = scale_px_state.clone();
        let c_state_local = c_state.clone();
        let activations = activations.clone();
        let muted = muted.clone();
        let baseline_snapshot = baseline_snapshot.clone();
        let toast_api = use_context::<crate::components::toast::ToastApi>();
        Callback::from(move |_| {
            let snap = crate::snapshots::baseline::BaselineSnapshot::capture(
                &preset,
                *scale_px_state,
                *c_state_local,
                &activations,
                &muted,
            );
            baseline_snapshot.set(Some(snap.clone()));
            crate::persistence::set_json(crate::persistence::keys::BASELINE_SNAPSHOT, &snap);
            if let Some(api) = toast_api.as_ref() {
                api.add.emit(crate::components::toast::ToastRequest {
                    message: "Baseline snapshot saved".into(),
                    action_label: None,
                    on_action: None,
                    kind: Some(crate::components::toast::ToastKind::Info),
                    duration_ms: None,
                });
            }
        })
    };
    // Mirror of scale_px_state as floating value for radius calculations
    let r_scale_px = use_state(|| *scale_px_state as f64);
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
    // orchestrator_service already declared above; reuse here for clarity in subsequent sections.
    // Keep r_scale_px and orchestrator size in sync when scale preset changes
    {
        let r_scale_px = r_scale_px.clone();
        let render_size = render_size.clone();
        let orchestrator_service = orchestrator_service.clone();
        let deps = *scale_px_state;
        use_effect_with(deps, move |s: &u32| {
            let s_f = *s as f64;
            if *r_scale_px != s_f {
                r_scale_px.set(s_f);
            }
            let rs = if *s <= 512 {
                crate::core::RenderSize::Px512
            } else if *s <= 700 {
                crate::core::RenderSize::Px700
            } else if *s <= 1400 {
                crate::core::RenderSize::Px1400
            } else if *s <= 2100 {
                crate::core::RenderSize::Px2100
            } else if *s <= 2800 {
                crate::core::RenderSize::Px2800
            } else {
                crate::core::RenderSize::Px5600
            };
            if *render_size != rs {
                render_size.set(rs);
            }
            // Propagate to orchestrator service so backend sees the expected values
            if let Some(svc) = orchestrator_service.as_ref() {
                svc.set_radius_params(0.0, s_f);
                svc.set_size(rs);
            }
            || ()
        });
    }
    let render_trigger = {
        let orchestrator_service = orchestrator_service.clone();
        Callback::from(move |t: crate::render_orchestrator::RenderTrigger| {
            if let Some(svc) = orchestrator_service.as_ref() {
                svc.request(t);
            }
        })
    };
    // Trigger render when activations change (content hash diff). Relies on orchestrator debounce.
    {
        let activations = activations.clone();
        let page = page.clone();
        let render_trigger_cb = render_trigger.clone();
        let prev_hash = use_mut_ref(|| 0_u64);
        use_effect_with((*activations).clone(), move |acts: &Vec<f32>| {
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
            if h != *prev_hash.borrow() && matches!(*page, PageKind::Easel) {
                *prev_hash.borrow_mut() = h;
                render_trigger_cb.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
            }
            || ()
        });
    }
    // Seeding logic moved to AppProvider; SplitLayout no longer seeds independently.
    // Restore baseline: apply saved snapshot (if any), bump activations reset token,
    // and trigger a settings-changed render; announce via toast.
    let on_reset_baseline = {
        let preset = preset.clone();
        let scale_px_state = scale_px_state.clone();
        let c_state_local = c_state.clone();
        let activations = activations.clone();
        let muted = muted.clone();
        let acts_reset_token = acts_reset_token.clone();
        let toast_api = use_context::<crate::components::toast::ToastApi>();
        let render_trigger_cb = render_trigger.clone();
        Callback::from(move |_: ()| {
            if let Some(bs) = crate::persistence::get_json::<crate::snapshots::baseline::BaselineSnapshot>(
                crate::persistence::keys::BASELINE_SNAPSHOT,
            ) {
                bs.apply(&preset, &scale_px_state, &c_state_local, &activations, &muted);
                let next = (*acts_reset_token).wrapping_add(1);
                acts_reset_token.set(next);
                render_trigger_cb.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
                if let Some(api) = toast_api.as_ref() {
                    api.add.emit(crate::components::toast::ToastRequest {
                        message: "Baseline snapshot restored".into(),
                        action_label: None,
                        on_action: None,
                        kind: Some(crate::components::toast::ToastKind::Info),
                        duration_ms: None,
                    });
                }
            } else if let Some(api) = toast_api.as_ref() {
                api.add.emit(crate::components::toast::ToastRequest {
                    message: "No baseline snapshot saved yet".into(),
                    action_label: None,
                    on_action: None,
                    kind: Some(crate::components::toast::ToastKind::Warn),
                    duration_ms: None,
                });
            }
        })
    };
    let on_sel = {
        let page = page.clone();
        Callback::from(move |kind: PageKind| page.set(kind))
    };
    // Grid change callback triggers a settings-changed render (debounced by orchestrator)
    let on_grid_change = {
        let render_trigger = render_trigger.clone();
        use_callback((), move |_: (), _| {
            render_trigger.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
        })
    };
    // Download callbacks (mouse and unit) for reuse
    let toast_api = use_context::<crate::components::toast::ToastApi>();
    let svc_for_download = crate::render_orchestrator::use_render_orchestrator();
    let on_download_mouse: Callback<web_sys::MouseEvent> = {
        let preset = preset.clone();
        let toast_api = toast_api.clone();
        let svc_for_download = svc_for_download.clone();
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
            let size_px: u32 = crate::persistence::get_u32(crate::persistence::keys::DEFAULT_RENDER_PX, 1400);
            let include_label = crate::persistence::get_bool(crate::persistence::keys::EXPORT_INCLUDE_LABEL, true);
            let pattern = crate::persistence::get_string(crate::persistence::keys::EXPORT_FILENAME_PATTERN, "{label?}--{hash8}.png");
            let embed_meta = crate::persistence::get_bool(crate::persistence::keys::EXPORT_EMBED_METADATA, false);
            let dpi_val = crate::persistence::get_u32(crate::persistence::keys::EXPORT_DPI, 0);
            let p = (*preset).clone();
            let hash_hex = crate::export::compute_export_hash_hex(&p, size_px, include_label);
            let inputs = crate::export::ExportInputs { preset: &p, include_label, size_px, hash_hex };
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
                        message: note.into(), action_label: None, on_action: None, kind: Some(crate::components::toast::ToastKind::Info), duration_ms: None
                    });
                }
                let _ = pairs; let _ = phys;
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
        Callback::from(move |_unit: ()| {
            let Some(url) = svc_for_download.as_ref().and_then(|s| s.snapshot().object_url.clone()) else {
                if let Some(api) = toast_api.as_ref() {
                    api.add.emit(crate::components::toast::ToastRequest {
                        message: "No image to download yet".into(), action_label: None, on_action: None, kind: Some(crate::components::toast::ToastKind::Info), duration_ms: None
                    });
                }
                return;
            };
            let size_px: u32 = crate::persistence::get_u32(crate::persistence::keys::DEFAULT_RENDER_PX, 1400);
            let include_label = crate::persistence::get_bool(crate::persistence::keys::EXPORT_INCLUDE_LABEL, true);
            let pattern = crate::persistence::get_string(crate::persistence::keys::EXPORT_FILENAME_PATTERN, "{label?}--{hash8}.png");
            let p = (*preset).clone();
            let hash_hex = crate::export::compute_export_hash_hex(&p, size_px, include_label);
            let inputs = crate::export::ExportInputs { preset: &p, include_label, size_px, hash_hex };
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
    crate::log("SplitLayout: before left_content match");
    let left_content = match *page {
        PageKind::Gallery => html! {
            <div data-testid="panel-gallery" class="stack-col">
                <div class="pfse-panel" role="region" aria-label="Presets">
                    <crate::components::presets_panel::PresetsPanel preset={preset.clone()} />
                </div>
                <div class="pfse-panel" role="region" aria-label="Settings">
                    <crate::components::settings_panel::SettingsPanel />
                </div>
            </div>
        },
        PageKind::Easel => { crate::log("SplitLayout: building Easel left_content (refactored panels)"); html! {
            <div data-testid="panel-easel" class="stack-col">
                <crate::components::interactive_panel::InteractivePanel
                    preset={preset.clone()}
                    render_trigger={render_trigger.clone()}
                    scale_px_state={scale_px_state.clone()}
                    c_state={c_state.clone()}
                    baseline_present={baseline_snapshot.is_some()}
                    on_save_baseline={Callback::from(move |_| on_save_baseline.emit(()))}
                    on_reset_baseline={Callback::from(move |_| on_reset_baseline.emit(()))}
                    grid_resolution={grid_resolution.clone()}
                    activations={activations.clone()}
                    activations_edit={activations_edit.clone()}
                    muted={muted.clone()}
                    on_grid_change={on_grid_change.clone()}
                    acts_reset_token={Some(*acts_reset_token)}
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
                />
                <crate::components::config_panel::ConfigPanel
                    size_px_state={scale_px_state.clone()}
                    label_handle={label_handle.clone()}
                />
                <crate::components::export_panel::ExportPanel
                    loading={orchestrator_service.as_ref().map(|s| s.snapshot().loading).unwrap_or(false)}
                    can_manual_render={matches!(crate::persistence::get_render_trigger_policy(), crate::persistence::RenderTriggerPolicy::Manual)}
                    on_render_now={Callback::from({ let render_trigger = render_trigger.clone(); move |e: web_sys::MouseEvent| { let _ = &e; render_trigger.emit(crate::render_orchestrator::RenderTrigger::ExplicitUserRequest) } })}
                    on_download={on_download_mouse.clone()}
                    has_object_url={orchestrator_service.as_ref().and_then(|s| s.snapshot().object_url.clone()).is_some()}
                />
            </div>
        }},
        PageKind::Info => { crate::log("SplitLayout: building Info left_content");
            html! {
                <div class="pfse-panel" data-testid="panel-info" role="region" aria-label="Information Panel">
                    <h3>{"Keyboard Shortcuts"}</h3>
                    <ul class="lh-relaxed">
                        <li>{"Ctrl/Cmd+Enter — Render now"}</li>
                        <li>{"Ctrl/Cmd+S — Save snapshot (Easel)"}</li>
                        <li>{"Esc — Discard (Easel, confirm)"}</li>
                        <li>{"Ctrl/Cmd+Shift+R — Toggle Show Recent in Canvas"}</li>
                        <li>{"Alt+[ / Alt+] — History previous/next selection"}</li>
                        <li>{"Alt+1..4 — Focus: Nav, Left Panels, Canvas, History"}</li>
                    </ul>
                </div>
            }
        }
    };
    crate::log("SplitLayout: after left_content match");
    let app_settings = use_context::<crate::settings::AppSettingsContext>();
    let variant_class =
        if app_settings.as_ref().map(|c| c.settings.show_recent_in_canvas).unwrap_or(false) { "right-pane--with-recent" } else { "right-pane--current-only" };
    // Toggle for Recent-in-Canvas variant control
    let toggle_recent = {
        let app_settings = app_settings.clone();
        Callback::from(move |_| {
            if let Some(ctx) = app_settings.as_ref() {
                ctx.set_show_recent_in_canvas.emit(!ctx.settings.show_recent_in_canvas);
            }
        })
    };
    let recent_enabled = app_settings.as_ref().map(|c| c.settings.show_recent_in_canvas).unwrap_or(false);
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
                if !evt.alt_key() { return; }
                let key = evt.key();
                if key != "[" && key != "]" { return; }
                // Ignore when focused in input/textarea/contenteditable
                if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                    if let Some(active) = doc.active_element() {
                        let tn = active.tag_name().to_lowercase();
                        let is_editable = tn == "input" || tn == "textarea" || active.get_attribute("contenteditable").is_some();
                        if is_editable { return; }
                    }
                }
                // Compute visible ordered items (oldest→newest) similar to items_vec logic
                let mut vis = crate::history_ring::get_visible_owned(history_k_local);
                vis.reverse(); // oldest→newest
                if vis.is_empty() { return; }
                // Active index: if none, treat newest (last) as active for navigation baseline
                let current_id_opt = *selected_id;
                let mut idx = if let Some(cid) = current_id_opt { vis.iter().position(|e| e.id == cid).unwrap_or(vis.len()-1) } else { vis.len()-1 };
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
                    api.add.emit(crate::components::toast::ToastRequest {
                        message: "Render complete".into(),
                        action_label: None,
                        on_action: None,
                        kind: Some(crate::components::toast::ToastKind::Success),
                        duration_ms: None,
                    });
                }
            }
            || ()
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
    let items_res = crate::history_items::build_items_vec(ring_visible.clone(), history_k, recent_enabled);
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

    // Download handler: uses latest object URL and resolver based on settings pattern and inputs.
    // Toast API for notifications
    let toast_api = use_context::<crate::components::toast::ToastApi>();
    let svc_for_download = crate::render_orchestrator::use_render_orchestrator();
    let on_download: Callback<web_sys::MouseEvent> = {
        let preset = preset.clone();
        let toast_api = toast_api.clone();
        let app_settings = app_settings.clone();
        let svc_for_download = svc_for_download.clone();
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
            // Inputs
            let size_px: u32 = crate::persistence::get_u32(crate::persistence::keys::DEFAULT_RENDER_PX, 1400);
            let include_label = crate::persistence::get_bool(crate::persistence::keys::EXPORT_INCLUDE_LABEL, true);
            let pattern = crate::persistence::get_string(crate::persistence::keys::EXPORT_FILENAME_PATTERN, "{label?}--{hash8}.png");
            let embed_meta = crate::persistence::get_bool(crate::persistence::keys::EXPORT_EMBED_METADATA, false);
            let dpi_val = crate::persistence::get_u32(crate::persistence::keys::EXPORT_DPI, 0);
            // Prefer orchestrator last hash if available later; for now recompute a stable export hash
            let p = (*preset).clone();
            let hash_hex = crate::export::compute_export_hash_hex(&p, size_px, include_label);
            let inputs = crate::export::ExportInputs { preset: &p, include_label, size_px, hash_hex };
            let fname = crate::export::resolve_filename(&pattern, &inputs);
            // Build metadata and DPI mapping; current build does not rewrite PNG bytes.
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
                // In future: fetch blob, rewrite PNG, then download. For now, continue with original URL.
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

    // Restore previous snapshot parameters (Easel mode). Non-destructive: does not create new snapshot until user presses Save.
    // Restore previous: for ring-only entries we lack params; keep existing behavior when previous comes from SnapshotBuffer path (future integration can enrich ring entries with params).
    let on_restore_previous: Callback<web_sys::MouseEvent> = {
        let preset = preset.clone();
        Callback::from(move |_evt: web_sys::MouseEvent| {
            let _ = &preset; // no-op for now
        })
    };
    // View state for the primary canvas pane
    let canvas_ref = use_node_ref();
    let view_box = use_state(|| crate::view::ViewBox::new(1000.0, 1000.0));
    let view_state = use_state(|| crate::view::ViewState::new(500.0, 500.0, 1.0));
    let view_cfg = use_state(crate::view::ViewConfig::from_persistence);
    // Content size is currently fixed in examples; handlers use constants until wired to actual content bounds.
    let idle_round_timer = use_mut_ref(|| None::<gloo::timers::callback::Timeout>);

    // Measure canvas on mount and on window resize (minimal: measure once on mount)
    {
        let view_box = view_box.clone();
        let canvas_ref = canvas_ref.clone();
        use_effect_with((), move |_| {
            crate::log("SplitLayout: canvas measure effect");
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

    // Helper to update test-friendly attributes on the canvas element
    let update_canvas_data_attrs = {
        let canvas_ref = canvas_ref.clone();
        let view_state = view_state.clone();
        Callback::from(move |_: ()| {
            if let Some(el) = canvas_ref.cast::<web_sys::HtmlElement>() {
                let s = *view_state;
                let _ = el.set_attribute("data-center-x", &format!("{:.6}", s.center_x));
                let _ = el.set_attribute("data-center-y", &format!("{:.6}", s.center_y));
                let _ = el.set_attribute("data-zoom", &format!("{:.6}", s.zoom));
            }
        })
    };

    // Idle rounding after interaction ends
    let schedule_idle_round = {
        let view_state = view_state.clone();
        let view_box_s = view_box.clone();
        let view_cfg_s = view_cfg.clone();
        let idle_round_timer = idle_round_timer.clone();
        let update_canvas_data_attrs = update_canvas_data_attrs.clone();
        Callback::from(move |_: ()| {
            // cancel existing
            if let Some(t) = idle_round_timer.borrow_mut().take() {
                t.cancel();
            }
            let view_state2 = view_state.clone();
            let view_box2 = view_box_s.clone();
            let view_cfg2 = view_cfg_s.clone();
            let idle_round_timer2 = idle_round_timer.clone();
            let update_canvas_data_attrs2 = update_canvas_data_attrs.clone();
            let handle = gloo::timers::callback::Timeout::new(250, move || {
                let s = *view_state2;
                let snaps = &view_cfg2.snaps;
                let nearest = crate::view::nearest_snap(snaps, s.zoom);
                let tol = 0.03; // 3%
                if ((nearest - s.zoom).abs() / nearest) <= tol && !view_cfg2.fit_mode {
                    // round to nearest around center
                    let vb = *view_box2;
                    let centered = crate::view::apply_zoom(vb, s, nearest, vb.width * 0.5, vb.height * 0.5, MIN_ZOOM, MAX_ZOOM, 1000.0, 1000.0);
                    view_state2.set(centered);
                    update_canvas_data_attrs2.emit(());
                }
            });
            *idle_round_timer2.borrow_mut() = Some(handle);
        })
    };

    // Wheel handler (Ctrl+wheel smoothing)
    let _onwheel = {
        let view_state = view_state.clone();
        let view_box = view_box.clone();
        let schedule_idle_round = schedule_idle_round.clone();
        let update_canvas_data_attrs = update_canvas_data_attrs.clone();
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
            let next = crate::view::apply_zoom(vb, s, s.zoom * factor, ax, ay, MIN_ZOOM, MAX_ZOOM, 1000.0, 1000.0);
            view_state.set(next);
            update_canvas_data_attrs.emit(());
            schedule_idle_round.emit(());
        })
    };

    // Key handler: + / - for snaps, 0 toggles fit
    let _onkeydown = {
        let view_state = view_state.clone();
        let view_box = view_box.clone();
        let view_cfg = view_cfg.clone();
        let update_canvas_data_attrs = update_canvas_data_attrs.clone();
        let schedule_idle_round = schedule_idle_round.clone();
        let selected_id_clear = selected_id.clone();
        Callback::from(move |e: KeyboardEvent| {
            let key = e.key();
            let mut cfg = (*view_cfg).clone();
            let mut s = *view_state;
            match key.as_str() {
                "Escape" => {
                    // Local canvas handler now defers to global shortcut parse; no-op here.
                    return;
                }
                "+" | "=" => {
                    let target = crate::view::next_snap(&cfg.snaps, s.zoom);
                    let vb = *view_box;
                    s = crate::view::apply_zoom(vb, s, target, vb.width * 0.5, vb.height * 0.5, MIN_ZOOM, MAX_ZOOM, 1000.0, 1000.0);
                    view_state.set(s);
                    schedule_idle_round.emit(());
                }
                "-" => {
                    let target = crate::view::prev_snap(&cfg.snaps, s.zoom);
                    let vb = *view_box;
                    s = crate::view::apply_zoom(vb, s, target, vb.width * 0.5, vb.height * 0.5, MIN_ZOOM, MAX_ZOOM, 1000.0, 1000.0);
                    view_state.set(s);
                    schedule_idle_round.emit(());
                }
                "0" => {
                    if cfg.fit_mode {
                        cfg.fit_mode = false;
                        let target = cfg.pre_fit_zoom.clamp(MIN_ZOOM, MAX_ZOOM);
                        let vb = *view_box;
                        s = crate::view::apply_zoom(vb, s, target, vb.width * 0.5, vb.height * 0.5, MIN_ZOOM, MAX_ZOOM, 1000.0, 1000.0);
                    } else {
                        cfg.fit_mode = true;
                        cfg.pre_fit_zoom = s.zoom;
                        let vb = *view_box;
                        let fit_s = crate::view::fit(vb, 1000.0, 1000.0, 0.0);
                        s.zoom = fit_s.zoom.clamp(MIN_ZOOM, MAX_ZOOM);
                    }
                    view_cfg.set(cfg);
                    view_state.set(s);
                }
                _ => {}
            }
            update_canvas_data_attrs.emit(());
        })
    };

    // Double-click toggles fit
    let _ondblclick = {
        let view_state = view_state.clone();
        let view_box = view_box.clone();
        let view_cfg = view_cfg.clone();
        let update_canvas_data_attrs = update_canvas_data_attrs.clone();
        Callback::from(move |_e: MouseEvent| {
            let mut cfg = (*view_cfg).clone();
            let mut s = *view_state;
            if cfg.fit_mode {
                cfg.fit_mode = false;
                let target = cfg.pre_fit_zoom.clamp(MIN_ZOOM, MAX_ZOOM);
                let vb = *view_box;
                s = crate::view::apply_zoom(vb, s, target, vb.width * 0.5, vb.height * 0.5, MIN_ZOOM, MAX_ZOOM, 1000.0, 1000.0);
            } else {
                cfg.fit_mode = true;
                cfg.pre_fit_zoom = s.zoom;
                let vb = *view_box;
                let fit_s = crate::view::fit(vb, 1000.0, 1000.0, 0.0);
                s.zoom = fit_s.zoom.clamp(MIN_ZOOM, MAX_ZOOM);
            }
            view_cfg.set(cfg);
            view_state.set(s);
            update_canvas_data_attrs.emit(());
        })
    };

    // Global shortcuts handler (Alt+1..4 focus; history; render; toggle recent)
    {
        let app_settings = app_settings.clone();
        let selected_id = selected_id.clone();
        let render_trigger_cb = render_trigger.clone();
        let on_snapshot_cb = on_snapshot.clone();
        let on_restore_previous_cb = on_restore_previous.clone();
        let page_handle = page.clone();
        let toast_api = use_context::<crate::components::toast::ToastApi>();
        let first_shortcut_seen = use_mut_ref(|| false);
        use_effect_with((), move |_| {
            crate::log("SplitLayout: install global keydown listener");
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
                                    message: "Shortcut active. See Info page for list.".into(),
                                    action_label: None,
                                    on_action: None,
                                    kind: Some(crate::components::toast::ToastKind::Info),
                                    duration_ms: None,
                                });
                            }
                        }
                        match sc {
                            crate::shortcuts::Shortcut::ToggleShowRecent => {
                                if let Some(ctx) = app_settings.as_ref() {
                                    ke.prevent_default();
                                    ctx.set_show_recent_in_canvas.emit(!ctx.settings.show_recent_in_canvas);
                                }
                            }
                            crate::shortcuts::Shortcut::HistoryPrev => {
                                ke.prevent_default();
                                // Recompute the current display window (oldest→newest)
                                let mut vis = crate::history_ring::get_visible_owned(history_k);
                                let prev = if vis.len() >= 2 { Some(vis[1].id) } else { None };
                                vis.reverse();
                                if app_settings.as_ref().map(|c| c.settings.show_recent_in_canvas).unwrap_or(false) {
                                    if let Some(pid) = prev {
                                        vis.retain(|e| e.id != pid);
                                    }
                                }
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
                                if app_settings.as_ref().map(|c| c.settings.show_recent_in_canvas).unwrap_or(false) {
                                    if let Some(pid) = prev {
                                        vis.retain(|e| e.id != pid);
                                    }
                                }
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
                                render_trigger_cb.emit(crate::render_orchestrator::RenderTrigger::ExplicitUserRequest);
                            }
                            crate::shortcuts::Shortcut::Save => {
                                // Save (only meaningful in Easel)
                                if matches!(*page_handle, PageKind::Easel) {
                                    ke.prevent_default();
                                    on_snapshot_cb.emit(());
                                }
                            }
                            crate::shortcuts::Shortcut::Discard => {
                                if matches!(*page_handle, PageKind::Easel) {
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

    html! {
        <div class="splitlayout-root" data-testid="splitlayout-root" role="application" aria-label="Preset Editor Application Shell">
            // Region anchors for Alt+1..4 focus jumps
            <crate::components::region_anchor::RegionAnchor id="region-nav" label="Navigation" />
            <crate::components::region_anchor::RegionAnchor id="region-left" label="Left Panels" />
            <crate::components::region_anchor::RegionAnchor id="region-canvas" label="Canvas Row" />
            <crate::components::region_anchor::RegionAnchor id="region-history" label="History Strip" />
            <div
                class="splitlayout-body"
                ref={container_ref.clone()}
                data-layout-cols={format!("{:.0}px,{},1fr", *left_px as f64, GUTTER_W)}
                style={format!("--pfse-left-width: {:.0}px; --pfse-gutter-width: {:.0}px;", *left_px as f64, GUTTER_W)}
            >
                <div class="splitlayout-left" data-min-left={format!("{:.0}", MIN_LEFT_PX)} role="complementary" aria-label="Side Panels">
                    <div class="splitlayout-left-header toolbar" role="navigation" aria-label="Primary Navigation">
                        <PipNav current={*page} on_change={on_sel} />
                    </div>
                    <div class="splitlayout-left-scroll" role="region" aria-label={match *page { PageKind::Gallery => "Gallery Panel", PageKind::Easel => "Easel Panel", PageKind::Info => "Info Panel" }}>{left_content}</div>
                </div>
                // Task 48: dynamic gutter aria-valuemax uses container width * fraction (recomputed each render)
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
                <div class={classes!("splitlayout-right", variant_class, "position-relative")} role="main" aria-label="Workspace Area">
                { { crate::log("SplitLayout: before PrimaryCanvasRow block"); html!{} } }
                <div class="splitlayout-right-top" data-testid="workspace-top" role="region" aria-label="Primary Canvas Row">
                    { if matches!(*page, PageKind::Easel) { html!{ <EaselRuntimeHeader
                        preset={preset.clone()}
                        render_trigger={render_trigger.clone()}
                        on_snapshot={on_snapshot.clone()}
                        on_download={on_download_unit.clone()}
                        on_zoom_in={{
                            let view_state = view_state.clone();
                            let view_box = view_box.clone();
                            let update_canvas_data_attrs = update_canvas_data_attrs.clone();
                            Callback::from(move |_| {
                                let vb = *view_box;
                                let s = *view_state;
                                let target = (s.zoom * 1.2).min(MAX_ZOOM);
                                let next = crate::view::apply_zoom(vb, s, target, vb.width * 0.5, vb.height * 0.5, MIN_ZOOM, MAX_ZOOM, 1000.0, 1000.0);
                                view_state.set(next);
                                update_canvas_data_attrs.emit(());
                            })
                        }}
                        on_zoom_out={{
                            let view_state = view_state.clone();
                            let view_box = view_box.clone();
                            let update_canvas_data_attrs = update_canvas_data_attrs.clone();
                            Callback::from(move |_| {
                                let vb = *view_box;
                                let s = *view_state;
                                let target = (s.zoom / 1.2).max(MIN_ZOOM);
                                let next = crate::view::apply_zoom(vb, s, target, vb.width * 0.5, vb.height * 0.5, MIN_ZOOM, MAX_ZOOM, 1000.0, 1000.0);
                                view_state.set(next);
                                update_canvas_data_attrs.emit(());
                            })
                        }}
                        on_zoom_reset_100={{
                            let view_state = view_state.clone();
                            let view_box = view_box.clone();
                            let update_canvas_data_attrs = update_canvas_data_attrs.clone();
                            Callback::from(move |_| {
                                let vb = *view_box;
                                let s = *view_state;
                                let next = crate::view::apply_zoom(vb, s, 1.0_f64.clamp(MIN_ZOOM, MAX_ZOOM), vb.width * 0.5, vb.height * 0.5, MIN_ZOOM, MAX_ZOOM, 1000.0, 1000.0);
                                view_state.set(next);
                                update_canvas_data_attrs.emit(());
                            })
                        }}
                        on_zoom_fit_toggle={{
                            let view_state = view_state.clone();
                            let view_box = view_box.clone();
                            let view_cfg = view_cfg.clone();
                            let update_canvas_data_attrs = update_canvas_data_attrs.clone();
                            Callback::from(move |_| {
                                let mut cfg = (*view_cfg).clone();
                                let mut s = *view_state;
                                if cfg.fit_mode {
                                    cfg.fit_mode = false;
                                    let target = cfg.pre_fit_zoom.clamp(MIN_ZOOM, MAX_ZOOM);
                                    let vb = *view_box;
                                    s = crate::view::apply_zoom(vb, s, target, vb.width * 0.5, vb.height * 0.5, MIN_ZOOM, MAX_ZOOM, 1000.0, 1000.0);
                                } else {
                                    cfg.fit_mode = true;
                                    cfg.pre_fit_zoom = s.zoom;
                                    let vb = *view_box;
                                    let fit_s = crate::view::fit(vb, 1000.0, 1000.0, 0.0);
                                    s.zoom = fit_s.zoom.clamp(MIN_ZOOM, MAX_ZOOM);
                                }
                                view_cfg.set(cfg);
                                view_state.set(s);
                                update_canvas_data_attrs.emit(());
                            })
                        }}
                    /> } } else { html!{"Primary Canvas Row"} } }
                    { if matches!(*page, PageKind::Easel) { html!{
                        <div class="previous-restore">
                            // Omit explicit type="button" to avoid raw identifier mapping edge cases in the wasm test harness.
                            <button class="btn" onclick={on_restore_previous.clone()} disabled={previous_snapshot.is_none()} aria-label="Restore previous snapshot">{"Restore Previous"}</button>
                        </div>
                    } } else { html!{} } }
                    <PrimaryCanvasRow current={preview_current.clone().map(|e| SnapshotEntry { id: e.id as u32, hash: e.hash8.clone(), url: e.url.unwrap_or_default(), params: SnapshotParams { activation: pf_synth_shared::Activation::Binary { v: vec![] }, evolution: pf_synth_shared::Pair { alpha: 0.0, beta: 0.0 }, yarn: pf_synth_shared::Pair { alpha: 0.0, beta: 0.0 }, resolution: std::num::NonZeroU32::new(1).unwrap(), label: None } })}
                        previous={preview_previous.clone().map(|e| SnapshotEntry { id: e.id as u32, hash: e.hash8.clone(), url: e.url.unwrap_or_default(), params: SnapshotParams { activation: pf_synth_shared::Activation::Binary { v: vec![] }, evolution: pf_synth_shared::Pair { alpha: 0.0, beta: 0.0 }, yarn: pf_synth_shared::Pair { alpha: 0.0, beta: 0.0 }, resolution: std::num::NonZeroU32::new(1).unwrap(), label: None } })}
                        show_recent={recent_enabled} />
                </div>
                { { crate::log("SplitLayout: after PrimaryCanvasRow block, before HistoryStrip"); html!{} } }
                <div class="splitlayout-right-bottom" data-testid="workspace-bottom" role="region" aria-label="History Strip">
                    <HistoryStrip
                        entries={items_vec.clone()}
                        show_recent={recent_enabled}
                        previous_id={previous_snapshot.as_ref().map(|e| e.id)}
                        selected_id={*selected_id}
                        on_select={{
                            let selected_id = selected_id.clone();
                            Callback::from(move |id: u64| selected_id.set(Some(id)))
                        }}
                        on_restore_previous={Some(on_restore_previous.clone())}
                    />
                </div>
                { { crate::log("SplitLayout: after HistoryStrip block"); html!{} } }
                <div class="splitlayout-variant-toggle" role="group" aria-label="Layout Variant Controls">
                    // Avoid explicit type="button" (not needed outside forms) to mitigate r#type attribute panic in browser tests.
                    <button onclick={toggle_recent} data-testid="toggle-recent" aria-pressed={if recent_enabled {"true"} else {"false"}} aria-label="Toggle Recent Canvas Visibility">{
                        if recent_enabled {"Disable Recent Canvas"} else {"Enable Recent Canvas"}
                    }</button>
                </div>
                { html!{} /* Dev metrics overlay disabled to avoid default gutter artifacts */ }
            </div>
            </div>
        </div>
    }
}

/*
TODO:
- Replace temporary nav buttons with PipNav.
- Populate panels with real controls and content.
- Introduce accessibility roles & region jump shortcuts.
*/
