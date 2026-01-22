use yew::prelude::*;
use crate::granularity::{GranularityUnits, GRANULARITY_PRESETS, compute_breakpoints, snap};
use crate::formatting::format_compact_f32;
use crate::persistence;

/// Evol/Yarn control panel with four sliders in [0,1].
/// No clamping: out-of-range values are rejected and surface an error toast.
#[derive(Properties, PartialEq, Clone)]
pub struct EvolYarnProps {
    pub preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
    /// Debounced render callback. Emits CompositionChanged after 250 ms of inactivity.
    pub render_trigger: Callback<crate::render_dispatcher::RenderRequest>,
}

#[function_component(EvolYarnPanel)]
pub fn evolyarn_panel(props: &EvolYarnProps) -> Html {
    let toast_api = use_context::<crate::components::toast::ToastApi>();
    // We no longer debounce on every intermediate slider move to avoid focus/pointer loss.
    // Instead, we trigger the render only on interaction end (pointerup or blur) with a short trailing debounce.
    let debounce = use_mut_ref(|| None::<gloo::timers::callback::Timeout>);
    let schedule_render = {
        let debounce = debounce.clone();
        let rt = props.render_trigger.clone();
        Callback::from(move |_: ()| {
            if let Some(t) = debounce.borrow_mut().take() {
                t.cancel();
            }
            let rt2 = rt.clone();
            *debounce.borrow_mut() = Some(gloo::timers::callback::Timeout::new(120, move || {
                rt2.emit(crate::render_dispatcher::RenderRequest::auto(crate::render_dispatcher::RenderCause::CompositionChanged));
            }));
        })
    };

    let set_pair = {
        let preset = props.preset.clone();
        let toast_api = toast_api.clone();
        move |which: &'static str, alpha_opt: Option<f32>, beta_opt: Option<f32>| {
            let mut p = (*preset).clone();
            let (a, b) = match which {
                "evolution" => (p.evolution.alpha, p.evolution.beta),
                _ => (p.yarn.alpha, p.yarn.beta),
            };
            let new_a = alpha_opt.unwrap_or(a);
            let new_b = beta_opt.unwrap_or(b);
            // Validation: strictly reject out-of-range
            let ok = (0.0..=1.0).contains(&new_a) && (0.0..=1.0).contains(&new_b);
            if !ok {
                if let Some(api) = toast_api.as_ref() {
                    api.add.emit(crate::components::toast::ToastRequest {
                        message: format!("{} values must be in [0,1]", which).into(),
                        action_label: None,
                        on_action: None,
                        kind: Some(crate::components::toast::ToastKind::Error),
                        duration_ms: Some(2500),
                    });
                }
                return;
            }
            match which {
                "evolution" => {
                    p.evolution.alpha = new_a;
                    p.evolution.beta = new_b;
                }
                _ => {
                    p.yarn.alpha = new_a;
                    p.yarn.beta = new_b;
                }
            }
            preset.set(p);
        }
    };

    let p = (*props.preset).clone();
    // Granularity state (persisted)
    let granularity_units = {
        let raw = persistence::get_u32(persistence::keys::GRANULARITY_UNITS, 11) as usize; // default 11
        use_state(|| GranularityUnits::Preset(raw))
    };
    let custom_n_input = use_state(|| String::new());
    let show_custom_input = use_state(|| false);
    let breakpoints = {
        let g = granularity_units.clone();
        use_memo((*g).clone(), move |gval: &GranularityUnits| compute_breakpoints(gval.to_value()))
    };
    // Manual override editing states (Option active input value strings)
    let editing_ea = use_state(|| None::<String>);
    let editing_eb = use_state(|| None::<String>);
    let editing_ya = use_state(|| None::<String>);
    let editing_yb = use_state(|| None::<String>);

    // Helper: commit manual override
    let commit_override = {
        let preset = props.preset.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |(which, val_str): (&'static str, String)| {
            if let Ok(v) = val_str.parse::<f32>() {
                if (0.0..=1.0).contains(&v) {
                    let mut p = (*preset).clone();
                    match which {
                        "evolution_alpha" => p.evolution.alpha = v,
                        "evolution_beta" => p.evolution.beta = v,
                        "yarn_alpha" => p.yarn.alpha = v,
                        "yarn_beta" => p.yarn.beta = v,
                        _ => {}
                    }
                    preset.set(p);
                    return;
                }
            }
            if let Some(api) = toast_api.as_ref() {
                api.add.emit(crate::components::toast::ToastRequest {
                    message: format!("Invalid value for {} (must be [0,1])", which).into(),
                    action_label: None,
                    on_action: None,
                    kind: Some(crate::components::toast::ToastKind::Error),
                    duration_ms: Some(2500),
                });
            }
        })
    };

    // Granularity dropdown change
    let on_granularity_change = {
        let granularity_units = granularity_units.clone();
        let show_custom_input = show_custom_input.clone();
        let custom_n_input = custom_n_input.clone();
        Callback::from(move |e: Event| {
            if let Some(sel) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                let val = sel.value();
                if val == "Custom" {
                    show_custom_input.set(true);
                } else {
                    show_custom_input.set(false);
                    if let Ok(n) = val.parse::<usize>() {
                        granularity_units.set(GranularityUnits::Preset(n));
                        persistence::set_u32(persistence::keys::GRANULARITY_UNITS, n as u32);
                    }
                }
                custom_n_input.set(String::new());
            }
        })
    };
    let on_custom_n_blur = {
        let granularity_units = granularity_units.clone();
        let custom_n_input = custom_n_input.clone();
        Callback::from(move |_e: FocusEvent| {
            let raw = (*custom_n_input).trim();
            if let Ok(n) = raw.parse::<usize>() {
                if n > 0 {
                    granularity_units.set(GranularityUnits::Custom(n));
                    persistence::set_u32(persistence::keys::GRANULARITY_UNITS, n as u32);
                }
            }
        })
    };
    let on_custom_n_input = {
        let custom_n_input = custom_n_input.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                custom_n_input.set(inp.value());
            }
        })
    };

    // Snap on slider end (pointerup/blur)
    let snap_and_schedule = {
        let preset = props.preset.clone();
        let schedule_render = schedule_render.clone();
        let breakpoints = breakpoints.clone();
        Callback::from(move |which: &'static str| {
            let mut p = (*preset).clone();
            match which {
                "evolution" => {
                    p.evolution.alpha = snap(p.evolution.alpha, &breakpoints);
                    p.evolution.beta = snap(p.evolution.beta, &breakpoints);
                }
                "yarn" => {
                    p.yarn.alpha = snap(p.yarn.alpha, &breakpoints);
                    p.yarn.beta = snap(p.yarn.beta, &breakpoints);
                }
                _ => {}
            }
            preset.set(p);
            schedule_render.emit(());
        })
    };
    let on_ea_input = {
        let set_pair = set_pair.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(t) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let raw = t.value_as_number() as f32;
                set_pair("evolution", Some(raw), None);
            }
        })
    };
    let on_ea_end = {
        let snap_and_schedule = snap_and_schedule.clone();
        Callback::from(move |_e: web_sys::PointerEvent| snap_and_schedule.emit("evolution"))
    };
    let on_ea_blur = {
        let snap_and_schedule = snap_and_schedule.clone();
        Callback::from(move |_e: web_sys::FocusEvent| snap_and_schedule.emit("evolution"))
    };
    let on_eb_input = {
        let set_pair = set_pair.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(t) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let raw = t.value_as_number() as f32;
                set_pair("evolution", None, Some(raw));
            }
        })
    };
    let on_eb_end = {
        let snap_and_schedule = snap_and_schedule.clone();
        Callback::from(move |_e: web_sys::PointerEvent| snap_and_schedule.emit("evolution"))
    };
    let on_eb_blur = {
        let snap_and_schedule = snap_and_schedule.clone();
        Callback::from(move |_e: web_sys::FocusEvent| snap_and_schedule.emit("evolution"))
    };
    let on_ya_input = {
        let set_pair = set_pair.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(t) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let raw = t.value_as_number() as f32;
                set_pair("yarn", Some(raw), None);
            }
        })
    };
    let on_ya_end = {
        let snap_and_schedule = snap_and_schedule.clone();
        Callback::from(move |_e: web_sys::PointerEvent| snap_and_schedule.emit("yarn"))
    };
    let on_ya_blur = {
        let snap_and_schedule = snap_and_schedule.clone();
        Callback::from(move |_e: web_sys::FocusEvent| snap_and_schedule.emit("yarn"))
    };
    let on_yb_input = {
        let set_pair = set_pair.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(t) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let raw = t.value_as_number() as f32;
                set_pair("yarn", None, Some(raw));
            }
        })
    };
    let on_yb_end = {
        let snap_and_schedule = snap_and_schedule.clone();
        Callback::from(move |_e: web_sys::PointerEvent| snap_and_schedule.emit("yarn"))
    };
    let on_yb_blur = {
        let snap_and_schedule = snap_and_schedule.clone();
        Callback::from(move |_e: web_sys::FocusEvent| snap_and_schedule.emit("yarn"))
    };

    // Manual override interactions (click to edit, Enter commit, Esc cancel)
    // Individual edit starters (avoid moving state handles into a single closure reused multiple times)
    let start_edit_ea = {
        let editing_ea = editing_ea.clone();
        let p = p.clone();
        Callback::from(move |_| editing_ea.set(Some(format_compact_f32(p.evolution.alpha))))
    };
    let start_edit_eb = {
        let editing_eb = editing_eb.clone();
        let p = p.clone();
        Callback::from(move |_| editing_eb.set(Some(format_compact_f32(p.evolution.beta))))
    };
    let start_edit_ya = {
        let editing_ya = editing_ya.clone();
        let p = p.clone();
        Callback::from(move |_| editing_ya.set(Some(format_compact_f32(p.yarn.alpha))))
    };
    let start_edit_yb = {
        let editing_yb = editing_yb.clone();
        let p = p.clone();
        Callback::from(move |_| editing_yb.set(Some(format_compact_f32(p.yarn.beta))))
    };
    let on_edit_key = {
        let editing_ea = editing_ea.clone();
        let editing_eb = editing_eb.clone();
        let editing_ya = editing_ya.clone();
        let editing_yb = editing_yb.clone();
        let commit_override = commit_override.clone();
        Callback::from(move |e: KeyboardEvent| {
            let key = e.key();
            if key == "Enter" {
                if let Some(v) = (*editing_ea).clone() {
                    commit_override.emit(("evolution_alpha", v));
                    editing_ea.set(None);
                }
                if let Some(v) = (*editing_eb).clone() {
                    commit_override.emit(("evolution_beta", v));
                    editing_eb.set(None);
                }
                if let Some(v) = (*editing_ya).clone() {
                    commit_override.emit(("yarn_alpha", v));
                    editing_ya.set(None);
                }
                if let Some(v) = (*editing_yb).clone() {
                    commit_override.emit(("yarn_beta", v));
                    editing_yb.set(None);
                }
            } else if key == "Escape" {
                editing_ea.set(None);
                editing_eb.set(None);
                editing_ya.set(None);
                editing_yb.set(None);
            }
        })
    };
    let on_edit_input = {
        let editing_ea = editing_ea.clone();
        let editing_eb = editing_eb.clone();
        let editing_ya = editing_ya.clone();
        let editing_yb = editing_yb.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let id = inp.id();
                let val = inp.value();
                match id.as_str() {
                    "override-ea" => editing_ea.set(Some(val)),
                    "override-eb" => editing_eb.set(Some(val)),
                    "override-ya" => editing_ya.set(Some(val)),
                    "override-yb" => editing_yb.set(Some(val)),
                    _ => {}
                }
            }
        })
    };
    // Helper to determine if a pending override string is valid numeric in [0,1]
    let is_valid_override = |s: &Option<String>| -> bool {
        if let Some(v) = s {
            if let Ok(f) = v.parse::<f32>() {
                return (0.0..=1.0).contains(&f);
            }
        }
        false
    };
    // Ratio display (k/N) for presets (not shown for Custom). We interpret k as nearest snapped index.
    let granularity_value = granularity_units.to_value();
    let show_ratio = matches!(*granularity_units, GranularityUnits::Preset(_));
    let ratio_for = |val: f32| -> String {
        if !show_ratio {
            return String::new();
        }
        let n = granularity_value;
        if n == 0 {
            return String::new();
        }
        // Determine nearest index among N divisions (N+1 breakpoints).
        let k = (val * n as f32).round() as usize; // ties up
        format!("{}/{}", k, n)
    };

    html! {
        <div class="rail-card rail-card--stack" data-testid="panel-evolyarn" role="region" aria-label="Evolution & Yarn">
            <div class="rail-header">
                <div class="rail-title">{"Evolution & Yarn"}</div>
            </div>

            <div class="rail-section">
                <div class="rail-form-grid" data-testid="granularity-row">
                    <label for="granularity-select" aria-label="Slider granularity">{"Granularity"}</label>
                    <select id="granularity-select" data-testid="granularity-select" onchange={on_granularity_change} aria-label="Slider granularity">
                        { for GRANULARITY_PRESETS.iter().map(|n| html!{ <option value={n.to_string()} selected={granularity_units.to_value()==*n}>{format!("{}", n)}</option> }) }
                        <option value="Custom" selected={*show_custom_input}>{"Custom"}</option>
                    </select>
                    { if *show_custom_input { html!{
                        <input id="granularity-custom" data-testid="granularity-custom-input" type="number" min="1" value={(*custom_n_input).clone()} oninput={on_custom_n_input} onblur={on_custom_n_blur} placeholder="N" aria-label="Custom granularity divisions" />
                    }} else { html!{} } }
                    <span aria-label="Breakpoint count">{format!("{} points", breakpoints.len())}</span>
                </div>
            </div>

            <div class="rail-section">
                <div class="evolyarn-grid" data-testid="evolyarn-grid">
                    <div class="param-block" data-param="ea">
                        <div class="param-row">
                            <label for="slider-e-a" class="param-label">{"Eα"}</label>
                            { if show_ratio { html!{ <span class="param-ratio" data-testid="evol-alpha-ratio">{ratio_for(p.evolution.alpha)}</span> } } else { html!{} } }
                            <button type="button" class="param-value" onclick={start_edit_ea} data-testid="evol-alpha-value-display" aria-label="Edit Eα value">
                                { if let Some(val) = &*editing_ea { let invalid = !is_valid_override(&*editing_ea); html!{<input id="override-ea" class="override-input" type="text" value={val.clone()} oninput={on_edit_input.clone()} onkeydown={on_edit_key.clone()} aria-label="Edit Eα" aria-invalid={invalid.to_string()} data-invalid={invalid.to_string()} />} } else { html!{ format_compact_f32(p.evolution.alpha) } } }
                            </button>
                        </div>
                        <input id="slider-e-a" data-testid="slider-e-a" class="param-slider" type="range" min="0" max="1" step={ if granularity_units.to_value()==10000 { "any".to_string() } else { format!("{}", 1.0f32 / (granularity_units.to_value() as f32)) } }
                            value={format_compact_f32(p.evolution.alpha)} oninput={on_ea_input} onpointerup={on_ea_end.clone()} onblur={on_ea_blur.clone()} />
                    </div>
                    <div class="param-block" data-param="eb">
                        <div class="param-row">
                            <label for="slider-e-b" class="param-label">{"Eβ"}</label>
                            { if show_ratio { html!{ <span class="param-ratio" data-testid="evol-beta-ratio">{ratio_for(p.evolution.beta)}</span> } } else { html!{} } }
                            <button type="button" class="param-value" onclick={start_edit_eb} data-testid="evol-beta-value-display" aria-label="Edit Eβ value">
                                { if let Some(val) = &*editing_eb { let invalid = !is_valid_override(&*editing_eb); html!{<input id="override-eb" class="override-input" type="text" value={val.clone()} oninput={on_edit_input.clone()} onkeydown={on_edit_key.clone()} aria-label="Edit Eβ" aria-invalid={invalid.to_string()} data-invalid={invalid.to_string()} />} } else { html!{ format_compact_f32(p.evolution.beta) } } }
                            </button>
                        </div>
                        <input id="slider-e-b" data-testid="slider-e-b" class="param-slider" type="range" min="0" max="1" step={ if granularity_units.to_value()==10000 { "any".to_string() } else { format!("{}", 1.0f32 / (granularity_units.to_value() as f32)) } }
                            value={format_compact_f32(p.evolution.beta)} oninput={on_eb_input} onpointerup={on_eb_end.clone()} onblur={on_eb_blur.clone()} />
                    </div>
                    <div class="param-block" data-param="ya">
                        <div class="param-row">
                            <label for="slider-y-a" class="param-label">{"Yα"}</label>
                            { if show_ratio { html!{ <span class="param-ratio" data-testid="yarn-alpha-ratio">{ratio_for(p.yarn.alpha)}</span> } } else { html!{} } }
                            <button type="button" class="param-value" onclick={start_edit_ya} data-testid="yarn-alpha-value-display" aria-label="Edit Yα value">
                                { if let Some(val) = &*editing_ya { let invalid = !is_valid_override(&*editing_ya); html!{<input id="override-ya" class="override-input" type="text" value={val.clone()} oninput={on_edit_input.clone()} onkeydown={on_edit_key.clone()} aria-label="Edit Yα" aria-invalid={invalid.to_string()} data-invalid={invalid.to_string()} />} } else { html!{ format_compact_f32(p.yarn.alpha) } } }
                            </button>
                        </div>
                        <input id="slider-y-a" data-testid="slider-y-a" class="param-slider" type="range" min="0" max="1" step={ if granularity_units.to_value()==10000 { "any".to_string() } else { format!("{}", 1.0f32 / (granularity_units.to_value() as f32)) } }
                            value={format_compact_f32(p.yarn.alpha)} oninput={on_ya_input} onpointerup={on_ya_end.clone()} onblur={on_ya_blur.clone()} />
                    </div>
                    <div class="param-block" data-param="yb">
                        <div class="param-row">
                            <label for="slider-y-b" class="param-label">{"Yβ"}</label>
                            { if show_ratio { html!{ <span class="param-ratio" data-testid="yarn-beta-ratio">{ratio_for(p.yarn.beta)}</span> } } else { html!{} } }
                            <button type="button" class="param-value" onclick={start_edit_yb} data-testid="yarn-beta-value-display" aria-label="Edit Yβ value">
                                { if let Some(val) = &*editing_yb { let invalid = !is_valid_override(&*editing_yb); html!{<input id="override-yb" class="override-input" type="text" value={val.clone()} oninput={on_edit_input} onkeydown={on_edit_key.clone()} aria-label="Edit Yβ" aria-invalid={invalid.to_string()} data-invalid={invalid.to_string()} />} } else { html!{ format_compact_f32(p.yarn.beta) } } }
                            </button>
                        </div>
                        <input id="slider-y-b" data-testid="slider-y-b" class="param-slider" type="range" min="0" max="1" step={ if granularity_units.to_value()==10000 { "any".to_string() } else { format!("{}", 1.0f32 / (granularity_units.to_value() as f32)) } }
                            value={format_compact_f32(p.yarn.beta)} oninput={on_yb_input} onpointerup={on_yb_end.clone()} onblur={on_yb_blur.clone()} />
                    </div>
                </div>
            </div>
        </div>
    }
}
