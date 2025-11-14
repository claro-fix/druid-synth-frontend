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
    let on_input = {
        let input_ref = input_ref.clone();
        let toast_api = toast_api.clone();
        let pending = pending.clone();
        Callback::from(move |_e: InputEvent| {
            if let Some(el) = input_ref.cast::<web_sys::HtmlInputElement>() {
                let v = el.value();
                match v.parse::<u32>() {
                    Ok(px) if px >= MIN_SCALE && px <= MAX_SCALE => pending.set(Some(px)),
                    _ => {
                        if let Some(api) = toast_api.as_ref() {
                            api.add.emit(crate::components::toast::ToastRequest {
                                message: format!("Scale must be an integer in {}..{} px", MIN_SCALE, MAX_SCALE),
                                action_label: None,
                                on_action: None,
                                kind: Some(crate::components::toast::ToastKind::Error),
                                duration_ms: None,
                            });
                        }
                    }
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
        <div class="panel" role="group" aria-label="Scale">
            <h3 id="scale-h3">{"Scale (px)"}</h3>
            <div class="row" style="display:flex; gap:8px; align-items:center;">
                <label for="scale-input" aria-describedby="scale-help">{"Size"}</label>
                <input id="scale-input" ref={input_ref} r#type="number" min={MIN_SCALE.to_string()} max={MAX_SCALE.to_string()} value={props.scale_px.to_string()} oninput={on_input} onblur={on_commit} aria-labelledby="scale-h3" aria-describedby="scale-help" style="width:120px;" />
                <select aria-label="Scale preset" onchange={on_preset}>
                    <option value="">{"Preset"}</option>
                    { for PRESETS.iter().map(|px| html!{ <option value={px.to_string()} selected={*px==*props.scale_px}>{ format!("{} px", px) }</option> }) }
                </select>
                <span id="scale-help" class="help">{ format!("{}..{} px; Bias fixed at 0 px", MIN_SCALE, MAX_SCALE) }</span>
            </div>
        </div>
    }
}
