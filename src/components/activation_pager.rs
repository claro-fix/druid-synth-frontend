use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct ActivationPagerProps {
    pub current_page_label: AttrValue,
    pub current_page_value: AttrValue,
    pub on_prev: Callback<MouseEvent>,
    pub on_next: Callback<MouseEvent>,
    pub on_page_input_blur: Callback<FocusEvent>,
}

#[function_component(ActivationPager)]
pub fn activation_pager(props: &ActivationPagerProps) -> Html {
    html! {
        <div class="row gap-2 align-center">
            <button data-testid="pager-prev" class="btn btn--ghost" onclick={props.on_prev.clone()}>{"Prev"}</button>
            <span class="label-xs" data-testid="pager-label">{props.current_page_label.clone()}</span>
            <input data-testid="pager-input" type="text" value={props.current_page_value.clone()} onblur={props.on_page_input_blur.clone()} class="w-12 text-center" />
            <button data-testid="pager-next" class="btn btn--ghost" onclick={props.on_next.clone()}>{"Next"}</button>
        </div>
    }
}
