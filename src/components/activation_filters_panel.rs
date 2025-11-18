use yew::prelude::*;
use web_sys::HtmlInputElement;

#[derive(Properties, PartialEq, Clone)]
pub struct ActivationFiltersPanelProps {
    pub value_min_text: AttrValue,
    pub value_max_text: AttrValue,
    pub prime_min_text: AttrValue,
    pub prime_max_text: AttrValue,
    pub on_value_min_blur: Callback<FocusEvent>,
    pub on_value_max_blur: Callback<FocusEvent>,
    pub on_prime_min_blur: Callback<FocusEvent>,
    pub on_prime_max_blur: Callback<FocusEvent>,
    pub on_select_visible: Callback<MouseEvent>,
}

#[function_component(ActivationFiltersPanel)]
pub fn activation_filters_panel(props: &ActivationFiltersPanelProps) -> Html {
    html! {
        <>
            <div class="column">
                <label class="label-xs">{"Value min"}</label>
                <input type="text" value={props.value_min_text.clone()} onblur={props.on_value_min_blur.clone()} />
            </div>
            <div class="column">
                <label class="label-xs">{"Value max"}</label>
                <input type="text" value={props.value_max_text.clone()} onblur={props.on_value_max_blur.clone()} />
            </div>
            <div class="column">
                <label class="label-xs">{"Prime min"}</label>
                <input type="text" value={props.prime_min_text.clone()} onblur={props.on_prime_min_blur.clone()} />
            </div>
            <div class="column">
                <label class="label-xs">{"Prime max"}</label>
                <input type="text" value={props.prime_max_text.clone()} onblur={props.on_prime_max_blur.clone()} />
            </div>
            <button class="btn btn--ghost" onclick={props.on_select_visible.clone()}>{"Select Visible"}</button>
        </>
    }
}
