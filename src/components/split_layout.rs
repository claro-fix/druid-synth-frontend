use yew::prelude::*;
use crate::components::pip_nav::PipNav;

#[derive(PartialEq, Clone, Copy)]
pub enum PageKind { Gallery, Easel, Info }

#[function_component(SplitLayout)]
pub fn split_layout() -> Html {
    let page = use_state(|| PageKind::Gallery);
    let on_sel = {
        let page = page.clone();
        Callback::from(move |kind: PageKind| page.set(kind))
    };
    let left_content = match *page {
        PageKind::Gallery => html! { <div class="panel" data-testid="panel-gallery">{"Gallery (placeholder)"}</div> },
        PageKind::Easel => html! { <div class="panel" data-testid="panel-easel">{"Easel (placeholder)"}</div> },
        PageKind::Info => html! { <div class="panel" data-testid="panel-info">{"Info (placeholder)"}</div> },
    };
    html! {
        <div class="splitlayout-root" data-testid="splitlayout-root">
            <div class="splitlayout-left">
                <div class="splitlayout-left-header toolbar">
                    <PipNav current={*page} on_change={on_sel} />
                </div>
                <div class="splitlayout-left-scroll">{left_content}</div>
            </div>
            <div class="splitlayout-right">
                <div class="splitlayout-right-top" data-testid="workspace-top">{"Primary Canvas Row (placeholder)"}</div>
                <div class="splitlayout-right-bottom" data-testid="workspace-bottom">{"History Strip (placeholder)"}</div>
            </div>
        </div>
    }
}

/*
TODO (future tasks):
- Replace temporary nav buttons with PipNav (task 02).
- Populate panels with real controls and content.
- Introduce accessibility roles & region jump shortcuts (task 19).
*/
