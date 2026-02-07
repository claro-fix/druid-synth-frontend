use yew::prelude::*;
use gloo_timers::callback::Timeout;

use crate::components::canvas_store::use_canvas_store;
use crate::components::color_chip::ColorChip;
use crate::components::color_picker::ColorPicker;
use crate::components::toast::{ToastApi, ToastKind, ToastRequest};
use crate::layer_validation::{validate_non_negative, validate_r_scale_px, validate_stroke_width, validate_theta_range};
use crate::model::layer_meta::LayerMeta;
use crate::model::trace::{ShadingPreset, TraceRenderMode, TraceState, TraceThetaPreset};
use south_north::canvas::{CanvasEntry, CanvasFill, RenderMode};
use south_north::style::{BlendMode, Color, Stroke};
use web_sys::MouseEvent;
use crate::theta::{ALL_THETA_PRESETS, PRESET_MATCH_EPS, THETA_PRESET_CATALOG};

// Update trace state for a specific layer index using the provided mutator.
// Ensures a trace exists and clamps the selected index after mutation.
fn update_trace_at<F: FnOnce(&mut TraceState)>(metas: UseStateHandle<Vec<LayerMeta>>, selected_trace: UseStateHandle<usize>, layer_idx: usize, mutator: F) {
    let mut metas_v = (*metas).clone();
    if let Some(meta) = metas_v.get_mut(layer_idx) {
        if meta.traces.is_empty() {
            meta.traces.push(TraceState::default());
        }
        let cur = (*selected_trace).min(meta.traces.len().saturating_sub(1));
        if let Some(trace) = meta.traces.get_mut(cur) {
            mutator(trace);
        }
        let cur = cur.min(meta.traces.len().saturating_sub(1));
        selected_trace.set(cur);
    }
    metas.set(metas_v);
}

// Update a specific trace by index (avoids reliance on `selected_trace` when mutating non-selected rows).
fn update_trace_at_idx<F: FnOnce(&mut TraceState)>(metas: UseStateHandle<Vec<LayerMeta>>, layer_idx: usize, trace_idx: usize, mutator: F) {
    let mut metas_v = (*metas).clone();
    if let Some(meta) = metas_v.get_mut(layer_idx) {
        if meta.traces.is_empty() {
            meta.traces.push(TraceState::default());
        }
        let cur = trace_idx.min(meta.traces.len().saturating_sub(1));
        if let Some(trace) = meta.traces.get_mut(cur) {
            mutator(trace);
        }
    }
    metas.set(metas_v);
}

fn display_theta_preset(trace: &TraceState) -> TraceThetaPreset {
    // If the user explicitly chose `Custom`, respect that choice and do not auto-match.
    if matches!(trace.theta_preset, TraceThetaPreset::Custom(_, _)) {
        return trace.theta_preset.clone();
    }
    // For non-custom stored presets, prefer a canonical match based on the numeric window
    // (helps idempotence when values are persisted numerically). Fall back to the stored preset.
    match TraceThetaPreset::match_window(trace.theta_start, trace.theta_end, PRESET_MATCH_EPS) {
        Some(p) => p,
        None => trace.theta_preset.clone(),
    }
}

// Derive a display preset from a `CanvasEntry`'s numeric theta window.
fn display_theta_preset_for_entry(entry: &CanvasEntry) -> TraceThetaPreset {
    match TraceThetaPreset::match_window(entry.theta.start, entry.theta.end, PRESET_MATCH_EPS) {
        Some(p) => p,
        None => TraceThetaPreset::Custom(entry.theta.start, entry.theta.end),
    }
}

// Return the numeric theta window (min,max) for a named preset, if available.
fn trace_preset_window(preset: &TraceThetaPreset) -> Option<(f64, f64)> {
    preset.window()
}

// Human-readable label for a theta preset describing its interval.
fn trace_preset_label(preset: &TraceThetaPreset) -> &'static str {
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

#[derive(Properties, Clone, PartialEq)]
pub struct LayerInspectorProps {
    #[prop_or(false)]
    pub embedded: bool,
}

fn emit_error(api: &Option<ToastApi>, msg: String) {
    if let Some(toast) = api.as_ref() {
        toast.add.emit(ToastRequest { message: msg, action_label: None, on_action: None, kind: Some(ToastKind::Error), duration_ms: Some(2200) });
    }
}

fn format_percent(v: f64) -> String {
    if !v.is_finite() {
        return String::new();
    }
    let p = v * 100.0;
    let eps = 1e-9;
    if (p - p.round()).abs() < eps {
        return format!("{}%", p.round() as i64);
    }
    if (p * 10.0 - (p * 10.0).round()).abs() < eps {
        return format!("{:.1}%", p);
    }
    format!("{:.3}%", p)
}

fn with_stroke_style(entry: &CanvasEntry, mode: RenderMode) -> CanvasEntry {
    let mut updated = entry.clone();
    let stroke_width = updated.style.stroke.map(|s| s.width).unwrap_or(2.0);
    let base_color = updated
        .style
        .stroke
        .map(|s| s.color)
        .or_else(|| match updated.style.fill {
            CanvasFill::Flat { color, .. } => Some(color),
            _ => None,
        })
        .unwrap_or(Color::WHITE);

    updated.theta.mode = mode;
    updated.style.stroke = Some(Stroke::new(stroke_width, base_color));

    match mode {
        RenderMode::Points => {
            updated.style.fill = CanvasFill::Flat { color: base_color, alpha: 1.0 };
        }
        RenderMode::Path => {
            updated.style.fill = CanvasFill::Stroke;
        }
    }

    updated
}

// Props for small layer sections: an entry and an on_change callback.
#[derive(Properties, Clone)]
pub struct LayerSectionProps {
    pub entry: CanvasEntry,
    pub on_change: Callback<CanvasEntry>,
}

// Force re-render: this type never `eq` to ensure the UI updates when internals change.
impl PartialEq for LayerSectionProps {
    fn eq(&self, _other: &Self) -> bool {
        false
    }
}

// Growth knobs: handlers for numeric inputs (yarn/evolution/scale).
// Validate inputs and emit updates via the provided `on_change` callback.
#[function_component(LayerArgsSection)]
pub fn layer_args_section(props: &LayerSectionProps) -> Html {
    let toast_api = use_context::<ToastApi>();

    let on_yarn_alpha_commit = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |v: f64| {
            match validate_non_negative("Yarn alpha", v) {
                Ok(vv) => {
                    let mut updated = entry.clone();
                    updated.args.y_alpha = vv;
                    on_change.emit(updated);
                }
                Err(msg) => emit_error(&toast_api, msg),
            }
        })
    };
    let on_yarn_beta_commit = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |v: f64| {
            match validate_non_negative("Yarn beta", v) {
                Ok(vv) => {
                    let mut updated = entry.clone();
                    updated.args.y_beta = vv;
                    on_change.emit(updated);
                }
                Err(msg) => emit_error(&toast_api, msg),
            }
        })
    };
    let on_evol_alpha_commit = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |v: f64| {
            match validate_non_negative("Evolution alpha", v) {
                Ok(vv) => {
                    let mut updated = entry.clone();
                    updated.args.e_alpha = vv;
                    on_change.emit(updated);
                }
                Err(msg) => emit_error(&toast_api, msg),
            }
        })
    };
    let on_evol_beta_commit = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |v: f64| {
            match validate_non_negative("Evolution beta", v) {
                Ok(vv) => {
                    let mut updated = entry.clone();
                    updated.args.e_beta = vv;
                    on_change.emit(updated);
                }
                Err(msg) => emit_error(&toast_api, msg),
            }
        })
    };
    let on_r_scale_commit = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |v: f64| {
            match validate_r_scale_px(v) {
                Ok(vv) => {
                    let mut updated = entry.clone();
                    updated.args.r_scale_px = vv;
                    on_change.emit(updated);
                }
                Err(msg) => emit_error(&toast_api, msg),
            }
        })
    };

    // Single dropdown for growth knobs panel: choose N from the canonical options.
    let step_options: Vec<usize> = vec![1usize, 2, 3, 4, 5, 27, 625];
    let selected_n = use_state(|| 4usize);
    let on_step_change = {
        let selected_n = selected_n.clone();
        Callback::from(move |e: Event| {
            if let Some(sel) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                if let Ok(v) = sel.value().parse::<usize>() {
                    selected_n.set(v);
                }
            }
        })
    };
    html! {
        <div class="rail-card rail-card--stack" data-testid="panel-growth-knobs">
            <div class="rail-header">
                <div class="rail-title">{"Growth Knobs"}</div>
            </div>
            <div class="rail-section">
                <div class="growth-knobs-card rail-form-grid">
                    <label class="column">
                        <span class="caption text-dim">{"Steps"}</span>
                        <select
                            id={"growth-knobs-steps".to_string()}
                            class="select"
                            value={format!("{}", *selected_n)}
                            onchange={on_step_change.clone()}
                        >
                            { for step_options.iter().map(|n| {
                                let n_str = format!("{}", n);
                                let is_selected = *n == *selected_n;
                                html! { <option value={n_str.clone()} selected={is_selected}>{ n_str }</option> }
                            }) }
                        </select>
                    </label>

                    <div class="growth-knob-row" data-testid="growth-knob-row-yarn-alpha">
                        <div class="growth-knob-label">
                            <div style="display:flex;justify-content:space-between;align-items:center;width:100%;">
                                <span class="caption text-dim">{"Yarn α"}</span>
                                <span class="caption number-slider__percent">{ format_percent(props.entry.args.y_alpha) }</span>
                            </div>
                        </div>
                        <div class="growth-knob-control">
                            <crate::components::DiscreteNumberSlider
                                value={props.entry.args.y_alpha}
                                min={0.0}
                                max={2.0}
                                d_step={*selected_n * 2}
                                d_step_options={step_options.clone()}
                                show_ratio={false}
                                disabled={false}
                                id={Some(String::from("yarn-alpha"))}
                                name={Some(String::from("yarn_alpha"))}
                                on_commit={on_yarn_alpha_commit.clone()}
                            />
                        </div>
                    </div>

                    <div class="growth-knob-row" data-testid="growth-knob-row-yarn-beta">
                        <div class="growth-knob-label">
                            <div style="display:flex;justify-content:space-between;align-items:center;width:100%;">
                                <span class="caption text-dim">{"Yarn β"}</span>
                                <span class="caption number-slider__percent">{ format_percent(props.entry.args.y_beta) }</span>
                            </div>
                        </div>
                        <div class="growth-knob-control">
                            <crate::components::DiscreteNumberSlider
                                value={props.entry.args.y_beta}
                                min={0.0}
                                max={2.0}
                                d_step={*selected_n * 2}
                                d_step_options={step_options.clone()}
                                show_ratio={false}
                                disabled={false}
                                id={Some(String::from("yarn-beta"))}
                                name={Some(String::from("yarn_beta"))}
                                on_commit={on_yarn_beta_commit.clone()}
                            />
                        </div>
                    </div>

                    <div class="growth-knob-row" data-testid="growth-knob-row-evolution-alpha">
                        <div class="growth-knob-label">
                            <div style="display:flex;justify-content:space-between;align-items:center;width:100%;">
                                <span class="caption text-dim">{"Evolution α"}</span>
                                <span class="caption number-slider__percent">{ format_percent(props.entry.args.e_alpha) }</span>
                            </div>
                        </div>
                        <div class="growth-knob-control">
                            <crate::components::DiscreteNumberSlider
                                value={props.entry.args.e_alpha}
                                min={0.0}
                                max={1.0}
                                d_step={*selected_n}
                                d_step_options={step_options.clone()}
                                show_ratio={true}
                                disabled={false}
                                id={Some(String::from("evolution-alpha"))}
                                name={Some(String::from("e_alpha"))}
                                on_commit={on_evol_alpha_commit.clone()}
                            />
                        </div>
                    </div>

                    <div class="growth-knob-row" data-testid="growth-knob-row-evolution-beta">
                        <div class="growth-knob-label">
                            <div style="display:flex;justify-content:space-between;align-items:center;width:100%;">
                                <span class="caption text-dim">{"Evolution β"}</span>
                                <span class="caption number-slider__percent">{ format_percent(props.entry.args.e_beta) }</span>
                            </div>
                        </div>
                        <div class="growth-knob-control">
                            <crate::components::DiscreteNumberSlider
                                value={props.entry.args.e_beta}
                                min={0.0}
                                max={1.0}
                                d_step={*selected_n}
                                d_step_options={step_options.clone()}
                                show_ratio={true}
                                disabled={false}
                                id={Some(String::from("evolution-beta"))}
                                name={Some(String::from("e_beta"))}
                                on_commit={on_evol_beta_commit.clone()}
                            />
                        </div>
                    </div>

                    <div class="growth-knob-row" data-testid="growth-knob-row-r-scale-px">
                        <div class="growth-knob-label">
                            <span class="caption text-dim">{"Zoom Factor"}</span>
                        </div>
                        <div class="growth-knob-control">
                            <crate::components::DiscreteNumberSlider
                                value={props.entry.args.r_scale_px}
                                min={120.0}
                                max={2000.0}
                                d_step={94}
                                d_step_options={vec![1usize,2,3,4,5,27,625]}
                                show_ratio={false}
                                disabled={false}
                                id={Some(String::from("r-scale-px"))}
                                name={Some(String::from("r_scale_px"))}
                                on_commit={on_r_scale_commit.clone()}
                            />
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}

#[function_component(LayerThetaSection)]
pub fn layer_theta_section(props: &LayerSectionProps) -> Html {
    let toast_api = use_context::<ToastApi>();
    let on_start = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(raw) = inp.value().parse::<f64>() {
                    match validate_theta_range(raw, entry.theta.end) {
                        Ok((start, end)) => {
                            let mut updated = entry.clone();
                            updated.theta.start = start;
                            updated.theta.end = end;
                            on_change.emit(updated);
                        }
                        Err(msg) => emit_error(&toast_api, msg),
                    }
                }
            }
        })
    };
    let on_samples = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(raw) = inp.value().parse::<usize>() {
                    if raw == 0 {
                        emit_error(&toast_api, "samples must be > 0".into());
                        return;
                    }
                    let mut updated = entry.clone();
                    updated.theta.samples = raw;
                    on_change.emit(updated);
                }
            }
        })
    };
    let on_theta_window_change = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        Callback::from(move |(preset, minv, maxv): (TraceThetaPreset, f32, f32)| {
            let mut updated = entry.clone();
            match preset {
                TraceThetaPreset::Custom(_, _) => {
                    updated.theta.start = minv as f64;
                    updated.theta.end = maxv as f64;
                }
                _other => {
                    if let Some((a, b)) = trace_preset_window(&preset) {
                        updated.theta.start = a;
                        updated.theta.end = b;
                    }
                }
            }
            on_change.emit(updated);
        })
    };
    let theta_start_timer = use_mut_ref(|| Option::<Timeout>::None);
    let theta_end_timer = use_mut_ref(|| Option::<Timeout>::None);
    let active_preset = display_theta_preset_for_entry(&props.entry);
    let active_min = props.entry.theta.start as f32;
    let active_max = props.entry.theta.end as f32;

    html! {
        <div class="stack-8" data-testid="layer-theta-section">
            <div class="rail-form-grid">
                <label class="column" aria-label="Theta samples">
                    <span class="caption text-dim">{"Samples"}</span>
                    <input type="number" min="1" step="1" value={props.entry.theta.samples.to_string()} oninput={on_samples} class="input" />
                </label>
            </div>
            <crate::components::theta_window_section::ThetaWindowSection
                render_trigger={Callback::from(|_rt: crate::render_dispatcher::RenderRequest| {})}
                on_change={on_theta_window_change}
                active_preset={active_preset}
                active_min={active_min}
                active_max={active_max}
            />
        </div>
    }
}

#[function_component(LayerStyleSection)]
pub fn layer_style_section(props: &LayerSectionProps) -> Html {
    let toast_api = use_context::<ToastApi>();
    let stroke_style = props.entry.theta.mode;
    let is_points = matches!(stroke_style, RenderMode::Points);
    let stroke_width = props.entry.style.stroke.map(|s| s.width).unwrap_or(2.0);
    let primary_color = props
        .entry
        .style
        .stroke
        .map(|s| s.color)
        .or_else(|| match props.entry.style.fill {
            CanvasFill::Flat { color, .. } => Some(color),
            _ => None,
        })
        .unwrap_or(Color::WHITE);
    let blend_mode = props.entry.style.blend_mode;
    let fill_enabled = matches!(props.entry.style.fill, CanvasFill::Flat { .. });
    let fill_color = match props.entry.style.fill {
        CanvasFill::Flat { color, alpha } => Color::new(color.r, color.g, color.b, (color.a * alpha).clamp(0.0, 1.0)),
        _ => Color::WHITE,
    };
    let stroke_picker_open = use_state(|| false);
    let fill_picker_open = use_state(|| false);
    {
        let fill_picker_open = fill_picker_open.clone();
        use_effect_with(fill_enabled, move |enabled| {
            if !*enabled {
                fill_picker_open.set(false);
            }
            || ()
        });
    }

    let on_set_style_contour = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        Callback::from(move |_| {
            let updated = with_stroke_style(&entry, RenderMode::Path);
            on_change.emit(updated);
        })
    };
    let on_set_style_points = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        Callback::from(move |_| {
            let updated = with_stroke_style(&entry, RenderMode::Points);
            on_change.emit(updated);
        })
    };
    let on_primary_color = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        Callback::from(move |color: Color| {
            let mut updated = entry.clone();
            let width = updated.style.stroke.map(|s| s.width).unwrap_or(1.0);
            updated.style.stroke = Some(Stroke::new(width, color));
            if matches!(updated.theta.mode, RenderMode::Points) {
                updated.style.fill = CanvasFill::Flat { color, alpha: 1.0 };
            }
            on_change.emit(updated);
        })
    };
    let on_stroke_width = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(raw) = inp.value().parse::<f32>() {
                    match validate_stroke_width(raw) {
                        Ok(v) => {
                            let mut updated = entry.clone();
                            if let Some(stroke) = &mut updated.style.stroke {
                                stroke.width = v;
                            } else {
                                updated.style.stroke = Some(Stroke::new(v, Color::WHITE));
                            }
                            on_change.emit(updated);
                        }
                        Err(msg) => emit_error(&toast_api, msg),
                    }
                }
            }
        })
    };
    let on_toggle_fill = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        Callback::from(move |_| {
            let mut updated = entry.clone();
            updated.style.fill = match updated.style.fill {
                CanvasFill::Stroke => CanvasFill::flat(Color::WHITE),
                CanvasFill::Flat { .. } => CanvasFill::Stroke,
                other => other,
            };
            on_change.emit(updated);
        })
    };
    let on_fill_color = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        Callback::from(move |color: Color| {
            let mut updated = entry.clone();
            let alpha = match updated.style.fill {
                CanvasFill::Flat { alpha, .. } => alpha,
                _ => 1.0,
            };
            updated.style.fill = CanvasFill::Flat { color, alpha };
            on_change.emit(updated);
        })
    };
    let on_blend_change = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        Callback::from(move |e: Event| {
            if let Some(sel) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                let val = sel.value();
                let blend = match val.as_str() {
                    "Add" => BlendMode::Add,
                    "Multiply" => BlendMode::Multiply,
                    "Screen" => BlendMode::Screen,
                    "Difference" => BlendMode::Difference,
                    "Overlay" => BlendMode::Overlay,
                    _ => BlendMode::Normal,
                };
                let mut updated = entry.clone();
                updated.style.blend_mode = blend;
                on_change.emit(updated);
            }
        })
    };

    html! {
        <div class="stack-8" data-testid="layer-style-section">
            <div class="rail-form-grid">
                <div class="column" aria-label="Stroke style">
                    <span class="caption text-dim">{"Stroke Style"}</span>
                    <div class="row gap-4 items-center">
                        <button
                            class={classes!("btn", if matches!(stroke_style, RenderMode::Path) { "btn-primary" } else { "btn-ghost" })}
                            aria-pressed={matches!(stroke_style, RenderMode::Path).to_string()}
                            onclick={on_set_style_contour.clone()}
                            data-testid="style-stroke-style-contour"
                        >
                            {"Contour"}
                        </button>
                        <button
                            class={classes!("btn", if matches!(stroke_style, RenderMode::Points) { "btn-primary" } else { "btn-ghost" })}
                            aria-pressed={matches!(stroke_style, RenderMode::Points).to_string()}
                            onclick={on_set_style_points.clone()}
                            data-testid="style-stroke-style-points"
                        >
                            {"Points"}
                        </button>
                    </div>
                </div>
                <label class="column" aria-label="Stroke width">
                    <span class="caption text-dim">{ if is_points { "Point size (px)" } else { "Stroke width (px)" } }</span>
                    <input type="number" step="0.1" value={format!("{:.2}", stroke_width)} oninput={on_stroke_width} class="input" />
                </label>
                <label class="column" aria-label="Blend mode">
                    <span class="caption text-dim">{"Blend"}</span>
                    <select class="select" value={match blend_mode { BlendMode::Add => "Add", BlendMode::Multiply => "Multiply", BlendMode::Screen => "Screen", BlendMode::Difference => "Difference", BlendMode::Overlay => "Overlay", _ => "Normal" }} onchange={on_blend_change}>
                        <option value="Normal">{"Normal"}</option>
                        <option value="Add">{"Add"}</option>
                        <option value="Multiply">{"Multiply"}</option>
                        <option value="Screen">{"Screen"}</option>
                        <option value="Difference">{"Difference"}</option>
                        <option value="Overlay">{"Overlay"}</option>
                    </select>
                </label>
            </div>
            <div class="card card--subtle stack-4" aria-label="Stroke color">
                <div class="row gap-4 items-center justify-between">
                    <span class="text-label">{ if is_points { "Point color" } else { "Stroke color" } }</span>
                    <ColorChip
                        color={primary_color}
                        on_open_picker={{
                            let stroke_picker_open = stroke_picker_open.clone();
                            Callback::from(move |_| stroke_picker_open.set(true))
                        }}
                    />
                </div>
                if *stroke_picker_open {
                    <ColorPicker
                        color={primary_color}
                        on_change={on_primary_color.clone()}
                        on_close={{
                            let stroke_picker_open = stroke_picker_open.clone();
                            Callback::from(move |_| stroke_picker_open.set(false))
                        }}
                    />
                }
            </div>
            {
                if is_points {
                    html! {}
                } else {
                    html! {
                        <div
                            class={classes!("card", "card--subtle", "stack-4", (!fill_enabled).then_some("card--muted"))}
                            aria-label="Fill color"
                            aria-disabled={(!fill_enabled).to_string()}
                        >
                            <div class="row gap-4 items-center justify-between">
                                <span class="text-label">{"Fill color"}</span>
                                <button class={classes!("btn", if fill_enabled { "btn-primary" } else { "btn-ghost" })} aria-pressed={fill_enabled.to_string()} onclick={on_toggle_fill.clone()} data-testid="toggle-fill">{"Fill"}</button>
                            </div>
                            {
                                if fill_enabled {
                                    html! {
                                        <>
                                            <div class="row justify-end">
                                                <ColorChip
                                                    color={fill_color}
                                                    on_open_picker={{
                                                        let fill_picker_open = fill_picker_open.clone();
                                                        Callback::from(move |_| fill_picker_open.set(true))
                                                    }}
                                                />
                                            </div>
                                            if *fill_picker_open {
                                                <ColorPicker
                                                    color={fill_color}
                                                    on_change={on_fill_color.clone()}
                                                    on_close={{
                                                        let fill_picker_open = fill_picker_open.clone();
                                                        Callback::from(move |_| fill_picker_open.set(false))
                                                    }}
                                                />
                                            }
                                        </>
                                    }
                                } else {
                                    html! {<p class="caption text-dim m-0">{"Fill is disabled."}</p>}
                                }
                            }
                        </div>
                    }
                }
            }
        </div>
    }
}

#[function_component(LayerPlacementSection)]
pub fn layer_placement_section(props: &LayerSectionProps) -> Html {
    let toast_api = use_context::<ToastApi>();
    let on_offset_x = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(raw) = inp.value().parse::<f64>() {
                    let mut updated = entry.clone();
                    updated.placement.offset_x = raw;
                    on_change.emit(updated);
                }
            }
        })
    };
    let on_offset_y = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(raw) = inp.value().parse::<f64>() {
                    let mut updated = entry.clone();
                    updated.placement.offset_y = raw;
                    on_change.emit(updated);
                }
            }
        })
    };
    let on_rotation = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(raw) = inp.value().parse::<f64>() {
                    let mut updated = entry.clone();
                    updated.placement.rotation_deg = raw;
                    on_change.emit(updated);
                }
            }
        })
    };

    html! {
        <div class="stack-8" data-testid="layer-placement-section">
            <div class="rail-form-grid">
                <label class="column" aria-label="Offset X">
                    <span class="caption text-dim">{"Offset X"}</span>
                    <input type="number" step="0.5" value={format!("{:.1}", props.entry.placement.offset_x)} oninput={on_offset_x} class="input" />
                </label>
                <label class="column" aria-label="Offset Y">
                    <span class="caption text-dim">{"Offset Y"}</span>
                    <input type="number" step="0.5" value={format!("{:.1}", props.entry.placement.offset_y)} oninput={on_offset_y} class="input" />
                </label>
                <label class="column" aria-label="Rotation">
                    <span class="caption text-dim">{"Rotation (deg)"}</span>
                    <input type="number" step="1" value={format!("{:.1}", props.entry.placement.rotation_deg)} oninput={on_rotation} class="input" />
                </label>
            </div>
        </div>
    }
}

#[function_component(LayerInspector)]
pub fn layer_inspector(props: &LayerInspectorProps) -> Html {
    let store = use_canvas_store();

    // Per-instance open state for the Traces card (default open).
    let traces_open = use_state(|| true);

    let Some(store) = store else {
        return html! { <div class="text-dim">{"Layer store unavailable"}</div> };
    };
    let selected = (*store.selected_id).clone();
    let Some(selected_id) = selected else {
        return html! { <div class="text-dim">{"Select a layer to inspect"}</div> };
    };
    let idx = store.metas.iter().position(|m| m.id == selected_id);
    let Some(idx) = idx else {
        return html! { <div class="text-dim">{"Layer metadata missing"}</div> };
    };
    let metas_state = store.metas.clone();
    let metas_vec = (*metas_state).clone();
    let mut meta = metas_vec.get(idx).cloned().unwrap_or_else(|| LayerMeta::new(selected_id.clone(), "Layer"));
    if meta.traces.is_empty() {
        meta.traces = vec![TraceState::default()];
    }
    let Some(entry) = store.doc.entries.get(idx).cloned() else {
        return html! { <div class="text-dim">{"No layer entry"}</div> };
    };
    let selected_trace = use_state(|| 0usize);
    let toast_api = use_context::<ToastApi>();
    let trace_stroke_picker_open = use_state(|| false);
    let trace_fill_picker_open = use_state(|| false);
    {
        let selected_trace = selected_trace.clone();
        let layer_id = selected_id.clone();
        use_effect_with(layer_id, move |_| {
            selected_trace.set(0);
            || {}
        });
    }
    {
        let trace_stroke_picker_open = trace_stroke_picker_open.clone();
        let trace_fill_picker_open = trace_fill_picker_open.clone();
        let selected_trace = selected_trace.clone();
        use_effect_with(selected_trace, move |_| {
            trace_stroke_picker_open.set(false);
            trace_fill_picker_open.set(false);
            || ()
        });
    }
    let on_change = {
        let doc = store.doc.clone();
        Callback::from(move |updated: CanvasEntry| {
            let mut doc_v = (*doc).clone();
            if idx < doc_v.entries.len() {
                doc_v.entries[idx] = updated;
                doc.set(doc_v);
            }
        })
    };

    let ensure_traces = {
        let metas = metas_state.clone();
        let layer_idx = idx;
        Callback::from(move |_e: ()| {
            let mut metas_v = (*metas).clone();
            if let Some(meta) = metas_v.get_mut(layer_idx) {
                if meta.traces.is_empty() {
                    meta.traces.push(TraceState::default());
                }
            }
            metas.set(metas_v);
        })
    };

    let on_select_trace = {
        let selected_trace = selected_trace.clone();
        Callback::from(move |t_idx: usize| selected_trace.set(t_idx))
    };

    let on_add_trace = {
        let metas = metas_state.clone();
        let selected_trace = selected_trace.clone();
        Callback::from(move |e: MouseEvent| {
            e.stop_propagation();
            let mut metas_v = (*metas).clone();
            let mut new_idx = None;
            if let Some(meta) = metas_v.get_mut(idx) {
                let next_id = meta.traces.iter().map(|t| t.id).max().unwrap_or(0) + 1;
                meta.traces.push(TraceState { id: next_id, ..TraceState::default() });
                new_idx = Some(meta.traces.len().saturating_sub(1));
            }
            metas.set(metas_v);
            if let Some(i) = new_idx {
                selected_trace.set(i);
            }
        })
    };

    let on_move_trace_left = {
        let metas = metas_state.clone();
        let selected_trace = selected_trace.clone();
        Callback::from(move |_| {
            let mut metas_v = (*metas).clone();
            let mut new_sel = None;
            if let Some(meta) = metas_v.get_mut(idx) {
                let cur = (*selected_trace).min(meta.traces.len().saturating_sub(1));
                if cur > 0 {
                    meta.traces.swap(cur, cur - 1);
                    new_sel = Some(cur - 1);
                }
            }
            metas.set(metas_v);
            if let Some(sel) = new_sel {
                selected_trace.set(sel);
            }
        })
    };

    let on_move_trace_right = {
        let metas = metas_state.clone();
        let selected_trace = selected_trace.clone();
        Callback::from(move |_| {
            let mut metas_v = (*metas).clone();
            let mut new_sel = None;
            if let Some(meta) = metas_v.get_mut(idx) {
                let cur = (*selected_trace).min(meta.traces.len().saturating_sub(1));
                if cur + 1 < meta.traces.len() {
                    meta.traces.swap(cur, cur + 1);
                    new_sel = Some(cur + 1);
                }
            }
            metas.set(metas_v);
            if let Some(sel) = new_sel {
                selected_trace.set(sel);
            }
        })
    };

    let on_duplicate_trace = {
        let metas = metas_state.clone();
        let selected_trace = selected_trace.clone();
        Callback::from(move |e: MouseEvent| {
            e.stop_propagation();
            let mut metas_v = (*metas).clone();
            let mut new_idx = None;
            if let Some(meta) = metas_v.get_mut(idx) {
                if meta.traces.is_empty() {
                    meta.traces.push(TraceState::default());
                }
                let cur = (*selected_trace).min(meta.traces.len().saturating_sub(1));
                let next_id = meta.traces.iter().map(|t| t.id).max().unwrap_or(0) + 1;
                let mut clone = meta.traces.get(cur).cloned().unwrap_or_default();
                clone.id = next_id;
                meta.traces.insert(cur + 1, clone);
                new_idx = Some(cur + 1);
            }
            metas.set(metas_v);
            if let Some(i) = new_idx {
                selected_trace.set(i);
            }
        })
    };

    let on_delete_trace = {
        let metas = metas_state.clone();
        let selected_trace = selected_trace.clone();
        Callback::from(move |e: MouseEvent| {
            e.stop_propagation();
            let mut metas_v = (*metas).clone();
            let mut new_idx = None;
            if let Some(meta) = metas_v.get_mut(idx) {
                if meta.traces.len() > 1 {
                    let cur = (*selected_trace).min(meta.traces.len() - 1);
                    meta.traces.remove(cur);
                    let next_sel = cur.min(meta.traces.len() - 1);
                    new_idx = Some(next_sel);
                }
            }
            metas.set(metas_v);
            if let Some(i) = new_idx {
                selected_trace.set(i);
            }
        })
    };

    let selected_idx = (*selected_trace).min(meta.traces.len().saturating_sub(1));
    let active_trace = meta.traces.get(selected_idx).cloned().unwrap_or_default();
    let trace_count = meta.traces.len();
    {
        let trace_fill_picker_open = trace_fill_picker_open.clone();
        let render_mode = active_trace.render_mode.clone();
        let fill_enabled = active_trace.fill;
        use_effect_with((fill_enabled, render_mode), move |(fill_enabled, mode)| {
            if !*fill_enabled || matches!(mode, TraceRenderMode::Points) {
                trace_fill_picker_open.set(false);
            }
            || ()
        });
    }

    // Deterministic display preset: prefer edited trace state; if the trace appears to be an unmodified default
    // and the document `entry` has a different theta window, prefer the entry-derived preset for initial display.
    // This helps ensure the UI matches the actual render payload on pageload.
    let display_preset_for_inspector = {
        let trace_match = TraceThetaPreset::match_window(active_trace.theta_start, active_trace.theta_end, PRESET_MATCH_EPS);
        let entry_match = TraceThetaPreset::match_window(entry.theta.start, entry.theta.end, PRESET_MATCH_EPS);
        if trace_match == Some(TraceThetaPreset::Entire) && entry_match != trace_match {
            display_theta_preset_for_entry(&entry)
        } else {
            let p = display_theta_preset(&active_trace);
            p
        }
    };
    let (display_min, display_max) = display_preset_for_inspector.window().unwrap_or((active_trace.theta_start, active_trace.theta_end));

    html! {
        <div class="stack-12" data-testid="layer-inspector" data-embedded={props.embedded.to_string()}>
            <LayerArgsSection entry={entry.clone()} on_change={on_change.clone()} />
            <div class="rail-card rail-card--stack" aria-label="Traces & Shading" data-testid="trace-shading-card">
                <div
                    class="rail-header rail-header--clickable"
                    role="button"
                    tabindex="0"
                    aria-expanded={traces_open.to_string()}
                    onclick={{
                        let traces_open = traces_open.clone();
                        Callback::from(move |_| traces_open.set(!*traces_open))
                    }}
                    onkeydown={{
                        let traces_open = traces_open.clone();
                        Callback::from(move |e: KeyboardEvent| {
                            let key = e.key();
                            if key == "Enter" || key == " " {
                                e.prevent_default();
                                traces_open.set(!*traces_open);
                            }
                        })
                    }}
                >
                    <div class="rail-title">{"Tracing & Shading"}</div>
                    <div class="rail-actions gap-4">
                        <button class="rail-btn" aria-label="Duplicate trace" onclick={on_duplicate_trace.clone()}> {"Duplicate"} </button>
                        <button class="rail-btn" aria-label="Delete trace" onclick={on_delete_trace.clone()} disabled={trace_count <= 1}> {"Delete"} </button>
                        <button class="rail-btn rail-btn--primary" aria-label="Add trace" onclick={on_add_trace.clone()}> {"Add"} </button>
                    </div>
                </div>
                {
                    if *traces_open {
                        html! {
                            <section class={classes!("stack-4", "rail-section")} aria-label="Traces & Slices">
                    <div class="layer-trace-tabs" role="tablist" aria-label="Trace tabs">
                        { for meta.traces.iter().enumerate().map(|(t_idx, trace)| {
                            let is_active = t_idx == *selected_trace;
                            let on_select = {
                                let on_select_trace = on_select_trace.clone();
                                Callback::from(move |_| on_select_trace.emit(t_idx))
                            };
                            html! {
                                <button
                                    class={classes!("layer-pill", is_active.then_some("layer-pill--active"), is_active.then_some("layer-pill--solid"))}
                                    role="tab"
                                    aria-pressed={is_active.to_string()}
                                    aria-selected={is_active.to_string()}
                                    aria-label={format!("Select trace {}", t_idx + 1)}
                                    onclick={on_select}
                                >
                                    { format!("Trace {}", t_idx + 1) }
                                </button>
                            }
                        }) }
                        <button
                            class="layer-pill layer-pill--ghost"
                            aria-pressed="false"
                            aria-selected="false"
                            aria-label="Add trace"
                            onclick={on_add_trace.clone()}
                        >
                            {"+ Add trace"}
                        </button>
                    </div>
                    <div class="row gap-4" aria-label="Trace order controls">
                        <button class="rail-btn" aria-label="Move trace left" onclick={on_move_trace_left.clone()} disabled={*selected_trace == 0}> {"←"} </button>
                        <button class="rail-btn" aria-label="Move trace right" onclick={on_move_trace_right.clone()} disabled={*selected_trace + 1 >= trace_count}> {"→"} </button>
                    </div>
                    <div class="rail-card stack-4 trace-rows" role="list" aria-label="Trace rows">
                        { for meta.traces.iter().enumerate().map(|(t_idx, trace)| {
                            let trace_id = trace.id;
                            let trace_key = format!("trace-{}", trace_id);
                            let row_testid = format!("trace-row-{}", trace_id);
                            let display_preset = display_theta_preset(trace);
                            let (display_min, display_max) = display_preset.window().unwrap_or((trace.theta_start, trace.theta_end));
                            let is_active = t_idx == *selected_trace;
                            let is_custom = matches!(display_preset, TraceThetaPreset::Custom(_, _));
                            let is_points = matches!(trace.render_mode, TraceRenderMode::Points);

                            html!{
                                <div
                                    class={classes!("trace-row", is_active.then_some("trace-row--active"))}
                                    role="listitem"
                                    data-testid={row_testid.clone()}
                                    key={trace_key.clone()}
                                    onclick={{
                                        let on_select_trace = on_select_trace.clone();
                                        Callback::from(move |_| on_select_trace.emit(t_idx))
                                    }}
                                >
                                    <div class="trace-row__left">
                                        <label class="column" aria-label="Theta preset">
                                            <span class="caption text-dim">{"Theta preset"}</span>
                                            <select
                                                class="input input--select"
                                                data-testid={format!("trace-theta-preset-{}", trace_id)}
                                                value={display_preset.code().to_string()}
                                                oninput={{
                                                    let metas = metas_state.clone();
                                                    let layer_idx = idx;
                                                    Callback::from(move |e: InputEvent| {
                                                        if let Some(inp) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                                                            let val = inp.value();
                                                            let parsed = TraceThetaPreset::from_code(val.as_str());
                                                            update_trace_at_idx(metas.clone(), layer_idx, t_idx, |t: &mut TraceState| {
                                                                match parsed {
                                                                    Some(p) => {
                                                                        t.theta_preset = p;
                                                                        if let Some((minv, maxv)) = trace_preset_window(&p) {
                                                                            t.theta_start = minv;
                                                                            t.theta_end = maxv;
                                                                        }
                                                                    }
                                                                    None => {
                                                                        t.theta_preset = TraceThetaPreset::Custom(t.theta_start, t.theta_end);
                                                                    }
                                                                }
                                                            });
                                                        }
                                                    })
                                                }}
                                            >
                                                <option value="Custom" selected={matches!(display_preset, TraceThetaPreset::Custom(_, _))}>{"Custom"}</option>
                                                { for THETA_PRESET_CATALOG.iter().map(|tp| {
                                                    let is_sel = (*tp) == display_preset;
                                                    html!{ <option value={tp.code()} selected={is_sel}>{ trace_preset_label(tp) }</option> }
                                                }) }
                                            </select>
                                        </label>
                                        // Theta start/end: always render placeholders to avoid horizontal reflow when toggling.
                                        <label class={classes!("column","conditional", (!is_custom).then_some("hidden"))} aria-label="Theta start">
                                            <span class="caption text-dim">{"Theta start"}</span>
                                            <input
                                                data-testid={format!("trace-theta-start-{}", trace_id)}
                                                type="number"
                                                step="0.001"
                                                value={format!("{:.6}", display_min)}
                                                oninput={{
                                                    let metas = metas_state.clone();
                                                    let layer_idx = idx;
                                                    let toast_api = toast_api.clone();
                                                    Callback::from(move |e: InputEvent| {
                                                        if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                                                            if let Ok(raw) = inp.value().parse::<f64>() {
                                                                update_trace_at_idx(metas.clone(), layer_idx, t_idx, |t: &mut TraceState| {
                                                                    match validate_theta_range(raw, t.theta_end) {
                                                                        Ok((s, _)) => { t.theta_start = s; t.theta_preset = TraceThetaPreset::Custom(s, t.theta_end); },
                                                                        Err(msg) => emit_error(&toast_api, msg),
                                                                    }
                                                                });
                                                            }
                                                        }
                                                    })
                                                }}
                                                class="input input--numeric reserved-numeric"
                                            />
                                        </label>
                                        <label class={classes!("column","conditional", (!is_custom).then_some("hidden"))} aria-label="Theta end">
                                            <span class="caption text-dim">{"Theta end"}</span>
                                            <input
                                                data-testid={format!("trace-theta-end-{}", trace_id)}
                                                type="number"
                                                step="0.001"
                                                value={format!("{:.6}", display_max)}
                                                oninput={{
                                                    let metas = metas_state.clone();
                                                    let layer_idx = idx;
                                                    let toast_api = toast_api.clone();
                                                    Callback::from(move |e: InputEvent| {
                                                        if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                                                            if let Ok(raw) = inp.value().parse::<f64>() {
                                                                update_trace_at_idx(metas.clone(), layer_idx, t_idx, |t: &mut TraceState| {
                                                                    match validate_theta_range(t.theta_start, raw) {
                                                                        Ok((_, e)) => { t.theta_end = e; t.theta_preset = TraceThetaPreset::Custom(t.theta_start, e); },
                                                                        Err(msg) => emit_error(&toast_api, msg),
                                                                    }
                                                                });
                                                            }
                                                        }
                                                    })
                                                }}
                                                class="input input--numeric reserved-numeric"
                                            />
                                        </label>
                                    </div>
                                    <div class="trace-row__center">
                                        <div class="column" aria-label="Render mode" data-testid={format!("trace-render-mode-{}", trace_id)}>
                                            <span class="caption text-dim">{"Render mode"}</span>
                                            <div class="row gap-4 items-center">
                                                <button
                                                    class={classes!("btn", matches!(trace.render_mode, TraceRenderMode::Stroke).then_some("btn-primary").unwrap_or("btn-ghost"))}
                                                    data-testid={format!("trace-mode-stroke-{}", trace_id)}
                                                    aria-pressed={matches!(trace.render_mode, TraceRenderMode::Stroke).to_string()}
                                                    onclick={{
                                                        let metas = metas_state.clone();
                                                        let layer_idx = idx;
                                                        Callback::from(move |_| update_trace_at_idx(metas.clone(), layer_idx, t_idx, |t: &mut TraceState| t.render_mode = TraceRenderMode::Stroke))
                                                    }}
                                                >{"Stroke"}</button>
                                                <button
                                                    class={classes!("btn", matches!(trace.render_mode, TraceRenderMode::Points).then_some("btn-primary").unwrap_or("btn-ghost"))}
                                                    data-testid={format!("trace-mode-points-{}", trace_id)}
                                                    aria-pressed={matches!(trace.render_mode, TraceRenderMode::Points).to_string()}
                                                    onclick={{
                                                        let metas = metas_state.clone();
                                                        let layer_idx = idx;
                                                        Callback::from(move |_| update_trace_at_idx(metas.clone(), layer_idx, t_idx, |t: &mut TraceState| t.render_mode = TraceRenderMode::Points))
                                                    }}
                                                >{"Points"}</button>
                                            </div>
                                        </div>

                                        // Points controls (samples + stroke color) — render placeholder when not active.
                                        <div class={classes!("point-controls","conditional", (!is_points).then_some("hidden"))}>
                                            <label class="column" aria-label="Samples">
                                                <span class="caption text-dim">{"Samples"}</span>
                                                <input
                                                    data-testid={format!("trace-samples-{}", trace_id)}
                                                    type="number"
                                                    step="1"
                                                    min="1"
                                                    value={format!("{}", entry.theta.samples)}
                                                    oninput={{
                                                        let on_change = on_change.clone();
                                                        let entry = entry.clone();
                                                        Callback::from(move |e: InputEvent| {
                                                            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                                                                if let Ok(raw) = inp.value().parse::<usize>() {
                                                                    if raw == 0 { return; }
                                                                    let mut updated = entry.clone();
                                                                    updated.theta.samples = raw;
                                                                    on_change.emit(updated);
                                                                }
                                                            }
                                                        })
                                                    }}
                                                    class="input input--numeric reserved-numeric"
                                                />
                                            </label>
                                            <div class={classes!("column", "reserved-color-chip")} aria-label="Stroke color" data-testid={format!("trace-stroke-color-{}", trace_id)}>
                                                <ColorChip
                                                    color={trace.stroke_color}
                                                    on_open_picker={{
                                                        let trace_stroke_picker_open = trace_stroke_picker_open.clone();
                                                        let on_select = on_select_trace.clone();
                                                        Callback::from(move |_| { on_select.emit(t_idx); trace_stroke_picker_open.set(true); })
                                                    }}
                                                />
                                                if *trace_stroke_picker_open && *selected_trace == t_idx {
                                                    <ColorPicker
                                                        color={trace.stroke_color}
                                                        on_change={{
                                                            let metas = metas_state.clone();
                                                            let layer_idx = idx;
                                                            Callback::from(move |c: Color| update_trace_at_idx(metas.clone(), layer_idx, t_idx, |t: &mut TraceState| t.stroke_color = c))
                                                        }}
                                                        on_close={{
                                                            let trace_stroke_picker_open = trace_stroke_picker_open.clone();
                                                            Callback::from(move |_| trace_stroke_picker_open.set(false))
                                                        }}
                                                    />
                                                }
                                            </div>
                                        </div>

                                        // Stroke/Fill controls — render placeholder when Points mode is active.
                                        <div class={classes!("stroke-controls","conditional", (is_points).then_some("hidden"))}>
                                            <div class="column" aria-label="Fill controls">
                                                <div class="row gap-2" role="group" aria-label="Fill enable">
                                                    <button
                                                        class={classes!("btn", if !trace.fill { "btn-primary" } else { "btn-ghost" })}
                                                        aria-pressed={(!trace.fill).to_string()}
                                                        onclick={{
                                                            let metas = metas_state.clone();
                                                            let layer_idx = idx;
                                                            Callback::from(move |_| update_trace_at_idx(metas.clone(), layer_idx, t_idx, |t: &mut TraceState| t.fill = false))
                                                        }}
                                                    >{"Off"}</button>
                                                    <button
                                                        class={classes!("btn", if trace.fill { "btn-primary" } else { "btn-ghost" })}
                                                        aria-pressed={trace.fill.to_string()}
                                                        onclick={{
                                                            let metas = metas_state.clone();
                                                            let layer_idx = idx;
                                                            Callback::from(move |_| update_trace_at_idx(metas.clone(), layer_idx, t_idx, |t: &mut TraceState| t.fill = true))
                                                        }}
                                                    >{"On"}</button>
                                                </div>
                                                <div class="row gap-2">
                                                    <div class={classes!("reserved-color-chip") }>
                                                        <ColorChip
                                                            color={trace.fill_color}
                                                            on_open_picker={{
                                                                let trace_fill_picker_open = trace_fill_picker_open.clone();
                                                                let on_select = on_select_trace.clone();
                                                                Callback::from(move |_| { on_select.emit(t_idx); trace_fill_picker_open.set(true); })
                                                            }}
                                                        />
                                                    </div>
                                                    {
                                                        if trace.fill {
                                                            html!{
                                                                <div class="rail-form-grid">
                                                                    <label class="column" aria-label="Fill alpha">
                                                                        <span class="caption text-dim">{"Fill alpha"}</span>
                                                                        <input
                                                                            type="number"
                                                                            step="0.01"
                                                                            min="0"
                                                                            max="1"
                                                                            value={format!("{:.2}", trace.fill_alpha)}
                                                                            oninput={{
                                                                                let metas = metas_state.clone();
                                                                                let layer_idx = idx;
                                                                                Callback::from(move |e: InputEvent| {
                                                                                    if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                                                                                        if let Ok(raw) = inp.value().parse::<f32>() {
                                                                                            let clamped = raw.clamp(0.0, 1.0);
                                                                                            update_trace_at_idx(metas.clone(), layer_idx, t_idx, |t: &mut TraceState| t.fill_alpha = clamped);
                                                                                        }
                                                                                    }
                                                                                })
                                                                            }}
                                                                            class="input input--numeric reserved-numeric"
                                                                            aria-label="Fill alpha"
                                                                        />
                                                                    </label>
                                                                </div>
                                                            }
                                                        } else { html!{} }
                                                    }
                                                    if *trace_fill_picker_open && *selected_trace == t_idx {
                                                        <ColorPicker
                                                            color={trace.fill_color}
                                                            on_change={{
                                                                let metas = metas_state.clone();
                                                                let layer_idx = idx;
                                                                Callback::from(move |c: Color| update_trace_at_idx(metas.clone(), layer_idx, t_idx, |t: &mut TraceState| t.fill_color = c))
                                                            }}
                                                            on_close={{
                                                                let trace_fill_picker_open = trace_fill_picker_open.clone();
                                                                Callback::from(move |_| trace_fill_picker_open.set(false))
                                                            }}
                                                        />
                                                    }
                                                </div>
                                            </div>
                                        </div>
                                    </div>
                                    <div class="trace-row__right">
                                        <label class="column" aria-label="Stroke width">
                                            <span class="caption text-dim">{"Stroke width (px)"}</span>
                                            <input
                                                data-testid={format!("trace-stroke-width-{}", trace_id)}
                                                type="number"
                                                step="0.1"
                                                min="0"
                                                value={format!("{:.2}", trace.stroke_width)}
                                                oninput={{
                                                    let metas = metas_state.clone();
                                                    let layer_idx = idx;
                                                    Callback::from(move |e: InputEvent| {
                                                        if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                                                            if let Ok(raw) = inp.value().parse::<f32>() {
                                                                let width = raw.max(0.0);
                                                                update_trace_at_idx(metas.clone(), layer_idx, t_idx, |t: &mut TraceState| t.stroke_width = width);
                                                            }
                                                        }
                                                    })
                                                }}
                                                class="input input--numeric reserved-numeric"
                                                aria-label="Stroke width"
                                            />
                                        </label>
                                        <label class="column" aria-label="Shading preset">
                                            <span class="caption text-dim">{"Shading preset"}</span>
                                            <select
                                                data-testid={format!("trace-shading-preset-{}", trace_id)}
                                                class="input"
                                                value={format!("{:?}", trace.shading)}
                                                oninput={{
                                                    let metas = metas_state.clone();
                                                    let layer_idx = idx;
                                                    Callback::from(move |e: InputEvent| {
                                                        if let Some(inp) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                                                            let val = inp.value();
                                                            let preset = match val.as_str() {
                                                                "Soft" => ShadingPreset::Soft,
                                                                "Hard" => ShadingPreset::Hard,
                                                                _ => ShadingPreset::None,
                                                            };
                                                            update_trace_at_idx(metas.clone(), layer_idx, t_idx, |t: &mut TraceState| t.shading = preset);
                                                        }
                                                    })
                                                }}
                                            >
                                                <option value="None">{"None"}</option>
                                                <option value="Soft">{"Soft"}</option>
                                                <option value="Hard">{"Hard"}</option>
                                            </select>
                                        </label>
                                        <div class="trace-row__actions">
                                            <button
                                                class="rail-btn"
                                                data-testid={format!("trace-move-up-{}", trace_id)}
                                                onclick={{
                                                    let on_move = on_move_trace_left.clone();
                                                    let selected_trace = selected_trace.clone();
                                                    Callback::from(move |e: MouseEvent| {
                                                        e.stop_propagation();
                                                        selected_trace.set(t_idx);
                                                        let on_move = on_move.clone();
                                                        Timeout::new(0, move || {
                                                            let evt = MouseEvent::new("click").unwrap();
                                                            on_move.emit(evt);
                                                        }).forget();
                                                    })
                                                }}
                                            >{"↑"}</button>
                                            <button
                                                class="rail-btn"
                                                data-testid={format!("trace-move-down-{}", trace_id)}
                                                onclick={{
                                                    let on_move = on_move_trace_right.clone();
                                                    let selected_trace = selected_trace.clone();
                                                    Callback::from(move |e: MouseEvent| {
                                                        e.stop_propagation();
                                                        selected_trace.set(t_idx);
                                                        let on_move = on_move.clone();
                                                        Timeout::new(0, move || {
                                                            let evt = MouseEvent::new("click").unwrap();
                                                            on_move.emit(evt);
                                                        }).forget();
                                                    })
                                                }}
                                            >{"↓"}</button>
                                            <button
                                                class="rail-btn"
                                                data-testid={format!("trace-duplicate-{}", trace_id)}
                                                onclick={{
                                                    let on_dup = on_duplicate_trace.clone();
                                                    let selected_trace = selected_trace.clone();
                                                    Callback::from(move |e: MouseEvent| {
                                                        e.stop_propagation();
                                                        selected_trace.set(t_idx);
                                                        let on_dup = on_dup.clone();
                                                        Timeout::new(0, move || {
                                                            let evt = MouseEvent::new("click").unwrap();
                                                            on_dup.emit(evt);
                                                        }).forget();
                                                    })
                                                }}
                                            >{"⎘"}</button>
                                            <button
                                                class="rail-btn"
                                                data-testid={format!("trace-delete-{}", trace_id)}
                                                onclick={{
                                                    let on_del = on_delete_trace.clone();
                                                    let selected_trace = selected_trace.clone();
                                                    Callback::from(move |e: MouseEvent| {
                                                        e.stop_propagation();
                                                        selected_trace.set(t_idx);
                                                        let on_del = on_del.clone();
                                                        Timeout::new(0, move || {
                                                            let evt = MouseEvent::new("click").unwrap();
                                                            on_del.emit(evt);
                                                        }).forget();
                                                    })
                                                }}
                                            >{"✖"}</button>
                                        </div>
                                    </div>
                                </div>
                            }
                        }) }
                    </div>
                            </section>
                        }
                    } else {
                        html! {}
                    }
                }
            </div>
            <section class={classes!("stack-8", "rail-section")} aria-label="Cartesian Xform">
                <h4 class="h6 m-0">{"Cartesian Xform"}</h4>
                <LayerPlacementSection entry={entry.clone()} on_change={on_change.clone()} />
            </section>
            <section class={classes!("stack-8", "rail-section")} aria-label="Effect Toolbar">
                <h4 class="h6 m-0">{"Effect Toolbar"}</h4>
                <crate::components::effect_rail::EffectRail />
            </section>
        </div>
    }
}

#[function_component(LayerInspectorPanel)]
pub fn layer_inspector_panel() -> Html {
    html! {
        <div class="rail-card rail-card--stack" role="region" aria-label="Layer Inspector" data-testid="panel-layer-inspector">
            <div class="rail-header">
                <div class="rail-title">{"Layer Inspector"}</div>
            </div>
            <LayerInspector embedded={false} />
        </div>
    }
}
