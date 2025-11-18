use yew::prelude::*;

/// Grid viewport wrapper hosting ARIA metadata and rowgroup content.
#[derive(Properties, PartialEq, Clone)]
pub struct ActivationGridViewportProps {
    pub aria_rowcount: AttrValue,
    #[prop_or_default]
    pub style: AttrValue,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(ActivationGridViewport)]
pub fn activation_grid_viewport(props: &ActivationGridViewportProps) -> Html {
    html! {
        <div role="grid" aria-rowcount={props.aria_rowcount.clone()} class="scroll-viewport">
            <div role="rowgroup" style={props.style.clone()}>
                { for props.children.iter() }
            </div>
        </div>
    }
}
