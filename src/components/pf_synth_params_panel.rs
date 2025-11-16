//! Parameters panel for PF Synth.
//!
//! Responsibilities:
//! - Hosts Evol/Yarn controls (delegated to `EvolYarnPanel`).
//! - Hosts Render Scale control (delegated to `RenderScaleSection`).
//! - Exposes an Intensity C numeric input (1..12) that is not part of the preset.
//! - Surfaces Baseline Save/Reset via lifted callbacks; no persistence performed here.
//!
//! Contract:
//! - Inputs: preset state handle, scale_px state handle, C value state handle.
//! - Outputs: debounced render trigger on changes; baseline callbacks invoked as-is.
//! - Validation: C input validated via `params_validation::validate_c` before state update.
use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct PfSynthParamsPanelProps {
    /// Active preset state handle (Evol/Yarn are read by child panels).
    pub preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
    /// Render trigger callback; invoked in a debounced fashion on C changes.
    pub render_trigger: Callback<crate::render_orchestrator::RenderTrigger>,
    /// Render scale in pixels (delegated subpanel controls it; mirrored here for consistency).
    pub scale_px: UseStateHandle<u32>,
    /// Intensity C state (1..12). Not part of the preset; lifted to parent shell.
    pub c_value: UseStateHandle<u32>,
    /// Save current parameters as baseline (parent handles serialization/persistence).
    pub on_save_baseline: Callback<()>,
    /// Reset state to previously saved baseline.
    pub on_reset_baseline: Callback<()>,
}

#[function_component(PfSynthParamsPanel)]
pub fn pf_synth_params_panel(props: &PfSynthParamsPanelProps) -> Html {
    let scale_px = props.scale_px.clone();
    let c_state = props.c_value.clone();
    let toast_api = use_context::<crate::components::toast::ToastApi>();

    // Debounced render trigger used by C input updates
    let debounce = use_mut_ref(|| None::<gloo::timers::callback::Timeout>);
    let schedule_render = {
        let debounce = debounce.clone();
        let rt = props.render_trigger.clone();
        Callback::from(move |_: ()| {
            if let Some(t) = debounce.borrow_mut().take() { t.cancel(); }
            let rt2 = rt.clone();
            let handle = gloo::timers::callback::Timeout::new(250, move || {
                rt2.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
            });
            *debounce.borrow_mut() = Some(handle);
        })
    };

    // Intensity C input handler with validation and debounced render
    let on_c_input = {
        let c_state = c_state.clone();
        let toast_api = toast_api.clone();
        let schedule_render = schedule_render.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(t) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let raw = t.value();
                if let Ok(cv) = raw.parse::<u32>() {
                    match crate::params_validation::validate_c(cv) {
                        Ok(v) => { c_state.set(v); schedule_render.emit(()); }
                        Err(msg) => {
                            if let Some(api) = toast_api.as_ref() {
                                api.add.emit(crate::components::toast::ToastRequest {
                                    message: msg.into(), action_label: None, on_action: None,
                                    kind: Some(crate::components::toast::ToastKind::Error), duration_ms: Some(2500)
                                });
                            }
                        }
                    }
                }
            }
        })
    };

    html! {
        <div class="panel" role="region" aria-label="Parameters" style="display:flex; flex-direction:column; gap:12px;">
            <crate::components::evolyarn_panel::EvolYarnPanel preset={props.preset.clone()} render_trigger={props.render_trigger.clone()} />
            <crate::components::render_scale_section::RenderScaleSection scale_px={scale_px.clone()} render_trigger={props.render_trigger.clone()} />
            <div role="group" aria-label="Intensity C" class="row cols-center">
                <label for="param-c" class="label-xs">{"C"}</label>
                <input id="param-c" data-testid="param-c" type="number" min="1" max="12" step="1" value={format!("{}", *c_state)} oninput={on_c_input} class="input-lg" />
            </div>
            <div role="group" aria-label="Baseline controls" style="display:flex; gap:8px;">
                <button class="btn" aria-label="Save Parameters Baseline" onclick={
                    let cb = props.on_save_baseline.clone();
                    Callback::from(move |_e: web_sys::MouseEvent| cb.emit(()))
                }>{"Save Baseline"}</button>
                <button class="btn" aria-label="Reset Parameters to Baseline" onclick={
                    let cb = props.on_reset_baseline.clone();
                    Callback::from(move |_e: web_sys::MouseEvent| cb.emit(()))
                }>{"Reset to Baseline"}</button>
            </div>
        </div>
    }
}
