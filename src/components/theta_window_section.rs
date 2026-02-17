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
//! - Invokes provided render dispatcher callback when effective range changes.
//!
//! Props contract (FRP, minimal):
//! - `on_change`: Callback invoked after committing a change (mode or bounds) with tuple (DomainMode, min, max).
//! - `render_trigger`: Callback<RenderRequest> – used to request auto render on composition changes.
//! Determinism: No timers; debounced behavior left to parent if desired.
use yew::prelude::*;
use crate::model::trace::TraceThetaPreset;
use crate::formatting::format_compact_f32;
use crate::theta::THETA_PRESET_CATALOG;
use crate::validation::{validate_theta_domain, ValidationError};

#[derive(Properties, PartialEq, Clone)]
pub struct ThetaWindowSectionProps {
    pub render_trigger: Callback<crate::render_dispatcher::RenderRequest>,
    pub on_change: Callback<(TraceThetaPreset, f32, f32)>,
    pub active_preset: TraceThetaPreset,
    pub active_min: f32,
    pub active_max: f32,
}

fn preset_label(preset: &TraceThetaPreset) -> &'static str {
    match preset {
        TraceThetaPreset::A => "A (-8pi,-6pi]",
        TraceThetaPreset::B => "B (-6pi,-4pi]",
        TraceThetaPreset::C => "C (-4pi,-2pi]",
        TraceThetaPreset::D => "D (-2pi,0]",
        TraceThetaPreset::E => "E [0,2pi]",
        TraceThetaPreset::F => "F [2pi,4pi]",
        TraceThetaPreset::G => "G [4pi,6pi]",
        TraceThetaPreset::H => "H [6pi,8pi]",
        TraceThetaPreset::Entire => "Entire [-8pi,8pi]",
        TraceThetaPreset::Left => "Left [-8pi,0)",
        TraceThetaPreset::LeftOuter => "LeftOuter [-8pi,-4pi)",
        TraceThetaPreset::LeftInner => "LeftInner [-4pi,0)",
        TraceThetaPreset::Right => "Right (0,8pi]",
        TraceThetaPreset::RightInner => "RightInner (0,4pi]",
        TraceThetaPreset::RightOuter => "RightOuter (4pi,8pi]",
        TraceThetaPreset::Custom(..) => "Custom",
    }
}

#[function_component(ThetaWindowSection)]
pub fn theta_window_section(props: &ThetaWindowSectionProps) -> Html {
    // Initialize from the active trace preset + bounds provided by the parent.
    let initial_preset = props.active_preset.clone();
    let mode_state = use_state(|| initial_preset.clone());
    let initial_window = match initial_preset.window() {
        Some((a, b)) => (a as f32, b as f32),
        None => (props.active_min, props.active_max),
    };
    let tmin_state = use_state(|| initial_window.0);
    let tmax_state = use_state(|| initial_window.1);
    // Raw input text states (allow temporary invalid text before blur commit)
    let tmin_input = use_state(|| format_compact_f32(initial_window.0));
    let tmax_input = use_state(|| format_compact_f32(initial_window.1));
    let error_state: UseStateHandle<Option<String>> = use_state(|| None);

    // Sync local state when the parent-provided active preset or bounds change.
    {
        let mode_state = mode_state.clone();
        let tmin_state = tmin_state.clone();
        let tmax_state = tmax_state.clone();
        let tmin_input = tmin_input.clone();
        let tmax_input = tmax_input.clone();
        let deps = (props.active_preset.clone(), props.active_min, props.active_max);
        use_effect_with(deps, move |(preset, min, max)| {
            mode_state.set(preset.clone());
            let (disp_min, disp_max) = match preset.window() {
                Some((a, b)) => (a as f32, b as f32),
                None => (*min, *max),
            };
            tmin_state.set(disp_min);
            tmax_state.set(disp_max);
            tmin_input.set(format_compact_f32(disp_min));
            tmax_input.set(format_compact_f32(disp_max));
            || ()
        });
    }

    // Commit helper: normalize custom bounds & persist; emit callbacks/render.
    let commit_range = {
        let tmin_state = tmin_state.clone();
        let tmax_state = tmax_state.clone();
        let tmin_input = tmin_input.clone();
        let tmax_input = tmax_input.clone();
        let mode_state = mode_state.clone();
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
            }
            let new_preset = TraceThetaPreset::Custom(minv as f64, maxv as f64);
            tmin_state.set(minv);
            tmax_state.set(maxv);
            mode_state.set(new_preset.clone());
            crate::log(&format!("theta_window: commit custom [{:.3},{:.3}]", minv, maxv));
            on_change.emit((new_preset, minv, maxv));
            render_trigger.emit(crate::render_dispatcher::RenderRequest::auto(crate::render_dispatcher::RenderCause::CompositionChanged));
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
                let custom_min = *tmin_state;
                let custom_max = *tmax_state;
                let new_preset = match crate::theta::theta_preset_from_code(&val) {
                    Some(p) => p,
                    None => TraceThetaPreset::Custom(custom_min as f64, custom_max as f64),
                };
                let (disp_min, disp_max) = match new_preset.window() {
                    Some((a, b)) => (a as f32, b as f32),
                    None => (custom_min, custom_max),
                };
                tmin_input.set(format_compact_f32(disp_min));
                tmax_input.set(format_compact_f32(disp_max));
                if matches!(new_preset, TraceThetaPreset::Custom(_, _)) {
                    tmin_state.set(custom_min);
                    tmax_state.set(custom_max);
                } else {
                    tmin_state.set(disp_min);
                    tmax_state.set(disp_max);
                }
                mode_state.set(new_preset.clone());
                crate::log(&format!("theta_window: mode change -> {:?} (disp [{:.3},{:.3}])", new_preset, disp_min, disp_max));
                on_change.emit((new_preset, disp_min, disp_max));
                render_trigger.emit(crate::render_dispatcher::RenderRequest::auto(crate::render_dispatcher::RenderCause::CompositionChanged));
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

    let is_custom = matches!(&*mode_state, TraceThetaPreset::Custom(_, _));
    let error_id = "theta-error";
    // Always keep describedby pointing to error container so screen readers announce changes.
    let describedby = Some(error_id);
    let current_code = (*mode_state).code().to_string();
    html! {
        <section aria-label="Theta Window" class="column theta-window-section" data-testid="theta-window-section">
            <h5 class="my-0" id="theta-window-heading">{"Theta Window"}</h5>
            <div class="tw-mode-group" role="group" aria-labelledby="theta-window-heading">
                <label for="theta-mode" class="tw-label">{"Mode"}</label>
                <select id="theta-mode" value={current_code.clone()} onchange={on_mode_change} class="tw-select" aria-label="Theta window mode" data-testid="theta-mode-select" aria-describedby={describedby.clone()}>
                    { for THETA_PRESET_CATALOG.iter().map(|tp| {
                        let code = tp.code();
                        let is_sel = match &*mode_state { TraceThetaPreset::Custom(_, _) => false, m => m == tp };
                        html!{ <option value={code} selected={is_sel}>{ preset_label(tp) }</option> }
                    }) }
                    <option value="Custom" selected={matches!(&*mode_state, TraceThetaPreset::Custom(_, _))}>{"Custom"}</option>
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
            <div class="tw-hint" aria-live="polite">{"Shadow Domain span SD = 8·π. Custom bounds normalized on blur."}</div>
        </section>
    }
}
