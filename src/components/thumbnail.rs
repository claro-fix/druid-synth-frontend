use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct ThumbnailProps {
    pub name: String,
    #[prop_or(false)]
    pub selected: bool,
    #[prop_or_default]
    pub on_select: Callback<()>,
    pub index: usize,
}

#[function_component(Thumbnail)]
pub fn thumbnail(props: &ThumbnailProps) -> Html {
    let class = if props.selected { "thumb thumb--selected" } else { "thumb" };
    let on_click = {
        let cb = props.on_select.clone();
        Callback::from(move |_| cb.emit(()))
    };
    html! {
        <button
            class={class}
            role="option"
            aria-selected={props.selected.to_string()}
            onclick={on_click}
            data-testid={format!("thumb-{}", props.index)}
            title={props.name.clone()}
        >
            { &props.name }
        </button>
    }
}
