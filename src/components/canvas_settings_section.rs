use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct CanvasSettingsSectionProps {
    pub width_px: UseStateHandle<u32>,
    pub height_px: UseStateHandle<u32>,
    pub checkerboard: UseStateHandle<bool>,
    pub render_trigger: Callback<crate::render_orchestrator::RenderTrigger>,
}

const MIN_SIZE: u32 = crate::scale_validation::SCALE_MIN;
const MAX_SIZE: u32 = crate::scale_validation::SCALE_MAX;
const PRESETS: &[u32] = &[256, 512, 768, 1024, 1400, 1920, 2560, 3840];

#[function_component(CanvasSettingsSection)]
pub fn canvas_settings_section(props: &CanvasSettingsSectionProps) -> Html {
    let toast_api = use_context::<crate::components::toast::ToastApi>();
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
                rt2.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
            }));
        })
    };

    let width_raw = use_state(|| props.width_px.to_string());
    let height_raw = use_state(|| props.height_px.to_string());
    let error_msg = use_state(|| None::<String>);

    let update_dimension = {
        let width_px = props.width_px.clone();
        let height_px = props.height_px.clone();
        let error_msg = error_msg.clone();
        let toast_api = toast_api.clone();
        let schedule_render = schedule_render.clone();
        let width_raw = width_raw.clone();
        let height_raw = height_raw.clone();
        move |which: &'static str, raw: String| {
            let parsed = crate::scale_validation::validate_scale(&raw, MIN_SIZE, MAX_SIZE);
            match parsed {
                Ok(v) => {
                    error_msg.set(None);
                    match which {
                        "w" => {
                            if *width_px != v {
                                width_px.set(v);
                                schedule_render.emit(());
                            }
                            width_raw.set(v.to_string());
                        }
                        _ => {
                            if *height_px != v {
                                height_px.set(v);
                                schedule_render.emit(());
                            }
                            height_raw.set(v.to_string());
                        }
                    }
                }
                Err(err) => {
                    let msg = match err {
                        crate::scale_validation::ScaleValidationError::Empty => "Enter a size".to_string(),
                        crate::scale_validation::ScaleValidationError::NonNumeric => "Invalid number".to_string(),
                        crate::scale_validation::ScaleValidationError::OutOfRange(_, _) => format!("Range {}..{} px", MIN_SIZE, MAX_SIZE),
                    };
                    error_msg.set(Some(msg.clone()));
                    if let Some(api) = toast_api.as_ref() {
                        api.add.emit(crate::components::toast::ToastRequest {
                            message: msg,
                            action_label: None,
                            on_action: None,
                            kind: Some(crate::components::toast::ToastKind::Error),
                            duration_ms: Some(1600),
                        });
                    }
                }
            }
        }
    };

    let on_width_input = {
        let update_dimension = update_dimension.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                update_dimension("w", inp.value());
            }
        })
    };
    let on_height_input = {
        let update_dimension = update_dimension.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                update_dimension("h", inp.value());
            }
        })
    };

    let on_preset = {
        let width_px = props.width_px.clone();
        let height_px = props.height_px.clone();
        let width_raw = width_raw.clone();
        let height_raw = height_raw.clone();
        let error_msg = error_msg.clone();
        let schedule_render = schedule_render.clone();
        Callback::from(move |e: Event| {
            if let Some(sel) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                if let Ok(px) = sel.value().parse::<u32>() {
                    error_msg.set(None);
                    if *width_px != px {
                        width_px.set(px);
                    }
                    if *height_px != px {
                        height_px.set(px);
                    }
                    width_raw.set(px.to_string());
                    height_raw.set(px.to_string());
                    schedule_render.emit(());
                }
            }
        })
    };

    let on_toggle_checkerboard = {
        let checker = props.checkerboard.clone();
        Callback::from(move |_| checker.set(!*checker))
    };

    html! {
        <section class="panel-section" data-testid="canvas-settings" aria-labelledby="canvas-settings-label">
            <header id="canvas-settings-label" class="section-heading">{"Canvas"}</header>
            <div class="controls-group" role="group" aria-label="Canvas size presets">
                <label class="label" for="canvas-size-select">{"Preset"}</label>
                <select id="canvas-size-select" class="input input--select" onchange={on_preset} data-testid="canvas-size-select" aria-label="Canvas size preset">
                    { for PRESETS.iter().map(|px| html!{ <option value={px.to_string()} selected={*px == props.width_px.min(*props.height_px)}>{ format!("{} px", px) }</option> }) }
                </select>
            </div>
            <div class="controls-group" role="group" aria-label="Canvas dimensions">
                <label class="label">{"Width"}</label>
                <input class={classes!("input","input--numeric", if error_msg.is_some(){"input--invalid"} else {""})} type="text" value={(*width_raw).clone()} oninput={on_width_input} aria-label="Canvas width (px)" aria-invalid={error_msg.is_some().to_string()} placeholder={format!("{}..{}", MIN_SIZE, MAX_SIZE)} />
                <label class="label">{"Height"}</label>
                <input class={classes!("input","input--numeric", if error_msg.is_some(){"input--invalid"} else {""})} type="text" value={(*height_raw).clone()} oninput={on_height_input} aria-label="Canvas height (px)" aria-invalid={error_msg.is_some().to_string()} placeholder={format!("{}..{}", MIN_SIZE, MAX_SIZE)} />
                { if let Some(msg) = error_msg.as_ref() { html!{ <span class="field-error visible" role="status" aria-live="polite">{msg}</span> } } else { html!{} } }
            </div>
            <div class="controls-group" role="group" aria-label="Canvas options">
                <label class="row items-center gap-2">
                    <input type="checkbox" checked={*props.checkerboard} onclick={on_toggle_checkerboard} data-testid="canvas-checkerboard" />
                    <span class="label">{"Checkerboard background"}</span>
                </label>
                <span class="hint">{"Rendering stays square: min(width,height) is used."}</span>
            </div>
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
}
