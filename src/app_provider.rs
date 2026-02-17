use yew::prelude::*;
use std::borrow::Cow;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestoreStatus {
    Pending,
    Succeeded,
    Skipped,
}

#[derive(Clone, PartialEq)]
pub struct RestoreStatusContext(pub UseStateHandle<RestoreStatus>);

impl RestoreStatusContext {
    pub fn status(&self) -> RestoreStatus {
        *self.0
    }
}

#[derive(Properties, PartialEq)]
pub struct AppProviderProps {
    #[prop_or_default]
    pub children: Children,
}

/// AppProvider composes SettingsProvider and OrchestratorContext provider.
/// See docs/YEW_COMPONENT_DESIGN.md (Providers & Services) for contract.
#[function_component(AppProvider)]
pub fn app_provider(props: &AppProviderProps) -> Html {
    #[cfg(target_arch = "wasm32")]
    {
        use crate::url_fragment_codec::UrlFragmentCodec;
        use crate::render_dispatcher::{RenderDispatcher, RenderDispatcherContext};
        use crate::render_orchestrator::{OrchestratorContext, OrchestratorServiceRc, RealClock, RenderOrchestrator};
        use crate::components::canvas_store::{CanvasStore, CanvasStoreContext, default_entry_like, move_item};
        use crate::model::layer_meta::LayerMeta;
        use crate::validation::C_MIN;
        use std::cell::RefCell;
        use gloo::events::EventListener;
        use std::rc::Rc;
        let initial_hash_restore = crate::bootstrap::hash_restore::decode_from_hash();
        let restore_status = use_state(|| if initial_hash_restore.is_some() { RestoreStatus::Succeeded } else { RestoreStatus::Pending });
        let restore_status_ctx = RestoreStatusContext(restore_status.clone());
        let initial_preset = pf_synth_shared::PfSynthPreset {
            label: Some("Untitled".to_string()),
            activation: pf_synth_shared::Activation::Counts { v: vec![0; 8] },
            evolution: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
            yarn: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
            resolution: std::num::NonZeroU32::new(1).unwrap(),
            expected_l_len: 8,
            version: 1,
        };
        let initial_render_state = initial_hash_restore
            .as_ref()
            .and_then(|h| match h {
                crate::bootstrap::hash_restore::HashRestore::RenderState(s) => Some(s.clone()),
                _ => None,
            });
        let initial_preset_for_state = match &initial_hash_restore {
            Some(crate::bootstrap::hash_restore::HashRestore::LegacyPreset(p)) => p.clone(),
            _ => initial_preset.clone(),
        };
        let preset = use_state(|| initial_preset_for_state.clone());
        let persisted_scale = crate::persistence::get_u32(crate::persistence::keys::DEFAULT_RENDER_PX, 512);
        let initial_size = initial_render_state
            .as_ref()
            .map(|s| s.size)
            .unwrap_or_else(|| match persisted_scale {
                512 => crate::core::RenderSize::Px512,
                700 => crate::core::RenderSize::Px700,
                1400 => crate::core::RenderSize::Px1400,
                2100 => crate::core::RenderSize::Px2100,
                2800 => crate::core::RenderSize::Px2800,
                5600 => crate::core::RenderSize::Px5600,
                v => crate::core::RenderSize::Custom(v),
            });
        let size = use_state(|| initial_size);
        // Default to full domain [-SD, SD] per canonical backend examples.
        let initial_domain_mode = initial_render_state
            .as_ref()
            .map(|s| crate::core::DomainMode::Custom { min: s.theta_window.0, max: s.theta_window.1 })
            .unwrap_or(crate::core::DomainMode::Custom { min: -crate::core::SD, max: crate::core::SD });
        let domain_mode_state = use_state(|| initial_domain_mode.clone());
        let include_label = use_state(|| initial_render_state.as_ref().map(|s| s.include_label).unwrap_or(true));
        // Initialize radius bias to zero (fixed, non-editable).
        let r_bias_px = use_state(|| crate::core::R_BIAS_PX);
        // Seed a few activation values to produce visible geometry on first render.
        let initial_r_scale_px = initial_render_state
            .as_ref()
            .and_then(|s| s.doc.entries.first().map(|e| e.args.r_scale_px))
            .unwrap_or(persisted_scale as f64);
        let r_scale_px = use_state(|| initial_r_scale_px);
        let cache = Rc::new(RefCell::new(crate::LruCache::with_cap(48)));
        let decoded_cache = Rc::new(RefCell::new(crate::DecodedImageCache::new(6)));
        let object_url = use_state(|| None::<String>);
        let loading = use_state(|| false);
        let error = use_state(|| None::<String>);
        let img_decoding = use_state(|| false);
        let last_hash = use_mut_ref(String::new);
        let initial_activations: Vec<f32> = initial_render_state
            .as_ref()
            .map(|s| s.activations.clone())
            .unwrap_or_else(|| {
                let mut v = vec![0.0f32; 64];
                // Deterministic seeding (first 4 non-zero) purely for initial visibility; user may edit.
                v[0] = 0.0;
                v[1] = 1.0;
                v[2] = 0.0;
                v[3] = 1.0;
                v
            });
        let activations = use_state(|| initial_activations.clone());
        let initial_muted = initial_render_state
            .as_ref()
            .map(|s| s.muted.clone())
            .unwrap_or_else(|| vec![false; initial_activations.len()]);
        let muted = use_state(|| initial_muted.clone());
        let canvas_doc = use_state(|| {
            if let Some(state) = &initial_render_state {
                state.doc.clone()
            } else if let Some(crate::bootstrap::hash_restore::HashRestore::LegacyPreset(restored)) = &initial_hash_restore {
                let domain_mode = initial_domain_mode.clone();
                crate::render_orchestrator::build_canvas_document(
                    restored,
                    &initial_activations,
                    &initial_muted,
                    &domain_mode,
                    crate::core::R_BIAS_PX,
                    initial_r_scale_px,
                    C_MIN,
                    initial_size,
                )
            } else {
                crate::render_orchestrator::build_canvas_document(
                    &initial_preset,
                    &initial_activations,
                    &initial_muted,
                    &initial_domain_mode,
                    crate::core::R_BIAS_PX,
                    initial_r_scale_px,
                    C_MIN,
                    initial_size,
                )
            }
        });
        let initial_meta = initial_render_state
            .as_ref()
            .map(|s| s.metas.clone())
            .unwrap_or_else(|| vec![LayerMeta::new("layer-1", "Layer 1")]);
        let metas = use_state(|| initial_meta);
        let selected_layer_id = use_state(|| Some(String::from("layer-1")));
        let next_layer_id = use_state(|| 2u64);
        let last_completed_id = Rc::new(RefCell::new(0u64));
        let persisted_debounce_ms =
            crate::persistence::get_u32(crate::persistence::keys::RENDER_DEBOUNCE_MS, crate::persistence::keys::DEFAULT_RENDER_DEBOUNCE_MS);
        let orchestrator_rc = RenderOrchestrator::new_rc(
            RealClock,
            persisted_debounce_ms,
            canvas_doc.clone(),
            metas.clone(),
            preset.clone(),
            size.clone(),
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
            last_completed_id,
            None,
        );
        let svc: Rc<dyn crate::render_orchestrator::OrchestratorService> = Rc::new(OrchestratorServiceRc::new(orchestrator_rc.clone()));
        let dispatcher = Rc::new(RenderDispatcher::new(svc.clone()));
        let dispatch_composition = {
            let dispatcher = dispatcher.clone();
            let size = size.clone();
            let include_label = include_label.clone();
            let activations = activations.clone();
            let muted = muted.clone();
            move |doc_for_render: &pf_synth_shared::CanvasDocument, metas_for_render: &Vec<LayerMeta>| {
                let doc_for_render = crate::render_orchestrator::apply_activations_and_visibility(doc_for_render, metas_for_render, &(*activations), &(*muted));
                let payload = crate::render_orchestrator::assemble_payload(doc_for_render, *size, *include_label);
                dispatcher.dispatch(crate::render_dispatcher::RenderRequest::auto(crate::render_dispatcher::RenderCause::CompositionChanged), payload);
            }
        };

        {
            let preset = preset.clone();
            let canvas_doc = canvas_doc.clone();
            let metas = metas.clone();
            let size = size.clone();
            let domain_mode_state = domain_mode_state.clone();
            let r_bias_px = r_bias_px.clone();
            let r_scale_px = r_scale_px.clone();
            let activations = activations.clone();
            let muted = muted.clone();
            let include_label_for_restore = include_label.clone();
            let dispatch_composition = dispatch_composition.clone();
            let restore_status = restore_status.clone();
            use_effect_with((), move |_| {
                match crate::bootstrap::hash_restore::decode_from_hash() {
                    Some(crate::bootstrap::hash_restore::HashRestore::RenderState(state)) => {
                        let theta_window = state.theta_window;
                        let domain_mode = crate::core::DomainMode::Custom { min: theta_window.0, max: theta_window.1 };
                        domain_mode_state.set(domain_mode.clone());
                        activations.set(state.activations.clone());
                        muted.set(state.muted.clone());
                        metas.set(state.metas.clone());
                        size.set(state.size);
                        include_label_for_restore.set(state.include_label);
                        if let Some(first_entry) = state.doc.entries.first() {
                            r_scale_px.set(first_entry.args.r_scale_px);
                        }
                        let doc_val = state.doc.clone();
                        canvas_doc.set(doc_val.clone());
                        restore_status.set(RestoreStatus::Succeeded);
                        crate::log("hash_restore: initial render-state applied; status=Succeeded");
                    }
                    Some(crate::bootstrap::hash_restore::HashRestore::LegacyPreset(restored)) => {
                        let domain_mode = (*domain_mode_state).clone();
                        let acts = (*activations).clone();
                        let mutes = (*muted).clone();
                        let metas_val = (*metas).clone();
                        let doc_for_render =
                            crate::render_orchestrator::build_canvas_document(&restored, &acts, &mutes, &domain_mode, *r_bias_px, *r_scale_px, C_MIN, *size);
                        preset.set(restored);
                        canvas_doc.set(doc_for_render.clone());
                        restore_status.set(RestoreStatus::Succeeded);
                        crate::log("hash_restore: initial legacy preset applied; status=Succeeded");
                    }
                    None => {
                        restore_status.set(RestoreStatus::Skipped);
                    }
                }
                || ()
            });
        }

        {
            let preset = preset.clone();
            use_effect_with((*preset).clone(), move |p: &pf_synth_shared::PfSynthPreset| {
                let label = p.label.clone().unwrap_or_default();
                let acts_len = match &p.activation {
                    pf_synth_shared::Activation::Binary { v } => v.len(),
                    pf_synth_shared::Activation::Counts { v } => v.len(),
                };
                crate::log(&format!("preset_change: label={label} version={} expected_l_len={} acts_len={}", p.version, p.expected_l_len, acts_len));
                || ()
            });
        }

        {
            let doc = canvas_doc.clone();
            let metas = metas.clone();
            let activations = activations.clone();
            let muted = muted.clone();
            let size = size.clone();
            let include_label = include_label.clone();
            let domain_mode_state = domain_mode_state.clone();
            let object_url = object_url.clone();
            let restore_status = restore_status.clone();
            let deps = {
                let doc_val = (*doc).clone();
                let doc_hash = doc_val.hash_hex().unwrap_or_else(|e| format!("err:{e}"));
                let metas_val = (*metas).clone();
                let acts = (*activations).clone();
                let mutes = (*muted).clone();
                let size_val = *size;
                let include_label_val = *include_label;
                let theta_window = crate::core::domain_to_window(&(*domain_mode_state));
                let restore_status_val = *restore_status;
                let object_url_val = (*object_url).clone();
                (doc_hash, metas_val, acts, mutes, size_val, include_label_val, theta_window, restore_status_val, object_url_val)
            };
            let last_hash_writer = last_hash.clone();
            use_effect_with(deps, move |(_doc_hash, metas_val, acts, mutes, size_val, include_label_val, theta_window, restore_status_val, object_url_val)| {
                let noop = {
                    let guard = ();
                    move || {
                        let _ = &guard;
                    }
                };
                if *restore_status_val == RestoreStatus::Pending {
                    return noop;
                }
                if object_url_val.is_none() {
                    return noop;
                }
                let doc_val = (*doc).clone();
                let frag_state = crate::url_fragment_codec::RenderStateFragment {
                    version: 1,
                    doc: doc_val,
                    metas: metas_val.clone(),
                    activations: acts.clone(),
                    muted: mutes.clone(),
                    size: *size_val,
                    include_label: *include_label_val,
                    theta_window: *theta_window,
                };
                match frag_state.encode_to_fragment() {
                    Ok(frag) => {
                        if *last_hash_writer.borrow() != frag {
                                    *last_hash_writer.borrow_mut() = frag.clone();
                                    if let Some(win) = web_sys::window() {
                                        if let Err(err) = win.location().set_hash(&format!("#{frag}")) {
                                            let short = &frag[..frag.len().min(8)];
                                            crate::log(&format!("hash_writer: write failed frag8={short} err={err:?}"));
                                        }
                                    }
                                }
                    }
                    Err(err) => crate::log(&format!("hash_writer: encode failed no hash err={err:?}")),
                };
                noop
            });
        }
        // Listen for external hash changes (e.g., user pastes a new hash into address bar)
        {
            let dispatch_composition = dispatch_composition.clone();
            let canvas_doc = canvas_doc.clone();
            let metas = metas.clone();
            let activations = activations.clone();
            let muted = muted.clone();
            let size = size.clone();
            let include_label = include_label.clone();
            let domain_mode_state = domain_mode_state.clone();
            let r_bias_px = r_bias_px.clone();
            let r_scale_px = r_scale_px.clone();
            let preset = preset.clone();
            let restore_status = restore_status.clone();
            let last_hash = last_hash.clone();
            use_effect_with((), move |_| {
                let Some(window) = web_sys::window() else {
                    let cleanup: Box<dyn FnOnce()> = Box::new(|| {});
                    return cleanup;
                };
                let handler = EventListener::new(&window, "hashchange", move |_ev| {
                    let hash = web_sys::window().and_then(|w| w.location().hash().ok()).unwrap_or_default();
                    let frag = hash.strip_prefix('#').unwrap_or(hash.as_str()).to_string();
                    let tail = if frag.len() > 16 { &frag[frag.len() - 16..] } else { frag.as_str() };
                    let last_tail = {
                        let lh = last_hash.borrow();
                        if lh.len() > 16 { lh[lh.len() - 16..].to_string() } else { lh.clone() }
                    };
                    crate::log(&format!("hash_listener: observed tail16={tail} len={} status={:?} last_tail16={}" , frag.len(), *restore_status, last_tail));
                    if frag.is_empty() {
                        crate::log("hash_listener: empty hash, skipping");
                        return;
                    }
                    if *last_hash.borrow() == frag {
                        let short = &frag[..frag.len().min(8)];
                        crate::log(&format!("hash_listener: skip frag8={short} (matches last_hash)"));
                        return;
                    }
                    match crate::bootstrap::hash_restore::decode_from_hash() {
                        Some(crate::bootstrap::hash_restore::HashRestore::RenderState(state)) => {
                            let theta_window = state.theta_window;
                            let domain_mode = crate::core::DomainMode::Custom { min: theta_window.0, max: theta_window.1 };
                            domain_mode_state.set(domain_mode.clone());
                            activations.set(state.activations.clone());
                            muted.set(state.muted.clone());
                            metas.set(state.metas.clone());
                            size.set(state.size);
                            include_label.set(state.include_label);
                            if let Some(first_entry) = state.doc.entries.first() {
                                r_scale_px.set(first_entry.args.r_scale_px);
                            }
                            let doc_val = state.doc.clone();
                            canvas_doc.set(doc_val.clone());
                            restore_status.set(RestoreStatus::Succeeded);
                            *last_hash.borrow_mut() = frag.clone();
                            crate::log("hash_listener: applied render-state fragment; status=Succeeded");
                            dispatch_composition(&doc_val, &(*metas));
                        }
                        Some(crate::bootstrap::hash_restore::HashRestore::LegacyPreset(restored)) => {
                            let domain_mode = (*domain_mode_state).clone();
                            let acts = (*activations).clone();
                            let mutes = (*muted).clone();
                            let metas_val = (*metas).clone();
                            let doc_for_render =
                                crate::render_orchestrator::build_canvas_document(&restored, &acts, &mutes, &domain_mode, *r_bias_px, *r_scale_px, C_MIN, *size);
                            preset.set(restored);
                            canvas_doc.set(doc_for_render.clone());
                            restore_status.set(RestoreStatus::Succeeded);
                            *last_hash.borrow_mut() = frag.clone();
                            crate::log("hash_listener: applied legacy preset fragment; status=Succeeded");
                            dispatch_composition(&doc_for_render, &metas_val);
                        }
                        None => {
                            let short = &frag[..frag.len().min(8)];
                            crate::log(&format!("hash_listener: decode failed frag8={short}"));
                        }
                    }
                });
                let cleanup: Box<dyn FnOnce()> = Box::new(move || drop(handler));
                cleanup
            });
        }
        let add_layer = {
            let doc = canvas_doc.clone();
            let metas = metas.clone();
            let selected_layer_id = selected_layer_id.clone();
            let next_layer_id = next_layer_id.clone();
            let dispatch_composition = dispatch_composition.clone();
            Callback::from(move |_| {
                let mut doc_v = (*doc).clone();
                let mut metas_v = (*metas).clone();
                let new_id = format!("layer-{}", *next_layer_id);
                next_layer_id.set(*next_layer_id + 1);
                let name = format!("Layer {}", metas_v.len() + 1);
                let entry = default_entry_like(&doc_v);
                doc_v.entries.push(entry);
                metas_v.push(LayerMeta::new(new_id.clone(), name));
                doc.set(doc_v.clone());
                metas.set(metas_v.clone());
                selected_layer_id.set(Some(new_id));
                dispatch_composition(&doc_v, &metas_v);
            })
        };
        let duplicate_layer = {
            let doc = canvas_doc.clone();
            let metas = metas.clone();
            let selected_layer_id = selected_layer_id.clone();
            let next_layer_id = next_layer_id.clone();
            let dispatch_composition = dispatch_composition.clone();
            Callback::from(move |id: String| {
                let mut doc_v = (*doc).clone();
                let mut metas_v = (*metas).clone();
                if let Some((idx, entry)) = doc_v.entries.iter().enumerate().find(|(i, _)| metas_v.get(*i).map(|m| m.id.as_str()) == Some(id.as_str())) {
                    let new_id = format!("layer-{}", *next_layer_id);
                    next_layer_id.set(*next_layer_id + 1);
                    let mut meta = metas_v[idx].clone();
                    meta.id = new_id.clone();
                    meta.name = format!("{} copy", metas_v[idx].name);
                    doc_v.entries.insert(idx + 1, entry.clone());
                    metas_v.insert(idx + 1, meta);
                    doc.set(doc_v.clone());
                    metas.set(metas_v.clone());
                    selected_layer_id.set(Some(new_id));
                    dispatch_composition(&doc_v, &metas_v);
                }
            })
        };
        let delete_layer = {
            let doc = canvas_doc.clone();
            let metas = metas.clone();
            let selected_layer_id = selected_layer_id.clone();
            let dispatch_composition = dispatch_composition.clone();
            Callback::from(move |id: String| {
                let mut doc_v = (*doc).clone();
                let mut metas_v = (*metas).clone();
                if let Some(pos) = metas_v.iter().position(|m| m.id == id) {
                    if pos < doc_v.entries.len() {
                        doc_v.entries.remove(pos);
                    }
                    metas_v.remove(pos);
                    doc.set(doc_v.clone());
                    metas.set(metas_v.clone());
                    let new_sel = metas_v.get(pos.min(metas_v.len().saturating_sub(1))).map(|m| m.id.clone());
                    selected_layer_id.set(new_sel);
                    dispatch_composition(&doc_v, &metas_v);
                }
            })
        };
        let reorder_layers = {
            let doc = canvas_doc.clone();
            let metas = metas.clone();
            let dispatch_composition = dispatch_composition.clone();
            Callback::from(move |(from, to): (usize, usize)| {
                let mut doc_v = (*doc).clone();
                let mut metas_v = (*metas).clone();
                move_item(&mut doc_v.entries, from, to);
                move_item(&mut metas_v, from, to);
                doc.set(doc_v.clone());
                metas.set(metas_v.clone());
                dispatch_composition(&doc_v, &metas_v);
            })
        };
        let toggle_visibility = {
            let metas = metas.clone();
            let doc = canvas_doc.clone();
            let size = size.clone();
            let include_label = include_label.clone();
            let dispatcher = dispatcher.clone();
            let activations = activations.clone();
            let muted = muted.clone();
            Callback::from(move |id: String| {
                let mut metas_v = (*metas).clone();
                if let Some(meta) = metas_v.iter_mut().find(|m| m.id == id) {
                    meta.visible = !meta.visible;
                    metas.set(metas_v.clone());
                    // Fire an explicit render so visibility changes reflect immediately.
                    let doc_for_render = crate::render_orchestrator::apply_activations_and_visibility(&(*doc), &metas_v, &(*activations), &(*muted));
                    let payload = crate::render_orchestrator::assemble_payload(doc_for_render, *size, *include_label);
                    dispatcher.dispatch(crate::render_dispatcher::RenderRequest::explicit(crate::render_dispatcher::RenderCause::VisibilityToggled), payload);
                }
            })
        };
        let select_layer = {
            let selected_layer_id = selected_layer_id.clone();
            Callback::from(move |id: Option<String>| selected_layer_id.set(id))
        };
        let store = CanvasStore {
            doc: canvas_doc.clone(),
            metas: metas.clone(),
            selected_id: selected_layer_id.clone(),
            add_layer,
            duplicate_layer,
            delete_layer,
            reorder_layers,
            toggle_visibility,
            select_layer,
        };
        let canvas_store_ctx = CanvasStoreContext::new(store);
        let ctx = OrchestratorContext::new(svc.clone());
        let dispatch_ctx = RenderDispatcherContext::new(dispatcher);
        return html! {
            <crate::settings::SettingsProvider>
                <crate::components::color_strip_store::ColorStripProvider>
                    <yew::ContextProvider<RestoreStatusContext> context={restore_status_ctx.clone()}>
                        <yew::ContextProvider<CanvasStoreContext> context={canvas_store_ctx}>
                            <yew::ContextProvider<OrchestratorContext> context={ctx}>
                                <yew::ContextProvider<RenderDispatcherContext> context={dispatch_ctx}>
                                    { for props.children.iter() }
                                </yew::ContextProvider<RenderDispatcherContext>>
                            </yew::ContextProvider<OrchestratorContext>>
                        </yew::ContextProvider<CanvasStoreContext>>
                    </yew::ContextProvider<RestoreStatusContext>>
                </crate::components::color_strip_store::ColorStripProvider>
            </crate::settings::SettingsProvider>
        };
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        return html! {
            <crate::settings::SettingsProvider>
                <crate::components::color_strip_store::ColorStripProvider>
                    { for props.children.iter() }
                </crate::components::color_strip_store::ColorStripProvider>
            </crate::settings::SettingsProvider>
        };
    }
}

// Add a function to validate activation values
