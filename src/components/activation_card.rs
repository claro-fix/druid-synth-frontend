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
    // Four-row layout:
    // Row 1: index (absolute) + prime (raw) side-by-side (no prefixes)
    // Row 2: coefficient (user editable input)
    // Row 3: increment / decrement large buttons
    // Row 4: mute / clear buttons
    let index_display = format!("{}", props.header_index);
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
                <div class="row-top" data-testid={format!("activation-row-top-{}", props.header_index)}>
                    <div class="cell-index" data-testid={format!("activation-index-{}", props.header_index)}>{index_display}</div>
                    <div class="cell-prime" data-testid={format!("activation-prime-{}", props.header_index)}>{prime_display}</div>
                </div>
                <div class="row-coeff" data-testid={format!("activation-coeff-{}", props.header_index)}>
                    <input aria-label={format!("Coefficient {}", props.header_index)}
                           type="text"
                           value={props.value_display.clone()}
                           disabled={props.input_disabled}
                           onkeydown={props.on_keydown.clone()}
                           oninput={props.on_input.clone()}
                           onblur={props.on_blur.clone()}
                           class="coeff-input" />
                </div>
                <div class="row-incdec" data-testid={format!("activation-incdec-{}", props.header_index)}>
                    <button class="btn btn-lg btn-activ" aria-label={format!("Increase coefficient {}", props.header_index)} aria-hidden="false" onclick={props.on_inc.clone()} data-testid={format!("cell-inc-{}", props.prime)}>
                        <span aria-hidden="true">{"➕"}</span>
                    </button>
                    <button class="btn btn-lg btn-activ" aria-label={format!("Decrease coefficient {}", props.header_index)} aria-hidden="false" onclick={props.on_dec.clone()} data-testid={format!("cell-dec-{}", props.prime)}>
                        <span aria-hidden="true">{"➖"}</span>
                    </button>
                </div>
                <div class="row-mute-clear" data-testid={format!("activation-muteclear-{}", props.header_index)}>
                    <button class="btn btn-lg btn-activ" aria-pressed={if props.is_muted { "true" } else { "false" }}
                            aria-label={if props.is_muted { format!("Unmute coefficient {}", props.header_index) } else { format!("Mute coefficient {}", props.header_index) }}
                            onclick={props.on_mute.clone()}
                            data-testid={format!("cell-mute-{}", props.prime)}>
                        <span aria-hidden="true">{ if props.is_muted { "🔇" } else { "🔊" } }</span>
                    </button>
                    <button class="btn btn-lg btn-activ btn-clear-grey" aria-label={format!("Clear coefficient {} (reset to 0)", props.header_index)} onclick={props.on_clear.clone()} data-testid={format!("cell-clear-{}", props.prime)}>
                        <span aria-hidden="true">{"❌"}</span>
                    </button>
                </div>
            </div>
        </div>
    }
}
