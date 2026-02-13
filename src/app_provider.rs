use yew::prelude::*;
use std::borrow::Cow;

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
        use crate::render_dispatcher::{RenderDispatcher, RenderDispatcherContext};
        use crate::render_orchestrator::{OrchestratorContext, OrchestratorServiceRc, RealClock, RenderOrchestrator};
        use crate::components::canvas_store::{CanvasStore, CanvasStoreContext, default_entry_like, move_item};
        use crate::model::layer_meta::LayerMeta;
        use crate::validation::C_MIN;
        use std::cell::RefCell;
        use std::rc::Rc;
        let initial_preset = pf_synth_shared::PfSynthPreset {
            label: Some("Untitled".to_string()),
            activation: pf_synth_shared::Activation::Binary { v: vec![false; 8] },
            evolution: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
            yarn: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
            resolution: std::num::NonZeroU32::new(1).unwrap(),
            expected_l_len: 8,
            version: 1,
        };
        let preset = use_state(|| initial_preset.clone());
        let persisted_scale = crate::persistence::get_u32(crate::persistence::keys::DEFAULT_RENDER_PX, 512);
        let initial_size = match persisted_scale {
            512 => crate::core::RenderSize::Px512,
            700 => crate::core::RenderSize::Px700,
            1400 => crate::core::RenderSize::Px1400,
            2100 => crate::core::RenderSize::Px2100,
            2800 => crate::core::RenderSize::Px2800,
            5600 => crate::core::RenderSize::Px5600,
            v => crate::core::RenderSize::Custom(v),
        };
        let size = use_state(|| initial_size);
        // Default to full domain [-SD, SD] per canonical backend examples.
        let initial_domain_mode = crate::core::DomainMode::Custom { min: -crate::core::SD, max: crate::core::SD };
        let domain_mode_state = use_state(|| initial_domain_mode.clone());
        let include_label = use_state(|| true);
        // Initialize radius bias to zero (fixed, non-editable).
        let r_bias_px = use_state(|| crate::core::R_BIAS_PX);
        // Seed a few activation values to produce visible geometry on first render.
        let r_scale_px = use_state(|| persisted_scale as f64);
        let cache = Rc::new(RefCell::new(crate::LruCache::with_cap(48)));
        let decoded_cache = Rc::new(RefCell::new(crate::DecodedImageCache::new(6)));
        let object_url = use_state(|| None::<String>);
        let loading = use_state(|| false);
        let error = use_state(|| None::<String>);
        let img_decoding = use_state(|| false);
        let initial_activations: Vec<f32> = {
            let mut v = vec![0.0f32; 64];
            // Deterministic seeding (first 4 non-zero) purely for initial visibility; user may edit.
            v[0] = 0.0;
            v[1] = 1.0;
            v[2] = 0.0;
            v[3] = 1.0;
            v
        };
        let activations = use_state(|| initial_activations.clone());
        let initial_muted = vec![false; initial_activations.len()];
        let muted = use_state(|| initial_muted.clone());
        let canvas_doc = use_state(|| {
            crate::render_orchestrator::build_canvas_document(
                &initial_preset,
                &initial_activations,
                &initial_muted,
                &initial_domain_mode,
                crate::core::R_BIAS_PX,
                persisted_scale as f64,
                C_MIN,
                initial_size,
            )
        });
        let initial_meta = vec![LayerMeta::new("layer-1", "Layer 1")];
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
                    <yew::ContextProvider<CanvasStoreContext> context={canvas_store_ctx}>
                        <yew::ContextProvider<OrchestratorContext> context={ctx}>
                            <yew::ContextProvider<RenderDispatcherContext> context={dispatch_ctx}>
                                { for props.children.iter() }
                            </yew::ContextProvider<RenderDispatcherContext>>
                        </yew::ContextProvider<OrchestratorContext>>
                    </yew::ContextProvider<CanvasStoreContext>>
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
