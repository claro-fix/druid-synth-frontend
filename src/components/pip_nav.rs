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
    let on_settings = {
        let cb = props.on_change.clone();
        Callback::from(move |_| cb.emit(PageKind::Settings))
    };
    let on_creator = {
        let cb = props.on_change.clone();
        Callback::from(move |_| cb.emit(PageKind::Creator))
    };
    let on_export = {
        let cb = props.on_change.clone();
        Callback::from(move |_| cb.emit(PageKind::Export))
    };
    html! {
        <div class="pip-nav" role="tablist" aria-label="Primary pages">
            <button data-testid="pip-settings" class={mk_class(PageKind::Settings)} role="tab" aria-selected={(props.current==PageKind::Settings).to_string()} onclick={on_settings}>
                {"⚙️ Settings"}
            </button>
            <button data-testid="pip-creator" class={mk_class(PageKind::Creator)} role="tab" aria-selected={(props.current==PageKind::Creator).to_string()} onclick={on_creator}>
                {"🎛️ Creator"}
            </button>
            <button data-testid="pip-export" class={mk_class(PageKind::Export)} role="tab" aria-selected={(props.current==PageKind::Export).to_string()} onclick={on_export}>
                {"🖼️ Export"}
            </button>
        </div>
    }
}
