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
    });
    html! {
        <div class="toolbar">
            <label for="render-policy" class="visually-hidden">{"Render policy"}</label>
            <select id="render-policy" onchange={on_change}>
                <option value="auto" selected={matches!(current, crate::persistence::RenderTriggerPolicy::AutoOnChange)}>{"Auto (on change)"}</option>
                <option value="debounced" selected={matches!(current, crate::persistence::RenderTriggerPolicy::AutoDebounced)}>{"Auto (debounced)"}</option>
                <option value="manual" selected={matches!(current, crate::persistence::RenderTriggerPolicy::Manual)}>{"Manual"}</option>
                <option value="hybrid" selected={matches!(current, crate::persistence::RenderTriggerPolicy::Hybrid)}>{"Hybrid (view auto)"}</option>
            </select>
        </div>
    }
}
