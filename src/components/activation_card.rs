use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct ActivationCardProps {
    pub id: AttrValue,
    pub role: AttrValue,
    pub class: AttrValue,
    pub tabindex: AttrValue,
    pub aria_label: AttrValue,
    pub aria_rowindex: AttrValue,
    pub aria_colindex: AttrValue,
    pub aria_selected: AttrValue,
    pub aria_checked: AttrValue,
    pub aria_valuemin: AttrValue,
    pub aria_valuemax: AttrValue,
    pub aria_valuenow: AttrValue,
    pub aria_valuetext: AttrValue,
    pub header_index: usize, // 1-based index for display/aria
    pub prime: u32,
    pub value_display: AttrValue,
    pub input_disabled: bool,
    pub is_muted: bool,
    pub on_click: Callback<MouseEvent>,
    pub on_keydown: Callback<KeyboardEvent>,
    pub on_input: Callback<InputEvent>,
    pub on_blur: Callback<FocusEvent>,
    pub on_inc: Callback<MouseEvent>,
    pub on_dec: Callback<MouseEvent>,
    pub on_mute: Callback<MouseEvent>,
}

#[function_component(ActivationCard)]
pub fn activation_card(props: &ActivationCardProps) -> Html {
    let prime_display = format!("{}", props.prime);
    html! {
        <div id={props.id.clone()}
             role={props.role.clone()}
             class={classes!("activation-card", props.class.clone(), "activation-card--grid")}
             tabindex={props.tabindex.clone()}
             aria-label={props.aria_label.clone()}
             aria-rowindex={props.aria_rowindex.clone()}
             aria-colindex={props.aria_colindex.clone()}
             aria-selected={props.aria_selected.clone()}
             aria-checked={props.aria_checked.clone()}
             aria-valuemin={props.aria_valuemin.clone()}
             aria-valuemax={props.aria_valuemax.clone()}
             aria-valuenow={props.aria_valuenow.clone()}
             aria-valuetext={props.aria_valuetext.clone()}
             onclick={props.on_click.clone()}>
            <div class="activation-grid-rows">
                <div class="activation-card-head" data-testid={format!("activation-row-top-{}", props.header_index)}>
                    <div class="activation-pill activation-pill--index" data-testid={format!("activation-pill-index-{}", props.header_index)}>
                        {format!("#{}", props.header_index)}
                    </div>
                    <div class="activation-pill activation-pill--meta">{prime_display.clone()}</div>
                </div>
                <div class="activation-card-body">
                    <div class="activation-value-row" data-testid={format!("activation-value-row-{}", props.header_index)}>
                        <input
                            aria-label={format!("Activation value for prime {} at index {}", prime_display, props.header_index)}
                            type="number"
                            min="0"
                            step="1"
                            value={props.value_display.clone()}
                            disabled={props.input_disabled}
                            onkeydown={props.on_keydown.clone()}
                            oninput={props.on_input.clone()}
                            onblur={props.on_blur.clone()}
                            class={classes!(
                                "activation-value-input",
                                "tw-input",
                                if props.value_display.as_str() != "0" && props.value_display.as_str() != "0.0" {
                                    "fade-visible"
                                } else {
                                    "fade-hidden"
                                }
                            )}
                            data-testid={format!("activation-value-input-{}", props.header_index)}
                        />
                    </div>
                    <div class="activation-actions-row" data-testid={format!("activation-controls-{}", props.header_index)}>
                        <button class="activation-btn activation-btn--dec" aria-label={format!("Decrease coefficient {}", props.header_index)} onclick={props.on_dec.clone()} data-testid={format!("activation-dec-{}", props.header_index)}>
                            <span aria-hidden="true">{"−"}</span>
                        </button>
                        <button
                            class={classes!(
                                "activation-btn",
                                "activation-btn--mute",
                                if props.is_muted { "is-muted" } else { "" },
                                if props.value_display.as_str() != "0" && props.value_display.as_str() != "0.0" {
                                    "fade-visible"
                                } else {
                                    "fade-hidden"
                                }
                            )}
                            aria-pressed={if props.is_muted { "true" } else { "false" }}
                            aria-label={if props.is_muted { format!("Unmute activation {} (prime {})", props.header_index, prime_display) } else { format!("Mute activation {} (prime {})", props.header_index, prime_display) }}
                            onclick={props.on_mute.clone()}
                            data-testid={format!("activation-mute-{}", props.header_index)}>
                            <span
                                aria-hidden="true"
                            >
                                { if props.is_muted { html! { "🙈" } } else { html! { "👁️" } } }
                            </span>
                        </button>
                        {
                            if props.value_display.parse::<u32>().unwrap_or(0) < 3 {
                                html! {
                                    <button class="activation-btn activation-btn--inc" aria-label={format!("Increase coefficient {}", props.header_index)} onclick={props.on_inc.clone()} data-testid={format!("activation-inc-{}", props.header_index)}>
                                        <span aria-hidden="true">{"+"}</span>
                                    </button>
                                }
                            } else {
                                html! {}
                            }
                        }
                    </div>
                </div>
            </div>
        </div>
    }
}
