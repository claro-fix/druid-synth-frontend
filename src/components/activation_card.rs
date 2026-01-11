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
    pub on_clear: Callback<MouseEvent>,
}

#[function_component(ActivationCard)]
pub fn activation_card(props: &ActivationCardProps) -> Html {
    // Layout redesigned: prime metallic banner + coefficient heading + inc/dec + mute/zero.
    let prime_display = format!("{}", props.prime);
    let hue = (props.prime as u32 * 10) % 360;
    // Determine zero state locally: value_display may be formatted; treat "0" or "0.0" or "0.00" etc as zero.
    let is_zero = {
        let v = props.value_display.trim();
        if v == "0" {
            true
        } else {
            // Fallback parse, ignore sign; treat extremely small |v| < 1e-12 as zero.
            match v.parse::<f64>() {
                Ok(num) => num.abs() < 1e-12,
                Err(_) => false,
            }
        }
    };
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
                <div class="row-top" data-testid={format!("activation-row-top-{}", props.header_index)}>
                    <button
                        type="button"
                        class={classes!("prime-banner", if props.is_muted { "prime-banner--muted" } else { "" })}
                        style={format!("--prime-hue:{};--prime-sat:{}", hue, if is_zero { "30%" } else { "100%" })}
                        aria-label={if props.is_muted { format!("Unmute prime {}", prime_display) } else { format!("Mute prime {}", prime_display) }}
                        aria-pressed={if props.is_muted { "true" } else { "false" }}
                        onclick={props.on_mute.clone()}
                        data-testid={format!("activation-prime-{}", props.header_index)}>
                        <span class="prime-number" aria-hidden="true">{prime_display}</span>
                    </button>
                </div>
                <div class="row-coeff" data-testid={format!("activation-coeff-{}", props.header_index)}>
                    <input aria-label={format!("Coefficient {}", props.header_index)}
                           type="text"
                           value={props.value_display.clone()}
                           disabled={props.input_disabled}
                           onkeydown={props.on_keydown.clone()}
                           oninput={props.on_input.clone()}
                           onblur={props.on_blur.clone()}
                           class="coeff-input coeff-input--editable coeff-input--heading" />
                </div>
                <div class="row-incdec" data-testid={format!("activation-incdec-{}", props.header_index)}>
                    <button class="btn btn-lg btn-activ cursor-pointer" aria-label={format!("Increase coefficient {}", props.header_index)} aria-hidden="false" onclick={props.on_inc.clone()} data-testid={format!("cell-inc-{}", props.prime)}>
                        <span aria-hidden="true">{"➕"}</span>
                    </button>
                    <button class="btn btn-lg btn-activ cursor-pointer" aria-label={format!("Decrease coefficient {}", props.header_index)} aria-hidden="false" onclick={props.on_dec.clone()} data-testid={format!("cell-dec-{}", props.prime)}>
                        <span aria-hidden="true">{"➖"}</span>
                    </button>
                </div>
                <div class="row-mute-clear" data-testid={format!("activation-muteclear-{}", props.header_index)}>
            <button class={classes!("btn", "btn-lg", "btn-activ", if is_zero { "btn-disabled" } else { "" }, "cursor-pointer")}
                aria-pressed={if props.is_muted { "true" } else { "false" }}
                aria-label={if is_zero { format!("Mute disabled (value is zero) for coefficient {}", props.header_index) } else if props.is_muted { format!("Unmute coefficient {}", props.header_index) } else { format!("Mute coefficient {}", props.header_index) }}
                disabled={is_zero}
                aria-disabled={if is_zero { "true" } else { "false" }}
                onclick={props.on_mute.clone()}
                data-testid={format!("cell-mute-{}", props.prime)}>
                        <span aria-hidden="true">{ if props.is_muted { "🔇" } else { "🔊" } }</span>
                    </button>
                    <button class="btn btn-lg btn-activ coeff-zero-btn cursor-pointer" aria-label={format!("Set coefficient {} to zero (no activation)", props.header_index)} onclick={props.on_clear.clone()} data-testid={format!("coeff-zero-{}", props.prime)}>
                        <span aria-hidden="true">{"0"}</span>
                    </button>
                </div>
            </div>
        </div>
    }
}
