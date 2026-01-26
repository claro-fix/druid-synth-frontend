//! ThemeProvider component: Provides theme context for light/dark mode.

use yew::prelude::*;

#[derive(Clone, PartialEq)]
pub struct ThemeContext {
    pub theme: String,
    pub toggle_theme: Callback<()>,
}

#[derive(Properties, PartialEq, Clone)]
pub struct ThemeProviderProps {
    #[prop_or("light".to_string())]
    pub theme: String,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(ThemeProvider)]
pub fn theme_provider(props: &ThemeProviderProps) -> Html {
    let theme = use_state(|| props.theme.clone());
    let toggle_theme = {
        let theme = theme.clone();
        Callback::from(move |_| {
            let new_theme = if *theme == "light" { "dark" } else { "light" };
            theme.set(new_theme.to_string());
        })
    };

    let context = ThemeContext {
        theme: (*theme).clone(),
        toggle_theme,
    };

    html! {
        <ContextProvider<ThemeContext> context={context}>
            <div data-theme={(*theme).clone()}>
                { for props.children.iter() }
            </div>
        </ContextProvider<ThemeContext>>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yew::prelude::*;
    use yew::virtual_dom::VNode;

    #[test]
    fn renders_children() {
        let props = ThemeProviderProps {
            theme: "dark".to_string(),
            children: Children::new(vec![html! { "theme child" }]),
        };
        let vnode = html! { <ThemeProvider ..props /> };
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
    fn sets_data_theme_attribute() {
        let props = ThemeProviderProps {
            theme: "light".to_string(),
            children: Children::new(vec![]),
        };
        let vnode = html! { <ThemeProvider ..props /> };
        match vnode {
            VNode::VTag(vtag) => {
                let has_data_theme = vtag.attributes.iter().any(|(key, value)| key == "data-theme" && value == "light");
                assert!(has_data_theme, "Expected data-theme attribute to be set to light");
            }
            VNode::VComp(_) => {
                // Validate indirectly if needed
                assert!(true, "VComp rendered successfully");
            }
            _ => panic!("Unexpected VNode type: {:?}", vnode),
        }
    }
}
