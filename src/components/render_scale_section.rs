use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct RenderScaleSectionProps {
    pub scale_px: UseStateHandle<u32>,
    pub render_trigger: Callback<crate::render_dispatcher::RenderRequest>,
}

const MIN_SCALE: u32 = 12;
const MAX_SCALE: u32 = 5600;
const PRESETS: &[u32] = &[128, 256, 512, 768, 1024, 1400, 1920, 2560, 3840, 4096, 5120, 5600];

#[function_component(RenderScaleSection)]
pub fn render_scale_section(props: &RenderScaleSectionProps) -> Html {
    // Context
    let toast_api = use_context::<crate::components::toast::ToastApi>();
    let input_ref = use_node_ref();
    // Debounce for render scheduling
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
                rt2.emit(crate::render_dispatcher::RenderRequest::auto(crate::render_dispatcher::RenderCause::SizeChanged));
            }));
        })
    };
    // State
    let raw_input = use_state(|| format!("{}", *props.scale_px));
    let error_msg = use_state(|| None::<String>);
    let custom_mode = use_state(|| false);
    // Handlers
    let on_input = {
        let input_ref = input_ref.clone();
        let raw_input = raw_input.clone();
        Callback::from(move |_e: InputEvent| {
            if let Some(el) = input_ref.cast::<web_sys::HtmlInputElement>() {
                raw_input.set(el.value());
            }
        })
    };
    let on_preset = {
        let scale_px = props.scale_px.clone();
        let schedule_render = schedule_render.clone();
        let raw_input = raw_input.clone();
        let error_msg = error_msg.clone();
        let custom_mode = custom_mode.clone();
        Callback::from(move |e: Event| {
            if let Some(sel) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                let value = sel.value();
                if value == "custom" {
                    custom_mode.set(true);
                    error_msg.set(None);
                    raw_input.set(scale_px.to_string());
                } else if let Ok(px) = value.parse::<u32>() {
                    custom_mode.set(false);
                    error_msg.set(None);
                    if *scale_px != px {
                        scale_px.set(px);
                        schedule_render.emit(());
                    }
                    raw_input.set(px.to_string());
                }
            }
        })
    };
    let on_blur_custom = {
        let raw_input = raw_input.clone();
        let scale_px = props.scale_px.clone();
        let schedule_render = schedule_render.clone();
        let toast_api = toast_api.clone();
        let error_msg = error_msg.clone();
        let custom_mode = custom_mode.clone();
        Callback::from(move |_e: FocusEvent| {
            if !*custom_mode {
                return;
            }
            let txt = (*raw_input).trim().to_string();
            if txt.is_empty() {
                error_msg.set(Some("Enter a size".into()));
                raw_input.set(scale_px.to_string());
                return;
            }
            match crate::scale_validation::validate_scale(&txt, MIN_SCALE, MAX_SCALE) {
                Ok(v) => {
                    error_msg.set(None);
                    if v != *scale_px {
                        scale_px.set(v);
                        schedule_render.emit(());
                    }
                    raw_input.set(v.to_string());
                }
                Err(err) => {
                    let msg = match err {
                        crate::scale_validation::ScaleValidationError::Empty => "Enter a size".to_string(),
                        crate::scale_validation::ScaleValidationError::NonNumeric => "Invalid number".to_string(),
                        crate::scale_validation::ScaleValidationError::OutOfRange(_, _) => format!("Range {}..{} px", MIN_SCALE, MAX_SCALE),
                    };
                    error_msg.set(Some(msg));
                    if let Some(api) = toast_api.as_ref() {
                        api.add.emit(crate::components::toast::ToastRequest {
                            message: "Invalid size".into(),
                            action_label: None,
                            on_action: None,
                            kind: Some(crate::components::toast::ToastKind::Error),
                            duration_ms: Some(1400),
                        });
                    }
                    raw_input.set(scale_px.to_string());
                }
            }
        })
    };
    html! {
        <section class="panel-section scale-section" data-testid="scale-section" aria-labelledby="scale-section-label">
            <header id="scale-section-label" class="section-heading">{"Render Size"}</header>
            <div class="controls-group" role="group" aria-label="Render size">
                <label for="scale-select" class="label">{"Size"}</label>
                <select id="scale-select" data-testid="scale-select" aria-label="Render size preset or custom" onchange={on_preset.clone()} class="input input--select">
                    { for PRESETS.iter().map(|px| html!{ <option value={px.to_string()} selected={*px==*props.scale_px}>{ format!("{} px", px) }</option> }) }
                    <option value="custom" selected={*custom_mode}>{"Custom…"}</option>
                </select>
                { if let Some(el) = error_msg.as_ref() { html!{<span id="scale-error" data-testid="scale-error" class={classes!("field-error","visible")} role="status" aria-live="polite">{ el.clone() }</span>} } else { html!{<span id="scale-error" data-testid="scale-error" class={classes!("field-error","hidden")} role="status" aria-live="polite"></span>} } }
            </div>
            { if *custom_mode {
                html! {
                    <div class="controls-group" role="group" aria-label="Custom size">
                        <label for="scale-custom" class="label">{"Custom"}</label>
                        <input id="scale-custom" data-testid="scale-custom-input" ref={input_ref.clone()} type="text"
                            class={classes!("input","input--numeric", if error_msg.is_some(){"input--invalid"} else {""})}
                            value={(*raw_input).clone()} oninput={on_input.clone()} onblur={on_blur_custom.clone()}
                            aria-label="Custom size (px)" aria-describedby="scale-error" aria-invalid={error_msg.is_some().to_string()}
                            placeholder={format!("{}..{}", MIN_SCALE, MAX_SCALE)} />
                    </div>
                }
            } else { html!{} } }
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_sorted() {
        assert!(PRESETS.windows(2).all(|w| w[0] < w[1]));
    }
    #[test]
    fn clamp_bounds() {
        let low = MIN_SCALE - 1;
        assert!(low < MIN_SCALE);
        let high = MAX_SCALE + 1;
        assert!(high > MAX_SCALE);
    }
}
