use yew::prelude::*;
use crate::components::split_layout::PageKind;

#[derive(Properties, PartialEq, Clone)]
pub struct PipNavProps {
    pub current: PageKind,
    pub on_change: Callback<PageKind>,
}

#[function_component(PipNav)]
pub fn pip_nav(props: &PipNavProps) -> Html {
    let mk_class = |kind: PageKind| {
        if props.current == kind {
            "pip pip--active"
        } else {
            "pip"
        }
    };
    let on_gallery = {
        let cb = props.on_change.clone();
        Callback::from(move |_| cb.emit(PageKind::Gallery))
    };
    let on_easel = {
        let cb = props.on_change.clone();
        Callback::from(move |_| cb.emit(PageKind::Easel))
    };
    let on_info = {
        let cb = props.on_change.clone();
        Callback::from(move |_| cb.emit(PageKind::Info))
    };
    html! {
        <div class="pip-nav" role="tablist" aria-label="Primary pages">
            <button data-testid="pip-gallery" class={mk_class(PageKind::Gallery)} role="tab" aria-selected={(props.current==PageKind::Gallery).to_string()} onclick={on_gallery}>
                {"� Gallery"}
            </button>
            <button data-testid="pip-easel" class={mk_class(PageKind::Easel)} role="tab" aria-selected={(props.current==PageKind::Easel).to_string()} onclick={on_easel}>
                {"🎛️ Easel"}
            </button>
            <button data-testid="pip-info" class={mk_class(PageKind::Info)} role="tab" aria-selected={(props.current==PageKind::Info).to_string()} onclick={on_info}>
                {"❓ Info"}
            </button>
        </div>
    }
}
