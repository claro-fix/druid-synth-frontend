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
    // Keep a separate baseline for scale (px) since it's not part of PfSynthPreset
    let baseline_scale_px = {
        let s = *props.scale_px;
        use_state(move || s)
    };
    let toast_api = use_context::<crate::components::toast::ToastApi>();

    // On mount, seed baseline from persistence (feature-gated helpers are safe no-ops when disabled)
    {
        let baseline = baseline.clone();
        let baseline_scale_px = baseline_scale_px.clone();
        use_effect_with((), move |_: &()| {
            // Read persisted scale px if present and valid
            if let Some(raw) = crate::persistence::get_str(crate::persistence::keys::PRESET_SCALE_PX) {
                if let Ok(px) = raw.parse::<u32>() {
                    if (12..=5600).contains(&px) {
                        baseline_scale_px.set(px);
                    }
                }
            }
            // Read persisted Evol/Yarn parts if present; if any present, override in the baseline copy
            let mut seeded = (*baseline).clone();
            let mut any = false;
            if let Some(raw) = crate::persistence::get_str(crate::persistence::keys::PRESET_EVOL_ALPHA) {
                if let Ok(v) = raw.parse::<f32>() {
                    seeded.evolution.alpha = v;
                    any = true;
                }
            }
            if let Some(raw) = crate::persistence::get_str(crate::persistence::keys::PRESET_EVOL_BETA) {
                if let Ok(v) = raw.parse::<f32>() {
                    seeded.evolution.beta = v;
                    any = true;
                }
            }
            if let Some(raw) = crate::persistence::get_str(crate::persistence::keys::PRESET_YARN_ALPHA) {
                if let Ok(v) = raw.parse::<f32>() {
                    seeded.yarn.alpha = v;
                    any = true;
                }
            }
            if let Some(raw) = crate::persistence::get_str(crate::persistence::keys::PRESET_YARN_BETA) {
                if let Ok(v) = raw.parse::<f32>() {
                    seeded.yarn.beta = v;
                    any = true;
                }
            }
            if any {
                baseline.set(seeded);
            }
            || ()
        });
    }

    let on_save_baseline = {
        let baseline = baseline.clone();
        let p = props.preset.clone();
        let scale_px = scale_px.clone();
        let baseline_scale_px = baseline_scale_px.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_e: web_sys::MouseEvent| {
            baseline.set((*p).clone());
            baseline_scale_px.set(*scale_px);
            // Persist (no-op when persistence feature is disabled)
            let snap = (*p).clone();
            crate::persistence::set_u32(crate::persistence::keys::PRESET_SCALE_PX, *scale_px);
            crate::persistence::set_f32(crate::persistence::keys::PRESET_EVOL_ALPHA, snap.evolution.alpha);
            crate::persistence::set_f32(crate::persistence::keys::PRESET_EVOL_BETA, snap.evolution.beta);
            crate::persistence::set_f32(crate::persistence::keys::PRESET_YARN_ALPHA, snap.yarn.alpha);
            crate::persistence::set_f32(crate::persistence::keys::PRESET_YARN_BETA, snap.yarn.beta);
            if let Some(api) = toast_api.as_ref() {
                api.add.emit(crate::components::toast::ToastRequest {
                    message: "Baseline saved".into(),
                    action_label: None,
                    on_action: None,
                    kind: Some(crate::components::toast::ToastKind::Info),
                    duration_ms: None,
                });
            }
        })
    };

    let on_reset_baseline = {
        let baseline = baseline.clone();
        let p = props.preset.clone();
        let baseline_scale_px = baseline_scale_px.clone();
        let scale_px = scale_px.clone();
        let render_trigger = props.render_trigger.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_e: web_sys::MouseEvent| {
            p.set((*baseline).clone());
            scale_px.set(*baseline_scale_px);
            render_trigger.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
            if let Some(api) = toast_api.as_ref() {
                api.add.emit(crate::components::toast::ToastRequest {
                    message: "Baseline restored".into(),
                    action_label: None,
                    on_action: None,
                    kind: Some(crate::components::toast::ToastKind::Info),
                    duration_ms: None,
                });
            }
        })
    };

    html! {
        <div class="panel" role="region" aria-label="Parameters" style="display:flex; flex-direction:column; gap:12px;">
            <crate::components::evolyarn_panel::EvolYarnPanel preset={props.preset.clone()} render_trigger={props.render_trigger.clone()} />
            <crate::components::render_scale_section::RenderScaleSection scale_px={scale_px.clone()} render_trigger={props.render_trigger.clone()} />
            <div role="group" aria-label="Baseline controls" style="display:flex; gap:8px;">
                <button class="btn" aria-label="Save Parameters Baseline" onclick={on_save_baseline}>{"Save Baseline"}</button>
                <button class="btn" aria-label="Reset Parameters to Baseline" onclick={on_reset_baseline}>{"Reset to Baseline"}</button>
            </div>
        </div>
    }
}
