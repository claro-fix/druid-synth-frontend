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
        let last_completed_id = Rc::new(RefCell::new(0u64));
        let orchestrator_rc = RenderOrchestrator::new_rc(
            RealClock,
            250,
            500,
            canvas_doc,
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
                <yew::ContextProvider<OrchestratorContext> context={ctx}>
                    { for props.children.iter() }
                </yew::ContextProvider<OrchestratorContext>>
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
