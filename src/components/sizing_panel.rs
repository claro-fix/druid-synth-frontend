use yew::prelude::*;
use crate::components::canvas_store::use_canvas_store;
use crate::components::render_scale_section::RenderScaleSection;
use crate::components::discrete_number_slider::DiscreteNumberSlider;
use crate::validation::{validate_c, C_MAX, C_MIN};

#[derive(Properties, PartialEq, Clone)]
pub struct SizingPanelProps {
    pub r_scale_px: UseStateHandle<f64>,
    pub c_state: UseStateHandle<u32>,
    pub render_trigger: Callback<crate::render_dispatcher::RenderRequest>,
}

#[function_component(SizingPanel)]
pub fn sizing_panel(props: &SizingPanelProps) -> Html {
    let toast_api = use_context::<crate::components::toast::ToastApi>();
    let canvas_store = use_canvas_store();

    let on_c_commit = {
        let c_state = props.c_state.clone();
        let toast_api = toast_api.clone();
        let canvas_store = canvas_store.clone();
        Callback::from(move |val: f64| {
            let c_candidate = val.round() as u32;
            if c_candidate == *c_state {
                return;
            }
            match validate_c(c_candidate) {
                Ok(c_ok) => {
                    c_state.set(c_ok);
                    if let Some(store) = canvas_store.as_ref() {
                        let mut doc = (*store.doc).clone();
                        let mut changed = false;
                        for entry in doc.entries.iter_mut() {
                            if entry.args.c != c_ok {
                                entry.args.c = c_ok;
                                changed = true;
                            }
                        }
                        if changed {
                            store.doc.set(doc);
                        }
                    }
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
        })
    };

    html! {
        <div data-testid="panel-sizing" role="region" aria-label="Sizing">
            <div class="panel panel--compact sizing-panel-scale" data-testid="panel-sizing-scale-panel" role="region" aria-label="Render Size">
                <div class="sizing-top" data-testid="panel-sizing-scale" style="display:flex; gap:var(--pfse-spacing-2); align-items:flex-start;">
                    <div class="yarn-label" aria-hidden={true.to_string()}>{"🔍"}</div>
                    <div class="sizing-scale-container" style="flex:1;">
                        <RenderScaleSection
                            r_scale_px={props.r_scale_px.clone()}
                            render_trigger={props.render_trigger.clone()}
                        />
                    </div>
                </div>
            </div>

            <div class="panel panel--compact sizing-panel-c" data-testid="panel-sizing-c-panel" role="region" aria-label="C Intensity" style="margin-top:var(--pfse-spacing-2);">
                <div class="yarn-row">
                    <label for="p-c" class="yarn-label" data-testid="panel-sizing-c">{"C"}</label>
                    <div class="yarn-slider" style="flex:1;" data-testid="p-c">
                        <DiscreteNumberSlider
                            id={Some("p-c".to_string())}
                            name={Some("p-c".to_string())}
                            aria_label={Some("Intensity C".to_string())}
                            value={*props.c_state as f64}
                            min={C_MIN as f64}
                            max={C_MAX as f64}
                            d_step={(C_MAX - C_MIN) as usize}
                            show_ratio={false}
                            show_fraction_value={false}
                            show_value_meta={false}
                            on_commit={on_c_commit}
                            d_step_options={vec![]}
                        />
                    </div>
                    <div data-testid="panel-sizing-c-value" class="yarn-value">{ format!("{}", *props.c_state) }</div>
                </div>
            </div>
        </div>
    }
}
