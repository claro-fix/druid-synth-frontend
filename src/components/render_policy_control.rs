use yew::prelude::*;
use wasm_bindgen::JsCast;

#[function_component(RenderPolicyControl)]
pub fn render_policy_control() -> Html {
    let current = crate::persistence::get_render_trigger_policy();
    let on_change = Callback::from(move |e: Event| {
        let sel = e.target().unwrap().dyn_into::<web_sys::HtmlSelectElement>().unwrap();
        let v = sel.value();
        let p = crate::persistence::RenderTriggerPolicy::from_code(&v);
        crate::persistence::set_render_trigger_policy(&p);
        #[cfg(target_arch = "wasm32")]
        web_sys::console::log_1(&format!("pfse:policy:{}", p.code()).into());
    });
    html! {
        <div class="toolbar">
            <label for="render-policy" class="visually-hidden">{"Render policy"}</label>
            <select id="render-policy" onchange={on_change}>
                <option value="auto" selected={matches!(current, crate::persistence::RenderTriggerPolicy::AutoOnChange)} data-testid="policy-auto-onchange">{"Auto (on change)"}</option>
                <option value="debounced" selected={matches!(current, crate::persistence::RenderTriggerPolicy::AutoDebounced)} data-testid="policy-auto-debounced">{"Auto (debounced)"}</option>
                <option value="auto_immediate" selected={matches!(current, crate::persistence::RenderTriggerPolicy::AutoImmediate)} data-testid="policy-auto-immediate">{"Auto (immediate)"}</option>
                <option value="manual" selected={matches!(current, crate::persistence::RenderTriggerPolicy::Manual)} data-testid="policy-manual-only">{"Manual"}</option>
            </select>
        </div>
    }
}
