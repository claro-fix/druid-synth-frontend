use yew::prelude::*;

const DEFAULT_THETA_MODE: &str = "FullSdFull";
const DEFAULT_THETA_MIN: f32 = 0.0;
const DEFAULT_THETA_MAX: f32 = 0.0;

#[function_component(ThetaSection)]
pub fn theta_section() -> Html {
    let toast_api = use_context::<crate::components::toast::ToastApi>();

    // Mode
    let theta_mode = crate::persistence::get_string(crate::persistence::keys::DEFAULT_THETA_MODE, DEFAULT_THETA_MODE);
    let on_theta_mode = Callback::from(move |e: Event| {
        let sel = e.target_dyn_into::<web_sys::HtmlSelectElement>().unwrap();
        crate::persistence::set_string(crate::persistence::keys::DEFAULT_THETA_MODE, &sel.value());
    });

    // Custom min/max
    let tmin = crate::persistence::get_f32(crate::persistence::keys::CUSTOM_THETA_MIN, DEFAULT_THETA_MIN);
    let tmax = crate::persistence::get_f32(crate::persistence::keys::CUSTOM_THETA_MAX, DEFAULT_THETA_MAX);
    let tmin_state = use_state(|| tmin);
    let tmax_state = use_state(|| tmax);
    let on_tmin_input = {
        let tmin_state = tmin_state.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                tmin_state.set(inp.value().parse::<f32>().unwrap_or(0.0));
            }
        })
    };
    let on_tmax_input = {
        let tmax_state = tmax_state.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                tmax_state.set(inp.value().parse::<f32>().unwrap_or(0.0));
            }
        })
    };
    let on_t_blur = {
        let tmin_state = tmin_state.clone();
        let tmax_state = tmax_state.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_e: FocusEvent| {
            let ((minv, maxv), swapped, clamped) = crate::theta::normalize_custom_bounds(*tmin_state, *tmax_state);
            if swapped || clamped {
                let msg = if swapped && clamped {
                    "Theta limits swapped and clamped"
                } else if swapped {
                    "Theta limits corrected (min ≤ max)"
                } else {
                    "Theta limits clamped to [-SD, SD]"
                };
                if let Some(api) = toast_api.clone() {
                    api.add.emit(crate::components::toast::ToastRequest {
                        message: msg.into(),
                        action_label: None,
                        on_action: None,
                        kind: Some(crate::components::toast::ToastKind::Info),
                        duration_ms: None,
                    });
                }
            }
            crate::persistence::set_f32(crate::persistence::keys::CUSTOM_THETA_MIN, minv);
            crate::persistence::set_f32(crate::persistence::keys::CUSTOM_THETA_MAX, maxv);
            tmin_state.set(minv);
            tmax_state.set(maxv);
        })
    };

    html! {
        <div>
            <div class="field">
                <label for="theta-mode">{"Default theta window"}</label>
                <select id="theta-mode" onchange={on_theta_mode}>
                    { for ["HalfSdLeft","HalfSdFull","HalfSdRight","FullSdLeft","FullSdFull","FullSdRight","Custom"].into_iter().map(|m| html!{ <option value={m} selected={theta_mode==m}>{ m }</option> }) }
                </select>
                <p class="hint">{"Range for the angle domain. Set custom min/max below when using Custom."}</p>
            </div>
            <div class="field" aria-live="polite">
                <label for="theta-min">{"Custom min"}</label>
                <input id="theta-min" type="number" step="0.001" value={format!("{:.3}", *tmin_state)} oninput={on_tmin_input} onblur={on_t_blur.clone()} />
                <label for="theta-max" class="ml-3">{"Custom max"}</label>
                <input id="theta-max" type="number" step="0.001" value={format!("{:.3}", *tmax_state)} oninput={on_tmax_input} onblur={on_t_blur} />
            </div>
        </div>
    }
}
