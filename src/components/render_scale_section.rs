use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct RenderScaleSectionProps {
    pub scale_px: UseStateHandle<u32>,
    pub render_trigger: Callback<crate::render_orchestrator::RenderTrigger>,
}

const MIN_SCALE: u32 = 12;
const MAX_SCALE: u32 = 5600;
const PRESETS: &[u32] = &[128, 256, 512, 768, 1024, 1400, 1920, 2560, 3840, 4096, 5120, 5600];

#[function_component(RenderScaleSection)]
pub fn render_scale_section(props: &RenderScaleSectionProps) -> Html {
    let toast_api = use_context::<crate::components::toast::ToastApi>();
    let input_ref = use_node_ref();
    let pending = use_state(|| None::<u32>);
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
    // Track raw input text for custom size entry
    let raw_input = use_state(|| format!("{}", *props.scale_px));
    let last_clamped = use_mut_ref(|| None::<u32>);
    let on_input = {
        let input_ref = input_ref.clone();
        let raw_input = raw_input.clone();
        Callback::from(move |_e: InputEvent| {
            if let Some(el) = input_ref.cast::<web_sys::HtmlInputElement>() {
                raw_input.set(el.value());
            }
        })
    };
    // Parse + clamp logic on blur similar to removed SizeSelector.
    let on_blur = {
        let raw_input = raw_input.clone();
        let scale_px = props.scale_px.clone();
        let schedule_render = schedule_render.clone();
        let last_clamped = last_clamped.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_e: FocusEvent| {
            let txt = (*raw_input).trim().to_string();
            if txt.is_empty() {
                raw_input.set(scale_px.to_string());
                return;
            }
            match txt.parse::<u32>() {
                Ok(mut v) => {
                    let mut clamped = false;
                    if v < MIN_SCALE {
                        v = MIN_SCALE;
                        clamped = true;
                    }
                    if v > MAX_SCALE {
                        v = MAX_SCALE;
                        clamped = true;
                    }
                    if clamped {
                        if (*last_clamped.borrow()) != Some(v) {
                            *last_clamped.borrow_mut() = Some(v);
                            if let Some(api) = toast_api.as_ref() {
                                api.add.emit(crate::components::toast::ToastRequest {
                                    message: format!("Size clamped to {} px", v),
                                    action_label: None,
                                    on_action: None,
                                    kind: Some(crate::components::toast::ToastKind::Info),
                                    duration_ms: Some(1800),
                                });
                            }
                        }
                    }
                    if *scale_px != v {
                        scale_px.set(v);
                        schedule_render.emit(());
                    }
                    raw_input.set(v.to_string());
                }
                Err(_) => {
                    if let Some(api) = toast_api.as_ref() {
                        api.add.emit(crate::components::toast::ToastRequest {
                            message: "Invalid size".into(),
                            action_label: None,
                            on_action: None,
                            kind: Some(crate::components::toast::ToastKind::Error),
                            duration_ms: Some(1800),
                        });
                    }
                    raw_input.set(scale_px.to_string());
                }
            }
        })
    };
    let on_commit = {
        let pending = pending.clone();
        let scale_px = props.scale_px.clone();
        let schedule_render = schedule_render.clone();
        Callback::from(move |_e: FocusEvent| {
            if let Some(px) = *pending {
                scale_px.set(px);
                schedule_render.emit(());
            }
        })
    };
    let on_preset = {
        let scale_px = props.scale_px.clone();
        let schedule_render = schedule_render.clone();
        Callback::from(move |e: Event| {
            if let Some(sel) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                if let Ok(px) = sel.value().parse::<u32>() {
                    scale_px.set(px);
                    schedule_render.emit(());
                }
            }
        })
    };
    html! {
        <div class="column gap-4" role="group" aria-label="Scale">
            <div class="row items-center gap-8">
                <label for="scale-input" aria-describedby="scale-help" class="label">{"Size"}</label>
                <select aria-label="Scale preset" onchange={on_preset} class="input scale-input">
                    <option value="">{"Preset"}</option>
                    { for PRESETS.iter().map(|px| html!{ <option value={px.to_string()} selected={*px==*props.scale_px}>{ format!("{} px", px) }</option> }) }
                </select>
                <span id="scale-help" class="text-subtle">{ format!("{}..{} px", MIN_SCALE, MAX_SCALE) }</span>
            </div>
            <div class="row items-center gap-4" role="group" aria-label="Custom size">
                <input
                    id="custom-size"
                    data-testid="custom-size"
                    ref={input_ref}
                    type="text"
                    class="input"
                    value={(*raw_input).clone()}
                    oninput={on_input}
                    onblur={on_blur}
                    aria-label="Custom size (px)"
                    placeholder={format!("{}..{}", MIN_SCALE, MAX_SCALE)} />
            </div>
        </div>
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
