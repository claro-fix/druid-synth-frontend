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
        <div class="pager-shell">
            <div class="row gap-3 align-center pager-row-main">
                <button data-testid="pager-prev" class="btn btn--ghost pager-btn cursor-pointer" onclick={props.on_prev.clone()}>{"⬅️"}</button>
                <div class="pager-input-wrap">
                    <input data-testid="pager-input"
                           type="text"
                           value={props.current_page_value.clone()}
                           onblur={props.on_page_input_blur.clone()}
                           class="pager-input text-center" />
                    <div class="pager-caption" data-testid="pager-label">{props.current_page_label.clone()}</div>
                </div>
                <button data-testid="pager-next" class="btn btn--ghost pager-btn cursor-pointer" onclick={props.on_next.clone()}>{"➡️"}</button>
            </div>
        </div>
    }
}
