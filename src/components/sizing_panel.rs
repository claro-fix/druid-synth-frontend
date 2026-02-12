use yew::prelude::*;
use crate::components::render_scale_section::RenderScaleSection;
use web_sys::HtmlInputElement;

#[derive(Properties, PartialEq, Clone)]
pub struct SizingPanelProps {
    pub scale_px_state: UseStateHandle<u32>,
    pub width_px_state: UseStateHandle<u32>,
    pub height_px_state: UseStateHandle<u32>,
    pub c_state: UseStateHandle<u32>,
    pub render_trigger: Callback<crate::render_dispatcher::RenderRequest>,
}

#[function_component(SizingPanel)]
pub fn sizing_panel(props: &SizingPanelProps) -> Html {
    let toast_api = use_context::<crate::components::toast::ToastApi>();
    // Debounce for render scheduling (250ms)
    let debounce = use_mut_ref(|| None::<gloo::timers::callback::Timeout>);
    let schedule_render = {
        let debounce = debounce.clone();
        let rt = props.render_trigger.clone();
        Callback::from(move |_| {
            if let Some(t) = debounce.borrow_mut().take() {
                t.cancel();
            }
            let rt2 = rt.clone();
            *debounce.borrow_mut() = Some(gloo::timers::callback::Timeout::new(250, move || {
                rt2.emit(crate::render_dispatcher::RenderRequest::auto(crate::render_dispatcher::RenderCause::CompositionChanged));
            }));
        })
    };

    let on_c_change = {
        let c_state = props.c_state.clone();
        let schedule_render = schedule_render.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                if let Ok(val) = el.value().parse::<u32>() {
                    match crate::validation::validate_c(val) {
                        Ok(c_ok) => {
                            c_state.set(c_ok);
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
        <div class="panel panel--compact sizing-panel" data-testid="panel-sizing" role="region" aria-label="Sizing">
            <div class="sizing-top" data-testid="panel-sizing-scale" style="display:flex; gap:var(--pfse-spacing-2); align-items:flex-start;">
                <div class="yarn-label" aria-hidden={true.to_string()}>{"🔍"}</div>
                <div class="sizing-scale-container" style="flex:1;">
                    <RenderScaleSection
                        scale_px={props.scale_px_state.clone()}
                        width_px={props.width_px_state.clone()}
                        height_px={props.height_px_state.clone()}
                        render_trigger={props.render_trigger.clone()}
                    />
                </div>
            </div>

            <div class="yarn-row" style="margin-top:var(--pfse-spacing-2);">
                <label for="p-c" class="yarn-label" data-testid="panel-sizing-c">{"C"}</label>
                <div class="yarn-slider" style="flex:1;">
                    <input id="p-c" data-testid="p-c" type="number" min="1" max="12" step="1" value={format!("{}", *props.c_state)} oninput={on_c_change} />
                </div>
                <div data-testid="panel-sizing-c-value" class="yarn-value">{ format!("{}", *props.c_state) }</div>
            </div>
        </div>
    }
}
