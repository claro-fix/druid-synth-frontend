use yew::prelude::*;
use web_sys::HtmlInputElement;

#[derive(Properties, PartialEq, Clone)]
pub struct ActivationFiltersPanelProps {
    pub on_select_visible: Callback<MouseEvent>,
}

#[function_component(ActivationFiltersPanel)]
pub fn activation_filters_panel(props: &ActivationFiltersPanelProps) -> Html {
    html! {
        <>
            <button class="btn btn--ghost" onclick={props.on_select_visible.clone()}>{"Select Visible"}</button>
        </>
    }
}
