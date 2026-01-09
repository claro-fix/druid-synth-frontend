use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct RegionAnchorProps {
    pub id: AttrValue,
    #[prop_or_default]
    pub label: AttrValue,
}

#[function_component(RegionAnchor)]
pub fn region_anchor(props: &RegionAnchorProps) -> Html {
    let id = props.id.clone();
    let label = if props.label.is_empty() { AttrValue::from("Region Anchor") } else { props.label.clone() };
    html! {
        <div id={id} tabindex="-1" data-region={label.clone()} style="position: absolute; width: 0; height: 0; overflow: hidden; outline: none;"></div>
    }
}
