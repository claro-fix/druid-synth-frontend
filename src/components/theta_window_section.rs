//! ThetaWindowSection — modular theta/domain controls for PF Synth Controls panel.
//!
//! Responsibilities:
//! - Presents theta window mode select and custom min/max inputs.
//! - Normalizes custom bounds (swap & clamp) on blur using `theta::normalize_custom_bounds`.
//! - Emits persistence writes deterministically.
//! - Invokes provided render trigger callback when effective range changes.
//!
//! Props contract (FRP, minimal):
//! - `on_change`: Callback invoked after committing a change (mode or bounds) with tuple (mode_code, min, max).
//! - `render_trigger`: Callback<RenderTrigger> – used to request SettingsChanged render.
//! Determinism: No timers; debounced behavior left to parent if desired.
use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct ThetaWindowSectionProps {
    pub render_trigger: Callback<crate::render_orchestrator::RenderTrigger>,
    pub on_change: Callback<(String, f32, f32)>,
}

const DEFAULT_THETA_MODE: &str = "FullSdFull";
const DEFAULT_THETA_MIN: f32 = 0.0;
const DEFAULT_THETA_MAX: f32 = 0.0;

#[function_component(ThetaWindowSection)]
pub fn theta_window_section(props: &ThetaWindowSectionProps) -> Html {
    let toast_api = use_context::<crate::components::toast::ToastApi>();
    let mode_state = use_state(|| crate::persistence::get_string(crate::persistence::keys::DEFAULT_THETA_MODE, DEFAULT_THETA_MODE));
    let tmin_state = use_state(|| crate::persistence::get_f32(crate::persistence::keys::CUSTOM_THETA_MIN, DEFAULT_THETA_MIN));
    let tmax_state = use_state(|| crate::persistence::get_f32(crate::persistence::keys::CUSTOM_THETA_MAX, DEFAULT_THETA_MAX));

    // Commit helper: normalize custom bounds & persist; emit callbacks/render.
    let commit_range = {
        let tmin_state = tmin_state.clone();
        let tmax_state = tmax_state.clone();
        let mode_state = mode_state.clone();
        let toast_api = toast_api.clone();
        let on_change = props.on_change.clone();
        let render_trigger = props.render_trigger.clone();
        Callback::from(move |_e: FocusEvent| {
            let ((minv, maxv), swapped, clamped) = crate::theta::normalize_custom_bounds(*tmin_state, *tmax_state);
            if swapped || clamped {
                let msg = if swapped && clamped { "Theta limits swapped and clamped" } else if swapped { "Theta limits corrected (min ≤ max)" } else { "Theta limits clamped to [-SD, SD]" };
                if let Some(api) = toast_api.clone() {
                    api.add.emit(crate::components::toast::ToastRequest { message: msg.into(), action_label: None, on_action: None, kind: Some(crate::components::toast::ToastKind::Info), duration_ms: None });
                }
            }
            crate::persistence::set_f32(crate::persistence::keys::CUSTOM_THETA_MIN, minv);
            crate::persistence::set_f32(crate::persistence::keys::CUSTOM_THETA_MAX, maxv);
            tmin_state.set(minv);
            tmax_state.set(maxv);
            on_change.emit(((*mode_state).clone(), minv, maxv));
            render_trigger.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
        })
    };

    // Mode select handler
    let on_mode_change = {
        let mode_state = mode_state.clone();
        let on_change = props.on_change.clone();
        let render_trigger = props.render_trigger.clone();
        Callback::from(move |e: Event| {
            if let Some(sel) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                let val = sel.value();
                mode_state.set(val.clone());
                crate::persistence::set_string(crate::persistence::keys::DEFAULT_THETA_MODE, &val);
                // On mode change we emit on_change even if not custom; custom min/max unchanged.
                on_change.emit((val.clone(), crate::persistence::get_f32(crate::persistence::keys::CUSTOM_THETA_MIN, DEFAULT_THETA_MIN), crate::persistence::get_f32(crate::persistence::keys::CUSTOM_THETA_MAX, DEFAULT_THETA_MAX)));
                render_trigger.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
            }
        })
    };

    // Min/max input handlers (update local state only; commit on blur)
    let on_tmin_input = {
        let tmin_state = tmin_state.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(v) = inp.value().parse::<f32>() { tmin_state.set(v); }
            }
        })
    };
    let on_tmax_input = {
        let tmax_state = tmax_state.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(v) = inp.value().parse::<f32>() { tmax_state.set(v); }
            }
        })
    };
    let on_bounds_blur = commit_range.clone();

    let is_custom = (*mode_state) == "Custom";
    html! {
        <section aria-label="Theta Window" class="column gap-2" data-testid="theta-window-section">
            <h5 class="my-0">{"Theta Window"}</h5>
            <div class="field-group" role="group" aria-label="Theta window mode">
                <label for="theta-mode" class="label-xs">{"Mode"}</label>
                <select id="theta-mode" onchange={on_mode_change} class="input-sm" aria-label="Theta window mode" data-testid="theta-mode-select">
                    { for ["HalfSdLeft","HalfSdFull","HalfSdRight","FullSdLeft","FullSdFull","FullSdRight","Custom"].into_iter().map(|m| html!{ <option value={m} selected={(*mode_state)==m}>{ m }</option> }) }
                </select>
            </div>
            <div class="field-group" role="group" aria-label="Custom theta bounds" data-testid="theta-custom-bounds">
                <label for="theta-min" class="label-xs">{"Min"}</label>
                <input id="theta-min" type="number" step="0.001" value={format!("{:.3}", *tmin_state)} oninput={if is_custom { on_tmin_input.clone() } else { Callback::from(|_e: InputEvent| ()) }} onblur={on_bounds_blur.clone()} disabled={!is_custom} class="input-sm" />
                <label for="theta-max" class="label-xs ml-2">{"Max"}</label>
                <input id="theta-max" type="number" step="0.001" value={format!("{:.3}", *tmax_state)} oninput={if is_custom { on_tmax_input.clone() } else { Callback::from(|_e: InputEvent| ()) }} onblur={on_bounds_blur} disabled={!is_custom} class="input-sm" />
            </div>
            <p class="hint" aria-live="polite">{"Shadow Domain span SD = 2·π³. Custom bounds normalized on blur."}</p>
        </section>
    }
}
