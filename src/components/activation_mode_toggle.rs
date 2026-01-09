use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct ActivationModeToggleProps {
    pub is_counts: bool,
    pub is_binary: bool,
    pub on_counts: Callback<MouseEvent>,
    pub on_binary: Callback<MouseEvent>,
}

#[function_component(ActivationModeToggle)]
pub fn activation_mode_toggle(props: &ActivationModeToggleProps) -> Html {
    html! {
        <div role="radiogroup" aria-label="Activation mode" class="row gap-2 align-center">
            <div role="radio"
                aria-checked={if props.is_counts { "true" } else { "false" }}
                tabindex={if props.is_counts { "0" } else { "-1" }}
                class={format!("chip {}", if props.is_counts { "chip--on" } else { "" })}
                onclick={props.on_counts.clone()}
            >{"Counts"}</div>
            <div role="radio"
                aria-checked={if props.is_binary { "true" } else { "false" }}
                tabindex={if props.is_binary { "0" } else { "-1" }}
                class={format!("chip {}", if props.is_binary { "chip--on" } else { "" })}
                onclick={props.on_binary.clone()}
            >{"Binary"}</div>
        </div>
    }
}
