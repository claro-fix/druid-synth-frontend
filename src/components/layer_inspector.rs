use yew::prelude::*;

use crate::components::canvas_store::use_canvas_store;
use crate::components::color_panel::ColorPanel;
use crate::components::toast::{ToastApi, ToastKind, ToastRequest};
use crate::layer_validation::{validate_non_negative, validate_r_scale_px, validate_stroke_width, validate_theta_range};
use south_north::canvas::{CanvasEntry, RenderMode};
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
    let stroke_width = props.entry.style.stroke.map(|s| s.width).unwrap_or(0.0);
    let stroke_color = props.entry.style.stroke.map(|s| s.color).unwrap_or(Color::WHITE);
    let stroke_enabled = props.entry.style.stroke.is_some();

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
    let on_toggle_stroke = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        Callback::from(move |_| {
            let mut updated = entry.clone();
            if updated.style.stroke.is_some() {
                updated.style.stroke = None;
            } else {
                updated.style.stroke = Some(Stroke::new(1.0, Color::WHITE));
            }
            on_change.emit(updated);
        })
    };
    let on_stroke_color = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        Callback::from(move |color: Color| {
            let mut updated = entry.clone();
            let width = updated.style.stroke.map(|s| s.width).unwrap_or(1.0);
            updated.style.stroke = Some(Stroke::new(width, color));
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
    html! {
        <div class="stack-8" data-testid="layer-args-section">
            <div class="grid grid-cols-2 gap-8">
                <label class="column" aria-label="Yarn alpha">
                    <span class="caption text-dim">{"Yarn α"}</span>
                    <input type="number" step="0.01" value={format!("{:.4}", props.entry.args.y_alpha)} oninput={on_yarn_alpha} class="input" />
                </label>
                <label class="column" aria-label="Yarn beta">
                    <span class="caption text-dim">{"Yarn β"}</span>
                    <input type="number" step="0.01" value={format!("{:.4}", props.entry.args.y_beta)} oninput={on_yarn_beta} class="input" />
                </label>
            </div>
            <div class="grid grid-cols-2 gap-8">
                <label class="column" aria-label="Evolution alpha">
                    <span class="caption text-dim">{"Evolution α"}</span>
                    <input type="number" step="0.01" value={format!("{:.4}", props.entry.args.e_alpha)} oninput={on_evol_alpha} class="input" />
                </label>
                <label class="column" aria-label="Evolution beta">
                    <span class="caption text-dim">{"Evolution β"}</span>
                    <input type="number" step="0.01" value={format!("{:.4}", props.entry.args.e_beta)} oninput={on_evol_beta} class="input" />
                </label>
            </div>
            <div class="grid grid-cols-2 gap-8">
                <label class="column" aria-label="Radial scale px">
                    <span class="caption text-dim">{"Radial scale (px)"}</span>
                    <input type="number" step="1" value={format!("{:.2}", props.entry.args.r_scale_px)} oninput={on_r_scale} class="input" />
                </label>
            </div>
            <div class="grid grid-cols-2 gap-8">
                <label class="column" aria-label="Stroke enabled">
                    <span class="caption text-dim">{"Stroke"}</span>
                    <button class={classes!("btn", if stroke_enabled { "btn-primary" } else { "btn-ghost" })} aria-pressed={stroke_enabled.to_string()} onclick={on_toggle_stroke} data-testid="args-toggle-stroke">{ if stroke_enabled { "On" } else { "Off" } }</button>
                </label>
                <label class="column" aria-label="Stroke width">
                    <span class="caption text-dim">{"Stroke width"}</span>
                    <input type="number" step="0.1" value={format!("{:.2}", stroke_width)} oninput={on_stroke_width} class="input" disabled={!stroke_enabled} />
                </label>
            </div>
            <ColorPanel label={"Stroke color".to_string()} color={stroke_color} on_change={on_stroke_color} data_testid={Some("args-stroke-color-panel".to_string())} />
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
    let on_end = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(raw) = inp.value().parse::<f64>() {
                    match validate_theta_range(entry.theta.start, raw) {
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
    let on_mode_change = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        Callback::from(move |e: Event| {
            if let Some(sel) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                let value = sel.value();
                let mode = if value == "Points" { RenderMode::Points } else { RenderMode::Path };
                let mut updated = entry.clone();
                updated.theta.mode = mode;
                on_change.emit(updated);
            }
        })
    };
    html! {
        <div class="stack-8" data-testid="layer-theta-section">
            <div class="grid grid-cols-2 gap-8">
                <label class="column" aria-label="Theta start">
                    <span class="caption text-dim">{"Theta start"}</span>
                    <input type="number" step="0.01" value={format!("{:.4}", props.entry.theta.start)} oninput={on_start} class="input" />
                </label>
                <label class="column" aria-label="Theta end">
                    <span class="caption text-dim">{"Theta end"}</span>
                    <input type="number" step="0.01" value={format!("{:.4}", props.entry.theta.end)} oninput={on_end} class="input" />
                </label>
            </div>
            <div class="grid grid-cols-2 gap-8">
                <label class="column" aria-label="Theta samples">
                    <span class="caption text-dim">{"Samples"}</span>
                    <input type="number" min="1" step="1" value={props.entry.theta.samples.to_string()} oninput={on_samples} class="input" />
                </label>
                <label class="column" aria-label="Render mode">
                    <span class="caption text-dim">{"Mode"}</span>
                    <select class="select" value={match props.entry.theta.mode { RenderMode::Points => "Points", _ => "Path" }} onchange={on_mode_change}>
                        <option value="Path">{"Path"}</option>
                        <option value="Points">{"Points"}</option>
                    </select>
                </label>
            </div>
        </div>
    }
}

#[function_component(LayerStyleSection)]
pub fn layer_style_section(props: &LayerSectionProps) -> Html {
    let toast_api = use_context::<ToastApi>();
    let stroke_width = props.entry.style.stroke.map(|s| s.width).unwrap_or(0.0);
    let stroke_color = props.entry.style.stroke.map(|s| s.color).unwrap_or(Color::WHITE);
    let blend_mode = props.entry.style.blend_mode;
    let stroke_enabled = props.entry.style.stroke.is_some();
    let fill_enabled = !matches!(props.entry.style.fill, CanvasFill::Stroke);
    let (fill_color, _fill_alpha) = match props.entry.style.fill {
        CanvasFill::Flat { color, alpha } => (Color::new(color.r, color.g, color.b, (color.a * alpha).clamp(0.0, 1.0)), alpha),
        _ => (Color::WHITE, 1.0),
    };

    let on_toggle_stroke = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        Callback::from(move |_| {
            let mut updated = entry.clone();
            if updated.style.stroke.is_some() {
                updated.style.stroke = None;
            } else {
                updated.style.stroke = Some(Stroke::new(1.0, Color::WHITE));
            }
            on_change.emit(updated);
        })
    };
    let on_stroke_color = {
        let entry = props.entry.clone();
        let on_change = props.on_change.clone();
        Callback::from(move |color: Color| {
            let mut updated = entry.clone();
            let width = updated.style.stroke.map(|s| s.width).unwrap_or(1.0);
            updated.style.stroke = Some(Stroke::new(width, color));
            on_change.emit(updated);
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
            <div class="row gap-8 items-center">
                <button class={classes!("btn", if stroke_enabled { "btn-primary" } else { "btn-ghost" })} aria-pressed={stroke_enabled.to_string()} onclick={on_toggle_stroke.clone()} data-testid="toggle-stroke">{"Stroke"}</button>
            </div>
            <label class="column" aria-label="Stroke width">
                <span class="caption text-dim">{"Stroke width"}</span>
                <input type="number" step="0.1" value={format!("{:.2}", stroke_width)} oninput={on_stroke_width} class="input" disabled={!stroke_enabled} />
            </label>
            <ColorPanel label={"Stroke color".to_string()} color={stroke_color} on_change={on_stroke_color} data_testid={Some("stroke-color-panel".to_string())} />
            <div class="row gap-8 items-center">
                <button class={classes!("btn", if fill_enabled { "btn-primary" } else { "btn-ghost" })} aria-pressed={fill_enabled.to_string()} onclick={on_toggle_fill.clone()} data-testid="toggle-fill">{"Fill"}</button>
            </div>
            <ColorPanel label={"Fill color".to_string()} color={fill_color} on_change={on_fill_color} data_testid={Some("fill-color-panel".to_string())} />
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
            <label class="column" aria-label="Output size">
                <span class="caption text-dim">{"Output size (px)"}</span>
                <input type="number" min="1" step="1" value={format!("{:.1}", props.entry.placement.output_size)} oninput={on_size} class="input" />
            </label>
            <div class="grid grid-cols-2 gap-8">
                <label class="column" aria-label="Offset X">
                    <span class="caption text-dim">{"Offset X"}</span>
                    <input type="number" step="0.5" value={format!("{:.1}", props.entry.placement.offset_x)} oninput={on_offset_x} class="input" />
                </label>
                <label class="column" aria-label="Offset Y">
                    <span class="caption text-dim">{"Offset Y"}</span>
                    <input type="number" step="0.5" value={format!("{:.1}", props.entry.placement.offset_y)} oninput={on_offset_y} class="input" />
                </label>
            </div>
            <label class="column" aria-label="Rotation">
                <span class="caption text-dim">{"Rotation (deg)"}</span>
                <input type="number" step="1" value={format!("{:.1}", props.entry.placement.rotation_deg)} oninput={on_rotation} class="input" />
            </label>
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
            <section class="stack-8" aria-label="PF Synth Args">
                <h4 class="h6 m-0">{"PF Synth Args"}</h4>
                <LayerArgsSection entry={entry.clone()} on_change={on_change.clone()} />
            </section>
            <section class="stack-8" aria-label="Traces & Slices">
                <h4 class="h6 m-0">{"Traces / Slices"}</h4>
                <LayerThetaSection entry={entry.clone()} on_change={on_change.clone()} />
            </section>
            <section class="stack-8" aria-label="Style & Shading">
                <h4 class="h6 m-0">{"Style & Shading"}</h4>
                <LayerStyleSection entry={entry.clone()} on_change={on_change.clone()} />
            </section>
            <section class="stack-8" aria-label="Cartesian Xform">
                <h4 class="h6 m-0">{"Cartesian Xform"}</h4>
                <LayerPlacementSection entry={entry.clone()} on_change={on_change.clone()} />
            </section>
            <section class="stack-8" aria-label="Effect Toolbar">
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
