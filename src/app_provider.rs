use yew::prelude::*;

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
        use crate::render_orchestrator::{OrchestratorContext, OrchestratorServiceRc, RealClock, RenderOrchestrator};
        use crate::components::canvas_store::{CanvasStore, CanvasStoreContext, default_entry_like, move_item};
        use crate::model::layer_meta::LayerMeta;
        use crate::model::echo::{EchoSpec, generate_echo_copies};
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
        let persisted_scale = crate::persistence::get_u32(crate::persistence::keys::DEFAULT_RENDER_PX, 1400);
        let initial_size = if persisted_scale <= 512 {
            crate::core::RenderSize::Px512
        } else if persisted_scale <= 700 {
            crate::core::RenderSize::Px700
        } else if persisted_scale <= 1400 {
            crate::core::RenderSize::Px1400
        } else if persisted_scale <= 2100 {
            crate::core::RenderSize::Px2100
        } else if persisted_scale <= 2800 {
            crate::core::RenderSize::Px2800
        } else {
            crate::core::RenderSize::Px5600
        };
        let size = use_state(|| initial_size);
        // Default to full domain [-SD, SD] per canonical backend examples.
        let initial_domain_mode = crate::core::DomainMode::FullSdFull;
        let domain_mode_state = use_state(|| initial_domain_mode.clone());
        let include_label = use_state(|| true);
        // Initialize radius bias from canonical constant (avoid origin degeneracy).
        let r_bias_px = use_state(|| crate::core::R_BIAS_PX);
        // Seed a few activation values to produce visible geometry on first render.
        let r_scale_px = use_state(|| persisted_scale as f64);
        let cache = Rc::new(RefCell::new(crate::LruCache::new(64)));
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
                initial_size,
            )
        });
        let initial_meta = vec![LayerMeta::new("layer-1", "Layer 1")];
        let metas = use_state(|| initial_meta);
        let selected_layer_id = use_state(|| Some(String::from("layer-1")));
        let next_layer_id = use_state(|| 2u64);
        let add_layer = {
            let doc = canvas_doc.clone();
            let metas = metas.clone();
            let selected_layer_id = selected_layer_id.clone();
            let next_layer_id = next_layer_id.clone();
            Callback::from(move |_| {
                let mut doc_v = (*doc).clone();
                let mut metas_v = (*metas).clone();
                let new_id = format!("layer-{}", *next_layer_id);
                next_layer_id.set(*next_layer_id + 1);
                let name = format!("Layer {}", metas_v.len() + 1);
                let entry = default_entry_like(&doc_v);
                doc_v.entries.push(entry);
                metas_v.push(LayerMeta::new(new_id.clone(), name));
                doc.set(doc_v);
                metas.set(metas_v);
                selected_layer_id.set(Some(new_id));
            })
        };
        let duplicate_layer = {
            let doc = canvas_doc.clone();
            let metas = metas.clone();
            let selected_layer_id = selected_layer_id.clone();
            let next_layer_id = next_layer_id.clone();
            Callback::from(move |id: String| {
                let mut doc_v = (*doc).clone();
                let mut metas_v = (*metas).clone();
                if let Some((idx, entry)) = doc_v.entries.iter().enumerate().find(|(i, _)| metas_v.get(*i).map(|m| m.id.as_str()) == Some(id.as_str())) {
                    let new_id = format!("layer-{}", *next_layer_id);
                    next_layer_id.set(*next_layer_id + 1);
                    let mut meta = LayerMeta::new(new_id.clone(), format!("{} copy", metas_v[idx].name));
                    meta.visible = metas_v[idx].visible;
                    doc_v.entries.insert(idx + 1, entry.clone());
                    metas_v.insert(idx + 1, meta);
                    doc.set(doc_v);
                    metas.set(metas_v);
                    selected_layer_id.set(Some(new_id));
                }
            })
        };
        let echo_layers = {
            let doc = canvas_doc.clone();
            let metas = metas.clone();
            let selected_layer_id = selected_layer_id.clone();
            let next_layer_id = next_layer_id.clone();
            Callback::from(move |spec: EchoSpec| {
                let selected = (*selected_layer_id).clone();
                let Some(selected_id) = selected else {
                    return;
                };
                let mut doc_v = (*doc).clone();
                let mut metas_v = (*metas).clone();
                let Some(idx) = metas_v.iter().position(|m| m.id == selected_id) else {
                    return;
                };
                if idx >= doc_v.entries.len() {
                    return;
                }
                let base_entry = doc_v.entries[idx].clone();
                let base_meta = metas_v[idx].clone();
                let (entries, new_metas, next_id_seed) = generate_echo_copies(&base_entry, &base_meta, &spec, *next_layer_id);
                if entries.is_empty() {
                    return;
                }
                let insert_at = idx + 1;
                let last_new_id = new_metas.last().map(|m| m.id.clone());
                for (offset, entry) in entries.into_iter().enumerate() {
                    doc_v.entries.insert(insert_at + offset, entry);
                }
                for (offset, meta) in new_metas.into_iter().enumerate() {
                    metas_v.insert(insert_at + offset, meta);
                }
                next_layer_id.set(next_id_seed);
                if let Some(id) = last_new_id {
                    selected_layer_id.set(Some(id));
                }
                doc.set(doc_v);
                metas.set(metas_v);
            })
        };
        let delete_layer = {
            let doc = canvas_doc.clone();
            let metas = metas.clone();
            let selected_layer_id = selected_layer_id.clone();
            Callback::from(move |id: String| {
                let mut doc_v = (*doc).clone();
                let mut metas_v = (*metas).clone();
                if let Some(pos) = metas_v.iter().position(|m| m.id == id) {
                    if pos < doc_v.entries.len() {
                        doc_v.entries.remove(pos);
                    }
                    metas_v.remove(pos);
                    doc.set(doc_v);
                    metas.set(metas_v.clone());
                    let new_sel = metas_v.get(pos.min(metas_v.len().saturating_sub(1))).map(|m| m.id.clone());
                    selected_layer_id.set(new_sel);
                }
            })
        };
        let reorder_layers = {
            let doc = canvas_doc.clone();
            let metas = metas.clone();
            Callback::from(move |(from, to): (usize, usize)| {
                let mut doc_v = (*doc).clone();
                let mut metas_v = (*metas).clone();
                move_item(&mut doc_v.entries, from, to);
                move_item(&mut metas_v, from, to);
                doc.set(doc_v);
                metas.set(metas_v);
            })
        };
        let toggle_visibility = {
            let metas = metas.clone();
            Callback::from(move |id: String| {
                let mut metas_v = (*metas).clone();
                if let Some(meta) = metas_v.iter_mut().find(|m| m.id == id) {
                    meta.visible = !meta.visible;
                    metas.set(metas_v);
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
            echo_layers,
            delete_layer,
            reorder_layers,
            toggle_visibility,
            select_layer,
        };
        let canvas_store_ctx = CanvasStoreContext::new(store);
        let last_completed_id = Rc::new(RefCell::new(0u64));
        let orchestrator_rc = RenderOrchestrator::new_rc(
            RealClock,
            250,
            500,
            canvas_doc,
            metas,
            preset,
            size,
            domain_mode_state,
            include_label,
            r_bias_px,
            r_scale_px,
            cache,
            object_url,
            loading,
            error,
            img_decoding,
            activations,
            muted,
            last_completed_id,
            None,
        );
        let svc: Rc<dyn crate::render_orchestrator::OrchestratorService> = Rc::new(OrchestratorServiceRc::new(orchestrator_rc));
        let ctx = OrchestratorContext::new(svc);
        return html! {
            <crate::settings::SettingsProvider>
                <yew::ContextProvider<CanvasStoreContext> context={canvas_store_ctx}>
                    <yew::ContextProvider<OrchestratorContext> context={ctx}>
                        { for props.children.iter() }
                    </yew::ContextProvider<OrchestratorContext>>
                </yew::ContextProvider<CanvasStoreContext>>
            </crate::settings::SettingsProvider>
        };
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        return html! {
            <crate::settings::SettingsProvider>
                { for props.children.iter() }
            </crate::settings::SettingsProvider>
        };
    }
}
