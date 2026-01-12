use yew::prelude::*;

use crate::components::canvas_store::use_canvas_store;
use crate::components::color_panel::ColorPanel;
use crate::components::toast::{ToastApi, ToastKind, ToastRequest};
use crate::layer_validation::{validate_non_negative, validate_r_scale_px, validate_stroke_width, validate_theta_range};
use south_north::canvas::{CanvasEntry, RenderMode};
use crate::render_orchestrator::RenderTrigger;
use south_north::canvas::CanvasFill;
use south_north::style::{BlendMode, Color, Stroke};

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

#[derive(Properties, Clone)]
pub struct LayerSectionProps {
    pub entry: CanvasEntry,
    pub on_change: Callback<CanvasEntry>,
}

impl PartialEq for LayerSectionProps {
    fn eq(&self, _other: &Self) -> bool {
        false
    }
}

#[function_component(LayerArgsSection)]
pub fn layer_args_section(props: &LayerSectionProps) -> Html {
    let toast_api = use_context::<ToastApi>();
    let stroke_style = props.entry.theta.mode;

    let on_yarn_alpha = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(raw) = inp.value().parse::<f64>() {
                    match validate_non_negative("Yarn alpha", raw) {
                        Ok(v) => {
                            let mut updated = entry.clone();
                            updated.args.y_alpha = v;
                            on_change.emit(updated);
                        }
                        Err(msg) => emit_error(&toast_api, msg),
                    }
                }
            }
        })
    };
    let on_yarn_beta = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(raw) = inp.value().parse::<f64>() {
                    match validate_non_negative("Yarn beta", raw) {
                        Ok(v) => {
                            let mut updated = entry.clone();
                            updated.args.y_beta = v;
                            on_change.emit(updated);
                        }
                        Err(msg) => emit_error(&toast_api, msg),
                    }
                }
            }
        })
    };
    let on_evol_alpha = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(raw) = inp.value().parse::<f64>() {
                    match validate_non_negative("Evolution alpha", raw) {
                        Ok(v) => {
                            let mut updated = entry.clone();
                            updated.args.e_alpha = v;
                            on_change.emit(updated);
                        }
                        Err(msg) => emit_error(&toast_api, msg),
                    }
                }
            }
        })
    };
    let on_evol_beta = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(raw) = inp.value().parse::<f64>() {
                    match validate_non_negative("Evolution beta", raw) {
                        Ok(v) => {
                            let mut updated = entry.clone();
                            updated.args.e_beta = v;
                            on_change.emit(updated);
                        }
                        Err(msg) => emit_error(&toast_api, msg),
                    }
                }
            }
        })
    };
    let on_r_scale = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(raw) = inp.value().parse::<f64>() {
                    match validate_r_scale_px(raw) {
                        Ok(v) => {
                            let mut updated = entry.clone();
                            updated.args.r_scale_px = v;
                            on_change.emit(updated);
                        }
                        Err(msg) => emit_error(&toast_api, msg),
                    }
                }
            }
        })
    };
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
    html! {
        <div class="rail-card rail-card--stack" data-testid="layer-args-section">
            <div class="rail-header">
                <div class="rail-title">{"PF Synth Args"}</div>
                <span class="rail-chip rail-chip--accent">{"PF Synth"}</span>
            </div>
            <div class="rail-section">
                <div class="rail-form-grid">
                    <label class="column" aria-label="Yarn alpha">
                        <span class="caption text-dim">{"Yarn α"}</span>
                        <input type="number" step="0.01" value={format!("{:.4}", props.entry.args.y_alpha)} oninput={on_yarn_alpha} class="input" />
                    </label>
                    <label class="column" aria-label="Yarn beta">
                        <span class="caption text-dim">{"Yarn β"}</span>
                        <input type="number" step="0.01" value={format!("{:.4}", props.entry.args.y_beta)} oninput={on_yarn_beta} class="input" />
                    </label>
                    <label class="column" aria-label="Evolution alpha">
                        <span class="caption text-dim">{"Evolution α"}</span>
                        <input type="number" step="0.01" value={format!("{:.4}", props.entry.args.e_alpha)} oninput={on_evol_alpha} class="input" />
                    </label>
                    <label class="column" aria-label="Evolution beta">
                        <span class="caption text-dim">{"Evolution β"}</span>
                        <input type="number" step="0.01" value={format!("{:.4}", props.entry.args.e_beta)} oninput={on_evol_beta} class="input" />
                    </label>
                    <label class="column" aria-label="Radial scale px">
                        <span class="caption text-dim">{"Radial scale (px)"}</span>
                        <input type="number" step="1" value={format!("{:.2}", props.entry.args.r_scale_px)} oninput={on_r_scale} class="input" />
                    </label>
                </div>
            </div>
            <div class="rail-section">
                <div class="rail-form-grid">
                    <div class="column" aria-label="Stroke style">
                        <span class="caption text-dim">{"Stroke Style"}</span>
                        <div class="row gap-4 items-center">
                            <button
                                class={classes!("btn", if matches!(stroke_style, RenderMode::Path) { "btn-primary" } else { "btn-ghost" })}
                                aria-pressed={matches!(stroke_style, RenderMode::Path).to_string()}
                                onclick={on_set_style_contour.clone()}
                                data-testid="args-stroke-style-contour"
                            >
                                {"Contour"}
                            </button>
                            <button
                                class={classes!("btn", if matches!(stroke_style, RenderMode::Points) { "btn-primary" } else { "btn-ghost" })}
                                aria-pressed={matches!(stroke_style, RenderMode::Points).to_string()}
                                onclick={on_set_style_points.clone()}
                                data-testid="args-stroke-style-points"
                            >
                                {"Points"}
                            </button>
                        </div>
                    </div>
                </div>
                <p class="caption text-dim m-0">{"Style & Shading adopts defaults when switching modes."}</p>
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
        Callback::from(move |(_mode, minv, maxv): (String, f32, f32)| {
            let mut updated = entry.clone();
            updated.theta.start = minv as f64;
            updated.theta.end = maxv as f64;
            on_change.emit(updated);
        })
    };
    html! {
        <div class="stack-8" data-testid="layer-theta-section">
            <div class="rail-form-grid">
                <label class="column" aria-label="Theta samples">
                    <span class="caption text-dim">{"Samples"}</span>
                    <input type="number" min="1" step="1" value={props.entry.theta.samples.to_string()} oninput={on_samples} class="input" />
                </label>
            </div>
            <crate::components::theta_window_section::ThetaWindowSection
                render_trigger={Callback::from(|_rt: RenderTrigger| {})}
                on_change={on_theta_window_change}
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
            <ColorPanel
                label={if is_points { "Point color".to_string() } else { "Stroke color".to_string() }}
                color={primary_color}
                on_change={on_primary_color}
                data_testid={Some("stroke-color-panel".to_string())}
            />
            {
                if is_points {
                    html! {}
                } else {
                    html! {
                        <div class="stack-6">
                            <div class="rail-form-grid">
                                <label class="column" aria-label="Fill toggle">
                                    <span class="caption text-dim">{"Fill"}</span>
                                    <button class={classes!("btn", if fill_enabled { "btn-primary" } else { "btn-ghost" })} aria-pressed={fill_enabled.to_string()} onclick={on_toggle_fill.clone()} data-testid="toggle-fill">{"Fill"}</button>
                                </label>
                            </div>
                            <ColorPanel label={"Fill color".to_string()} color={fill_color} on_change={on_fill_color} data_testid={Some("fill-color-panel".to_string())} />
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
    let on_size = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(raw) = inp.value().parse::<f64>() {
                    match validate_r_scale_px(raw) {
                        Ok(v) => {
                            let mut updated = entry.clone();
                            updated.placement.output_size = v;
                            on_change.emit(updated);
                        }
                        Err(msg) => emit_error(&toast_api, msg),
                    }
                }
            }
        })
    };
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
                <label class="column" aria-label="Output size">
                    <span class="caption text-dim">{"Output size (px)"}</span>
                    <input type="number" min="1" step="1" value={format!("{:.1}", props.entry.placement.output_size)} oninput={on_size} class="input" />
                </label>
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
    let Some(entry) = store.doc.entries.get(idx).cloned() else {
        return html! { <div class="text-dim">{"No layer entry"}</div> };
    };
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

    html! {
        <div class="stack-12" data-testid="layer-inspector" data-embedded={props.embedded.to_string()}>
            <LayerArgsSection entry={entry.clone()} on_change={on_change.clone()} />
            <div class="rail-card rail-card--stack" aria-label="Traces & Shading" data-testid="trace-shading-card">
                <div class="rail-header">
                    <div class="rail-title">{"Traces"}</div>
                </div>
                <section class={classes!("stack-8", "rail-section")} aria-label="Traces & Slices">
                    <h4 class="h6 m-0">{"Traces / Slices"}</h4>
                    <LayerThetaSection entry={entry.clone()} on_change={on_change.clone()} />
                </section>
                <section class={classes!("stack-8", "rail-section")} aria-label="Trace Shading">
                    <h4 class="h6 m-0">{"Shading"}</h4>
                    <LayerStyleSection entry={entry.clone()} on_change={on_change.clone()} />
                </section>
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
