//! PF Synth parameters panel.
//!
//! Responsibilities
//! - Delegates render size selection to `RenderScaleSection`.
//! - Delegates Evol/Yarn sliders to `EvolYarnPanel`.
//! - Exposes Angular Intensity (C) input with validation and debounced render scheduling.
//!
//! Contract
//! - Inputs: preset state, render trigger, render scale state (px), canvas size state (width/height), checkerboard flag, and Angular Intensity state (1..12).
//! - Behaviour: validates C via `params_validation::validate_c`; schedules auto render (CompositionChanged) after 250 ms of idle time.

use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct PfSynthParamsPanelProps {
    pub preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
    pub render_trigger: Callback<crate::render_dispatcher::RenderRequest>,
    pub scale_px: UseStateHandle<u32>,
    pub width_px: UseStateHandle<u32>,
    pub height_px: UseStateHandle<u32>,
    pub orientation: UseStateHandle<crate::components::canvas_settings_section::Orientation>,
    pub aspect_value: UseStateHandle<String>,
    pub ratio_locked: UseStateHandle<bool>,
    pub checkerboard: UseStateHandle<bool>,
    pub c_value: UseStateHandle<u32>,
    pub show_canvas_and_render_size: bool,
}

#[function_component(PfSynthParamsPanel)]
pub fn pf_synth_params_panel(props: &PfSynthParamsPanelProps) -> Html {
    let c_state = props.c_value.clone();
    let toast_api = use_context::<crate::components::toast::ToastApi>();

    // Debounce for Angular Intensity updates to avoid rapid render churn.
    let debounce = use_mut_ref(|| None::<gloo::timers::callback::Timeout>);
    let schedule_render = {
        let debounce = debounce.clone();
        let rt = props.render_trigger.clone();
        Callback::from(move |_: ()| {
            if let Some(t) = debounce.borrow_mut().take() {
                t.cancel();
            }
            let rt2 = rt.clone();
            *debounce.borrow_mut() = Some(gloo::timers::callback::Timeout::new(250, move || {
                rt2.emit(crate::render_dispatcher::RenderRequest::auto(crate::render_dispatcher::RenderCause::CompositionChanged));
            }));
        })
    };

    let on_c_input = {
        let c_state = c_state.clone();
        let toast_api = toast_api.clone();
        let schedule_render = schedule_render.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(raw) = inp.value().parse::<u32>() {
                    match crate::params_validation::validate_c(raw) {
                        Ok(valid) => {
                            if *c_state != valid {
                                c_state.set(valid);
                                schedule_render.emit(());
                            }
                        }
                        Err(msg) => {
                            if let Some(api) = toast_api.as_ref() {
                                api.add.emit(crate::components::toast::ToastRequest {
                                    message: msg.into(),
                                    action_label: None,
                                    on_action: None,
                                    kind: Some(crate::components::toast::ToastKind::Error),
                                    duration_ms: Some(2200),
                                });
                            }
                        }
                    }
                }
            }
        })
    };

    let on_increment = {
        let c_state = c_state.clone();
        let schedule_render = schedule_render.clone();
        Callback::from(move |_| {
            let cur = *c_state;
            if cur < 12 {
                c_state.set(cur + 1);
                schedule_render.emit(());
            }
        })
    };

    let on_decrement = {
        let c_state = c_state.clone();
        let schedule_render = schedule_render.clone();
        Callback::from(move |_| {
            let cur = *c_state;
            if cur > 1 {
                c_state.set(cur - 1);
                schedule_render.emit(());
            }
        })
    };

    html! {
        <div class="stack-12" data-testid="pf-synth-params-panel" aria-label="PF Synth parameters" role="group">
            { if props.show_canvas_and_render_size {
                html! {
                    <>
                        <crate::components::canvas_settings_section::CanvasSettingsSection
                            width_px={props.width_px.clone()}
                            height_px={props.height_px.clone()}
                            orientation={props.orientation.clone()}
                            aspect_value={props.aspect_value.clone()}
                            ratio_locked={props.ratio_locked.clone()}
                            checkerboard={props.checkerboard.clone()}
                            render_trigger={props.render_trigger.clone()}
                        />

                        <crate::components::render_scale_section::RenderScaleSection
                            scale_px={props.scale_px.clone()}
                            render_trigger={props.render_trigger.clone()}
                        />
                    </>
                }
            } else { html!{} } }

            <section aria-label="Evolution & Yarn" class="column">
                <h5 class="my-0">{"Evolution & Yarn"}</h5>
                <crate::components::evolyarn_panel::EvolYarnPanel
                    preset={props.preset.clone()}
                    render_trigger={props.render_trigger.clone()}
                />
            </section>

            <section aria-label="Angular Intensity" class="column">
                <h5 class="my-0">{"Angular Intensity"}</h5>
                <div class="activation-card activation-card--grid" role="group" aria-label="Angular Intensity value editor">
                    <div class="activation-grid-rows">
                        <div class="row-coeff" data-testid="angular-intensity-coeff">
                            <input
                                aria-label="Angular Intensity value"
                                id="param-c"
                                data-testid="param-c"
                                type="number"
                                min="1"
                                max="12"
                                step="1"
                                value={format!("{}", *c_state)}
                                oninput={on_c_input.clone()}
                                class="coeff-input coeff-input--editable coeff-input--heading"
                            />
                        </div>
                        <div class="row-incdec" data-testid="angular-intensity-incdec">
                            <button class="btn btn-lg btn-activ" aria-label="Increase Angular Intensity" onclick={on_increment.clone()} data-testid="angular-intensity-inc">
                                <span aria-hidden="true">{"➕"}</span>
                            </button>
                            <button class="btn btn-lg btn-activ" aria-label="Decrease Angular Intensity" onclick={on_decrement.clone()} data-testid="angular-intensity-dec">
                                <span aria-hidden="true">{"➖"}</span>
                            </button>
                            <button class="btn btn-lg btn-activ coeff-zero-btn" aria-label="Reset Angular Intensity to 1" onclick={{
                                let c_state = c_state.clone();
                                let schedule_render = schedule_render.clone();
                                Callback::from(move |_| {
                                    if *c_state != 1 {
                                        c_state.set(1);
                                        schedule_render.emit(());
                                    }
                                })
                            }} data-testid="angular-intensity-one">
                                <span aria-hidden="true">{"1"}</span>
                            </button>
                        </div>
                    </div>
                </div>
            </section>
        </div>
    }
}
