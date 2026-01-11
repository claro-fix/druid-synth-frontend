//! Parameters panel for PF Synth.
//!
//! Responsibilities:
//! - Hosts Evol/Yarn controls (delegated to `EvolYarnPanel`).
//! - Hosts Render Scale control (delegated to `RenderScaleSection`).
//! - Exposes an Angular Intensity (formerly Intensity C) numeric input (1..12) that is not part of the preset.
//!
//! Contract:
//! - Inputs: preset state handle, scale_px state handle, C value state handle.
//! - Outputs: debounced render trigger on changes.
//! - Validation: C input validated via `params_validation::validate_c` before state update.
use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct PfSynthParamsPanelProps {
    /// Active preset state handle (Evol/Yarn are read by child panels).
    pub preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
    /// Render trigger callback; invoked in a debounced fashion on C changes.
    pub render_trigger: Callback<crate::render_orchestrator::RenderTrigger>,
    /// Canvas width in pixels.
    pub width_px: UseStateHandle<u32>,
    /// Canvas height in pixels.
    pub height_px: UseStateHandle<u32>,
    /// Checkerboard toggle flag (canvas background styling hint).
    pub checkerboard: UseStateHandle<bool>,
    /// Angular Intensity state (1..12). Not part of the preset; lifted to parent shell.
    pub c_value: UseStateHandle<u32>,
}

#[function_component(PfSynthParamsPanel)]
pub fn pf_synth_params_panel(props: &PfSynthParamsPanelProps) -> Html {
    let c_state = props.c_value.clone();
    let toast_api = use_context::<crate::components::toast::ToastApi>();

    // Debounced render trigger used by C input updates
    let debounce = use_mut_ref(|| None::<gloo::timers::callback::Timeout>);
    let schedule_render = {
        let debounce = debounce.clone();
        let rt = props.render_trigger.clone();
        Callback::from(move |_: ()| {
            if let Some(t) = debounce.borrow_mut().take() {
                t.cancel();
            }
            let rt2 = rt.clone();
            let handle = gloo::timers::callback::Timeout::new(250, move || {
                rt2.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
            });
            *debounce.borrow_mut() = Some(handle);
        })
    };

    // Angular Intensity input handler with validation and debounced render
    let on_c_input = {
        let c_state = c_state.clone();
        let toast_api = toast_api.clone();
        let schedule_render = schedule_render.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(t) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let raw = t.value();
                if let Ok(cv) = raw.parse::<u32>() {
                    match crate::params_validation::validate_c(cv) {
                        Ok(v) => {
                            c_state.set(v);
                            schedule_render.emit(());
                        }
                        Err(msg) => {
                            if let Some(api) = toast_api.as_ref() {
                                api.add.emit(crate::components::toast::ToastRequest {
                                    message: msg.into(),
                                    action_label: None,
                                    on_action: None,
                                    kind: Some(crate::components::toast::ToastKind::Error),
                                    duration_ms: Some(2500),
                                });
                            }
                        }
                    }
                }
            }
        })
    };

    html! {
        <div class="panel column gap-3" role="region" aria-label="Parameters">
            <div class="row gap-8 items-start" aria-label="Canvas settings" role="group">
                <crate::components::canvas_settings_section::CanvasSettingsSection
                    width_px={props.width_px.clone()}
                    height_px={props.height_px.clone()}
                    checkerboard={props.checkerboard.clone()}
                    render_trigger={props.render_trigger.clone()}
                />
            </div>
            <section aria-label="Evolution & Yarn" class="column">
                <h5 class="my-0">{"Evolution & Yarn"}</h5>
                <crate::components::evolyarn_panel::EvolYarnPanel preset={props.preset.clone()} render_trigger={props.render_trigger.clone()} />
            </section>
            <section aria-label="Angular Intensity" class="column">
                <h5 class="my-0">{"Angular Intensity"}</h5>
                <div class="activation-card activation-card--grid" role="group" aria-label="Angular Intensity value editor">
                    <div class="activation-grid-rows">
                        <div class="row-coeff" data-testid="angular-intensity-coeff">
                            <input aria-label="Angular Intensity value"
                                   id="param-c"
                                   data-testid="param-c"
                                   type="text"
                                   inputmode="numeric"
                                   pattern="[0-9]*"
                                   value={format!("{}", *c_state)}
                                   oninput={on_c_input.clone()}
                                   class="coeff-input coeff-input--editable coeff-input--heading" />
                        </div>
                        <div class="row-incdec" data-testid="angular-intensity-incdec">
                            <button class="btn btn-lg btn-activ" aria-label="Increase Angular Intensity" onclick={{
                                let c_state = c_state.clone(); let schedule_render = schedule_render.clone(); Callback::from(move |_| {
                                    let cur = *c_state; if cur < 12 { c_state.set(cur + 1); schedule_render.emit(()); }
                                })
                            }} data-testid="angular-intensity-inc"><span aria-hidden="true">{"➕"}</span></button>
                            <button class="btn btn-lg btn-activ" aria-label="Decrease Angular Intensity" onclick={{
                                let c_state = c_state.clone(); let schedule_render = schedule_render.clone(); Callback::from(move |_| {
                                    let cur = *c_state; if cur > 1 { c_state.set(cur - 1); schedule_render.emit(()); }
                                })
                            }} data-testid="angular-intensity-dec"><span aria-hidden="true">{"➖"}</span></button>
                            <button class="btn btn-lg btn-activ coeff-zero-btn" aria-label="Set Angular Intensity to 1" onclick={{
                                let c_state = c_state.clone(); let schedule_render = schedule_render.clone(); Callback::from(move |_| {
                                    if *c_state != 1 { c_state.set(1); schedule_render.emit(()); }
                                })
                            }} data-testid="angular-intensity-one"><span aria-hidden="true">{"1"}</span></button>
                        </div>
                    </div>
                </div>
            </section>
        </div>
    }
}
