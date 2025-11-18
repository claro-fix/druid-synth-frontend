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
    html! {
        <div id={props.id.clone()}
             role={props.role.clone()}
             class={props.class.clone()}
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
            <div class="row-between text-muted text-sm">
                <span>{format!("#{}", props.header_index)}</span>
                <span>{format!("prime={} ", props.prime)}</span>
            </div>
            <div class="row gap-2 mt-2 align-stretch">
                <input aria-label={format!("Activation value {}", props.header_index)}
                       type="text"
                       value={props.value_display.clone()}
                       disabled={props.input_disabled}
                       onkeydown={props.on_keydown.clone()}
                       oninput={props.on_input.clone()}
                       onblur={props.on_blur.clone()}
                       class="flex-1 minw-0" />
                <div class="column gap-1">
                    <button aria-label={format!("Increase {}", props.header_index)} onclick={props.on_inc.clone()}>{"+"}</button>
                    <button aria-label={format!("Decrease {}", props.header_index)} onclick={props.on_dec.clone()}>{"-"}</button>
                </div>
                <div class="column gap-1">
                    <button aria-pressed={if props.is_muted { "true" } else { "false" }}
                            aria-label={format!("Mute {}", props.header_index)}
                            onclick={props.on_mute.clone()}>
                        { if props.is_muted { "Unmute" } else { "Mute" } }
                    </button>
                    <button aria-label={format!("Clear {}", props.header_index)} onclick={props.on_clear.clone()}>{"Clear"}</button>
                </div>
            </div>
        </div>
    }
}
