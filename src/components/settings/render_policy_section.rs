use yew::prelude::*;

const DEFAULT_RENDER_POLICY: &str = "debounced"; // persistence code for AutoDebounced
const DEFAULT_RENDER_DEBOUNCE_MS: u32 = 300;
const DEFAULT_RENDER_PX: u32 = 1400;

fn clamp_debounce_ms(v: u32) -> u32 {
    v.clamp(30, 2000)
}

#[function_component(RenderPolicySection)]
pub fn render_policy_section() -> Html {
    let policy_current = crate::persistence::get_render_trigger_policy();
    let on_policy = Callback::from(move |e: Event| {
        let sel = e.target_dyn_into::<web_sys::HtmlSelectElement>().unwrap();
        let code = sel.value();
        let p = crate::persistence::RenderTriggerPolicy::from_code(&code);
        crate::persistence::set_render_trigger_policy(&p);
    });

    let debounce_current = crate::persistence::get_u32(crate::persistence::keys::RENDER_DEBOUNCE_MS, DEFAULT_RENDER_DEBOUNCE_MS);
    let debounce_state = use_state(|| debounce_current);
    let on_debounce_input = {
        let debounce_state = debounce_state.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let v = inp.value().parse::<u32>().unwrap_or(0);
                debounce_state.set(v);
            }
        })
    };
    let toast_api = use_context::<crate::components::toast::ToastApi>();
    let svc = crate::render_orchestrator::use_render_orchestrator();
    let on_debounce_blur = {
        let debounce_state = debounce_state.clone();
        let toast_api = toast_api.clone();
        let svc = svc.clone();
        Callback::from(move |_e: FocusEvent| {
            let v = clamp_debounce_ms(*debounce_state);
            if v != *debounce_state {
                if let Some(api) = toast_api.clone() {
                    api.add.emit(crate::components::toast::ToastRequest {
                        message: format!("Debounce clamped to {} ms", v),
                        action_label: None,
                        on_action: None,
                        kind: Some(crate::components::toast::ToastKind::Info),
                        duration_ms: None,
                    });
                }
            }
            crate::persistence::set_u32(crate::persistence::keys::RENDER_DEBOUNCE_MS, v);
            if let Some(s) = svc.as_ref() {
                s.set_debounce(v);
            }
            debounce_state.set(v);
        })
    };

    let render_px = crate::persistence::get_u32(crate::persistence::keys::DEFAULT_RENDER_PX, DEFAULT_RENDER_PX);
    let on_render_px = Callback::from(move |e: Event| {
        let sel = e.target_dyn_into::<web_sys::HtmlSelectElement>().unwrap();
        let v = sel.value().parse::<u32>().unwrap_or(DEFAULT_RENDER_PX);
        crate::persistence::set_u32(crate::persistence::keys::DEFAULT_RENDER_PX, v);
    });

    html! {
        <div>
            <div class="field">
                <label for="render-policy">{"Render policy"}</label>
                <select id="render-policy" onchange={on_policy}>
                    <option value="auto" selected={matches!(policy_current, crate::persistence::RenderTriggerPolicy::AutoOnChange)} data-testid="policy-auto-onchange">{"Auto (on change)"}</option>
                    <option value="debounced" selected={matches!(policy_current, crate::persistence::RenderTriggerPolicy::AutoDebounced)} data-testid="policy-auto-debounced">{"Auto (debounced)"}</option>
                    <option value="auto_immediate" selected={matches!(policy_current, crate::persistence::RenderTriggerPolicy::AutoImmediate)} data-testid="policy-auto-immediate">{"Auto (immediate)"}</option>
                    <option value="manual" selected={matches!(policy_current, crate::persistence::RenderTriggerPolicy::Manual)} data-testid="policy-manual-only">{"Manual"}</option>
                </select>
                <p class="hint">{"When to render after changes. Manual never auto-renders."}</p>
            </div>
            <div class="field">
                <label for="debounce-ms">{"Debounce (ms)"}</label>
                <input id="debounce-ms" type="number" min="30" max="2000" aria-invalid={( *debounce_state < 30 || *debounce_state > 2000 ).to_string()} value={format!("{}", *debounce_state)} oninput={on_debounce_input} onblur={on_debounce_blur} />
                <p class="hint">{"Wait before rendering during edits. 30–2000 ms."}</p>
            </div>
            <div class="field">
                <label for="render-px">{"Default render size"}</label>
                <select id="render-px" onchange={on_render_px}>
                    { for [512,1080,1400,2160,2800,5600].into_iter().map(|px| html!{ <option value={px.to_string()} selected={render_px==px}>{ format!("{} px", px) }</option> }) }
                </select>
            </div>
        </div>
    }
}
