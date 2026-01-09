use yew::prelude::*;

/// Errors when parsing a size string.
#[derive(Debug, PartialEq)]
pub enum SizeErr {
    Empty,
    NonNumeric,
    TooLarge,
}

/// Normalize a user-entered size string.
/// Returns (size_px, clamped) or error.
pub fn normalize_size(input: &str) -> Result<(u32, bool), SizeErr> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(SizeErr::Empty);
    }
    let raw = trimmed.parse::<u64>().map_err(|_| SizeErr::NonNumeric)?;
    if raw == 0 {
        return Err(SizeErr::NonNumeric);
    }
    let max_allowed = 12000_u64;
    if raw > max_allowed {
        return Ok((max_allowed as u32, true));
    }
    if raw > u32::MAX as u64 {
        return Err(SizeErr::TooLarge);
    }
    Ok((raw as u32, false))
}

#[derive(Properties, PartialEq, Clone)]
pub struct SizeSelectorProps {
    pub size_state: UseStateHandle<u32>,
    pub on_change: Callback<u32>,
}

#[function_component(SizeSelector)]
pub fn size_selector(props: &SizeSelectorProps) -> Html {
    let input_text = use_state(|| format!("{}", *props.size_state));
    let last_clamp_val = use_mut_ref(|| None::<u32>);
    let on_preset = {
        let size_state = props.size_state.clone();
        let on_change = props.on_change.clone();
        let input_text = input_text.clone();
        Callback::from(move |val: u32| {
            size_state.set(val);
            input_text.set(val.to_string());
            on_change.emit(val);
        })
    };
    let on_input = {
        let input_text = input_text.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                input_text.set(inp.value());
            }
        })
    };
    let on_blur = {
        let size_state = props.size_state.clone();
        let on_change = props.on_change.clone();
        let input_text = input_text.clone();
        let last_clamp_val = last_clamp_val.clone();
        Callback::from(move |_e: FocusEvent| {
            let raw = (*input_text).clone();
            match normalize_size(&raw) {
                Ok((val, clamped)) => {
                    let mut emit_needed = false;
                    if clamped {
                        // Log once per offending value
                        if (*last_clamp_val.borrow()) != Some(val) {
                            *last_clamp_val.borrow_mut() = Some(val);
                            #[cfg(target_arch = "wasm32")]
                            web_sys::console::log_1(&format!("pfse:size:clamped {}", raw).into());
                        }
                    }
                    if *size_state != val {
                        emit_needed = true;
                    }
                    size_state.set(val);
                    if emit_needed {
                        on_change.emit(val);
                    }
                    input_text.set(val.to_string());
                }
                Err(SizeErr::Empty) => {
                    // Revert to existing state
                    input_text.set(size_state.to_string());
                }
                Err(SizeErr::NonNumeric | SizeErr::TooLarge) => {
                    #[cfg(target_arch = "wasm32")]
                    web_sys::console::log_1(&"pfse:size:invalid".into());
                    input_text.set(size_state.to_string());
                }
            }
        })
    };
    let preset_buttons: Vec<Html> = [512_u32, 700, 1400, 2100, 2800, 5600].into_iter().map(|v| {
        let on_preset = on_preset.clone();
        let current = *props.size_state == v;
        let id = format!("size-btn-{}", v);
        html! { <button id={id.clone()} data-testid={id} class={classes!("btn", if current {"active"} else {""})} onclick={Callback::from(move |_| on_preset.emit(v))} aria-pressed={current.to_string()} aria-label={format!("Set size {} px", v)}>{ v }</button> }
    }).collect();
    let clamped_title = if let Some(v) = *last_clamp_val.borrow() { Some(format!("Value capped at {}", v)) } else { None };
    html! {
        <div class="size-selector stack-4" data-testid="size-selector" aria-label="Render size selector">
            <div class="row-1fr-auto gap-4 flex-wrap">
                { for preset_buttons.into_iter() }
            </div>
            <div class="field mt-2">
                <label for="size-input" class="visually-hidden">{"Custom size"}</label>
                <input
                    id="size-input"
                    data-testid="size-input"
                    type="text"
                    class="input"
                    value={(*input_text).clone()}
                    oninput={on_input}
                    onblur={on_blur}
                    aria-label="Custom size (px)"
                    placeholder="Enter size in px"
                    title={clamped_title.unwrap_or_default()} />
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalize_size_basic() {
        assert_eq!(normalize_size("512").unwrap(), (512, false));
        assert_eq!(normalize_size(" 700 ").unwrap(), (700, false));
        assert_eq!(normalize_size("12001").unwrap(), (12000, true));
        assert!(matches!(normalize_size(""), Err(SizeErr::Empty)));
        assert!(matches!(normalize_size("abc"), Err(SizeErr::NonNumeric)));
    }
}
