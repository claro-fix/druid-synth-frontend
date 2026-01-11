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
    let on_creator = {
        let cb = props.on_change.clone();
        Callback::from(move |_| cb.emit(PageKind::Creator))
    };
    let on_export = {
        let cb = props.on_change.clone();
        Callback::from(move |_| cb.emit(PageKind::Export))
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
            <button data-testid="pip-creator" class={mk_class(PageKind::Creator)} role="tab" aria-selected={(props.current==PageKind::Creator).to_string()} onclick={on_creator}>
                {"🎛️ Creator"}
            </button>
            <button data-testid="pip-export" class={mk_class(PageKind::Export)} role="tab" aria-selected={(props.current==PageKind::Export).to_string()} onclick={on_export}>
                {"🖼️ Export"}
            </button>
            <button data-testid="pip-info" class={mk_class(PageKind::Info)} role="tab" aria-selected={(props.current==PageKind::Info).to_string()} onclick={on_info}>
                {"❓ Info"}
            </button>
        </div>
    }
}
