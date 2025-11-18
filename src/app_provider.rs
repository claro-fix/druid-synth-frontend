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
        let preset = use_state(|| pf_synth_shared::PfSynthPreset {
            label: Some("Untitled".to_string()),
            activation: pf_synth_shared::Activation::Binary { v: vec![false; 8] },
            evolution: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
            yarn: pf_synth_shared::Pair { alpha: 1.0, beta: 1.0 },
            resolution: std::num::NonZeroU32::new(1).unwrap(),
            expected_l_len: 8,
            version: 1,
        });
        let size = use_state(|| crate::core::RenderSize::Px512);
        let domain_mode_state = use_state(|| crate::core::DomainMode::HalfSdFull);
        let include_label = use_state(|| true);
        let r_bias_px = use_state(|| 0.0);
        let r_scale_px = use_state(|| 128.0);
        let cache = Rc::new(RefCell::new(crate::LruCache::new(64)));
        let object_url = use_state(|| None::<String>);
        let loading = use_state(|| false);
        let error = use_state(|| None::<String>);
        let img_decoding = use_state(|| false);
        let activations = use_state(|| vec![0.0f32; 64]);
        let muted = use_state(|| vec![false; 64]);
        let last_completed_id = Rc::new(RefCell::new(0u64));
        let orchestrator_rc = RenderOrchestrator::new_rc(
            RealClock,
            250,
            500,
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
