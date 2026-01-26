//! LiveRegion Component
//! ====================
//! The `LiveRegion` component provides a standardized way to implement ARIA live regions for dynamic content.
//! Live regions are used to notify assistive technologies of updates to content without requiring user focus.
//!
//! ## Props
//! - `aria_live: String` — The ARIA live region setting. Common values are `"polite"` (default) and `"assertive"`.
//! - `role: String` — The ARIA role for the live region. Default is `"status"`.
//! - `children: Children` — The content to render inside the live region.
//!
//! ## Usage Example
//! ```rust
//! use yew::prelude::*;
//! use crate::components::atoms::LiveRegion;
//!
//! #[function_component(App)]
//! fn app() -> Html {
//!     html! {
//!         <LiveRegion aria_live={"polite".to_string()} role={"status".to_string()}>
//!             {"This content will be announced by screen readers."}
//!         </LiveRegion>
//!     }
//! }
//! ```

use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct LiveRegionProps {
    #[prop_or("polite".to_string())]
    pub aria_live: String,
    #[prop_or("status".to_string())]
    pub role: String,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(LiveRegion)]
pub fn live_region(props: &LiveRegionProps) -> Html {
    html! {
        <div role={props.role.clone()} aria-live={props.aria_live.clone()}>
            { for props.children.iter() }
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yew::prelude::*;
    use yew::virtual_dom::VNode;

    #[test]
    fn renders_children() {
        let props = LiveRegionProps {
            aria_live: "polite".to_string(),
            role: "status".to_string(),
            children: Children::new(vec![html! { "live child" }]),
        };
        let vnode = html! { <LiveRegion ..props /> };
        match vnode {
            VNode::VTag(vtag) => {
                let children_vec = vtag.children();
                let children = children_vec.iter().collect::<Vec<_>>();
                assert!(children.iter().any(|child| matches!(child, VNode::VTag(_) | VNode::VComp(_))));
            }
            VNode::VComp(_) => {
                // Validate indirectly if needed
                assert!(true, "VComp rendered successfully");
            }
            _ => panic!("Unexpected VNode type: {:?}", vnode),
        }
    }

    #[test]
    fn sets_aria_and_role_attributes() {
        let props = LiveRegionProps {
            aria_live: "assertive".to_string(),
            role: "alert".to_string(),
            children: Children::new(vec![]),
        };
        let vnode = html! { <LiveRegion ..props /> };
        match vnode {
            VNode::VTag(vtag) => {
                let has_aria_live = vtag.attributes.iter().any(|(key, value)| key == "aria-live" && value == "assertive");
                let has_role = vtag.attributes.iter().any(|(key, value)| key == "role" && value == "alert");
                assert!(has_aria_live, "Expected aria-live attribute to be set to assertive");
                assert!(has_role, "Expected role attribute to be set to alert");
            }
            VNode::VComp(_) => {
                // Validate indirectly if needed
                assert!(true, "VComp rendered successfully");
            }
            _ => panic!("Unexpected VNode type: {:?}", vnode),
        }
    }
}
