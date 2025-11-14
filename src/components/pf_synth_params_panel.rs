use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct PfSynthParamsPanelProps {
    pub preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
    pub render_trigger: Callback<crate::render_orchestrator::RenderTrigger>,
    pub scale_px: UseStateHandle<u32>,
}

#[function_component(PfSynthParamsPanel)]
pub fn pf_synth_params_panel(props: &PfSynthParamsPanelProps) -> Html {
    // Local state for scale px; default from persistence or fallback 1400
    let scale_px = props.scale_px.clone();
    let baseline = use_state(|| (*props.preset).clone());
    let toast_api = use_context::<crate::components::toast::ToastApi>();

    let on_save_baseline = {
        let baseline = baseline.clone();
        let p = props.preset.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_e: web_sys::MouseEvent| {
            baseline.set((*p).clone());
            if let Some(api) = toast_api.as_ref() { api.add.emit(crate::components::toast::ToastRequest { message: "Baseline saved".into(), action_label: None, on_action: None, kind: Some(crate::components::toast::ToastKind::Info), duration_ms: None }); }
        })
    };

    let on_reset_baseline = {
        let baseline = baseline.clone();
        let p = props.preset.clone();
        let render_trigger = props.render_trigger.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_e: web_sys::MouseEvent| {
            p.set((*baseline).clone());
            render_trigger.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
            if let Some(api) = toast_api.as_ref() { api.add.emit(crate::components::toast::ToastRequest { message: "Baseline restored".into(), action_label: None, on_action: None, kind: Some(crate::components::toast::ToastKind::Info), duration_ms: None }); }
        })
    };

    html! {
        <div class="panel" role="region" aria-label="Parameters" style="display:flex; flex-direction:column; gap:12px;">
            <crate::components::evolyarn_panel::EvolYarnPanel preset={props.preset.clone()} render_trigger={props.render_trigger.clone()} />
            <crate::components::render_scale_section::RenderScaleSection scale_px={scale_px.clone()} render_trigger={props.render_trigger.clone()} />
            <div role="group" aria-label="Baseline controls" style="display:flex; gap:8px;">
                <button class="btn" onclick={on_save_baseline}>{"Save Baseline"}</button>
                <button class="btn" onclick={on_reset_baseline}>{"Reset to Baseline"}</button>
            </div>
        </div>
    }
}
