//! ThetaWindowSection — modular theta/domain controls for PF Synth Controls panel.
//! Style Norm (Task 60 refinement):
//! - Matches other parameter subsections: `<section class="column">` + `<h5>` heading.
//! - Block-above labels for inputs; 8px horizontal gap between Min/Max.
//! - Error feedback single line below bounds group; linked via `aria-describedby`.
//! - Uses tokenized form styles loaded via `utilities/forms.css`.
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
use crate::validation::{validate_theta_domain, ValidationError};
use crate::formatting::format_compact_f32;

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
    // Raw input text states (allow temporary invalid text before blur commit)
    let tmin_input = use_state(|| format_compact_f32(*tmin_state));
    let tmax_input = use_state(|| format_compact_f32(*tmax_state));
    let error_state: UseStateHandle<Option<String>> = use_state(|| None);

    // Commit helper: normalize custom bounds & persist; emit callbacks/render.
    let commit_range = {
        let tmin_state = tmin_state.clone();
        let tmax_state = tmax_state.clone();
        let tmin_input = tmin_input.clone();
        let tmax_input = tmax_input.clone();
        let mode_state = mode_state.clone();
        let toast_api = toast_api.clone();
        let on_change = props.on_change.clone();
        let render_trigger = props.render_trigger.clone();
        let error_state = error_state.clone();
        Callback::from(move |_e: FocusEvent| {
            // Attempt parse from raw input strings
            let parsed_min = tmin_input.parse::<f32>().ok();
            let parsed_max = tmax_input.parse::<f32>().ok();
            match validate_theta_domain(parsed_min, parsed_max) {
                Err(e) => {
                    error_state.set(Some(e.to_string()));
                    // Do not commit or trigger render.
                    return;
                }
                Ok(()) => {
                    error_state.set(None);
                }
            }
            let pm = parsed_min.unwrap();
            let px = parsed_max.unwrap();
            let ((minv, maxv), swapped, clamped) = crate::theta::normalize_custom_bounds(pm, px);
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
            on_change.emit(((*mode_state).clone(), minv, maxv));
            render_trigger.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
        })
    };

    // Mode select handler
    let on_mode_change = {
        let mode_state = mode_state.clone();
        let on_change = props.on_change.clone();
        let render_trigger = props.render_trigger.clone();
        let tmin_state = tmin_state.clone();
        let tmax_state = tmax_state.clone();
        let tmin_input = tmin_input.clone();
        let tmax_input = tmax_input.clone();
        Callback::from(move |e: Event| {
            if let Some(sel) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                let val = sel.value();
                mode_state.set(val.clone());
                crate::persistence::set_string(crate::persistence::keys::DEFAULT_THETA_MODE, &val);
                // Derive display range for non-Custom modes using preset_range; for Custom keep persisted bounds.
                let custom_min = crate::persistence::get_f32(crate::persistence::keys::CUSTOM_THETA_MIN, DEFAULT_THETA_MIN);
                let custom_max = crate::persistence::get_f32(crate::persistence::keys::CUSTOM_THETA_MAX, DEFAULT_THETA_MAX);
                let mode = crate::theta::ThetaWindow::from_code(&val);
                let (disp_min, disp_max) = crate::theta::preset_range(mode, custom_min, custom_max);
                // Update local input states to reflect effective range (autofill) even for non-Custom.
                tmin_input.set(format_compact_f32(disp_min));
                tmax_input.set(format_compact_f32(disp_max));
                // If user switches away from Custom we do NOT overwrite persisted custom bounds; we only show effective.
                if mode != crate::theta::ThetaWindow::Custom {
                    tmin_state.set(custom_min); // keep underlying custom values unchanged
                    tmax_state.set(custom_max);
                }
                on_change.emit((val.clone(), disp_min, disp_max));
                render_trigger.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
            }
        })
    };

    // Min/max input handlers (update local state only; commit on blur)
    let on_tmin_input = {
        let tmin_input = tmin_input.clone();
        let tmax_input_ref = tmax_input.clone();
        let error_state = error_state.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let val = inp.value();
                tmin_input.set(val.clone());
                // Live validation (soft) only if both parsable
                let parsed_min = val.parse::<f32>().ok();
                let parsed_max = (*tmax_input_ref).parse::<f32>().ok();
                if parsed_min.is_some() && parsed_max.is_some() {
                    if let Err(e) = validate_theta_domain(parsed_min, parsed_max) {
                        error_state.set(Some(e.to_string()));
                    } else {
                        error_state.set(None);
                    }
                } else {
                    error_state.set(Some(ValidationError::ParseError.to_string()));
                }
            }
        })
    };
    let on_tmax_input = {
        let tmax_input = tmax_input.clone();
        let tmin_input_ref = tmin_input.clone();
        let error_state = error_state.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let val = inp.value();
                tmax_input.set(val.clone());
                let parsed_min = (*tmin_input_ref).parse::<f32>().ok();
                let parsed_max = val.parse::<f32>().ok();
                if parsed_min.is_some() && parsed_max.is_some() {
                    if let Err(e) = validate_theta_domain(parsed_min, parsed_max) {
                        error_state.set(Some(e.to_string()));
                    } else {
                        error_state.set(None);
                    }
                } else {
                    error_state.set(Some(ValidationError::ParseError.to_string()));
                }
            }
        })
    };
    let on_bounds_blur = commit_range.clone();

    let is_custom = (*mode_state) == "Custom";
    let error_id = "theta-error";
    // Always keep describedby pointing to error container so screen readers announce changes.
    let describedby = Some(error_id);
    html! {
        <section aria-label="Theta Window" class="column theta-window-section" data-testid="theta-window-section">
            <h5 class="my-0" id="theta-window-heading">{"Theta Window"}</h5>
            <div class="tw-mode-group" role="group" aria-labelledby="theta-window-heading">
                <label for="theta-mode" class="tw-label">{"Mode"}</label>
                <select id="theta-mode" onchange={on_mode_change} class="tw-select" aria-label="Theta window mode" data-testid="theta-mode-select" aria-describedby={describedby.clone()}>
                    { for ["HalfSdLeft","HalfSdFull","HalfSdRight","FullSdLeft","FullSdFull","FullSdRight","Custom"].into_iter().map(|m| html!{ <option value={m} selected={(*mode_state)==m}>{ m }</option> }) }
                </select>
            </div>
            <div class="tw-bounds-group" role="group" aria-label="Custom theta bounds" data-testid="theta-custom-bounds">
                <label class="tw-label" for="theta-min">{"Bounds"}</label>
                <div class="tw-bounds-row">
                    <div class="tw-bounds-col">
                        <label for="theta-min" class="tw-sublabel">{"Min"}</label>
                        <input id="theta-min" type="number" step="0.001" value={(*tmin_input).clone()} oninput={if is_custom { on_tmin_input.clone() } else { Callback::from(|_e: InputEvent| ()) }} onblur={on_bounds_blur.clone()} disabled={!is_custom} class={classes!("tw-input", if error_state.is_some() {"tw-input-invalid"} else {""})} aria-describedby={describedby.clone()} />
                    </div>
                    <div class="tw-bounds-col">
                        <label for="theta-max" class="tw-sublabel">{"Max"}</label>
                        <input id="theta-max" type="number" step="0.001" value={(*tmax_input).clone()} oninput={if is_custom { on_tmax_input.clone() } else { Callback::from(|_e: InputEvent| ()) }} onblur={on_bounds_blur} disabled={!is_custom} class={classes!("tw-input", if error_state.is_some() {"tw-input-invalid"} else {""})} aria-describedby={describedby.clone()} />
                    </div>
                </div>
            </div>
            <div id={error_id} class={classes!("tw-error", if error_state.is_some() {"visible"} else {""})} role="alert" aria-live="polite">
                { if let Some(err) = &*error_state { err.clone() } else { String::new() } }
            </div>
            <div class="tw-hint" aria-live="polite">{"Shadow Domain span SD = 2·π³. Custom bounds normalized on blur."}</div>
        </section>
    }
}
