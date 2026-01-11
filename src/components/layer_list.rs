use yew::prelude::*;
use web_sys::{DragEvent, HtmlInputElement, InputEvent};

use crate::components::canvas_store::use_canvas_store;
use crate::model::echo::EchoSpec;

#[function_component(LayerList)]
pub fn layer_list() -> Html {
    let store = use_canvas_store();
    let drag_from = use_state(|| None::<usize>);
    let echo_spec = use_state(|| EchoSpec {
        count: 3,
        offset_x: 16.0,
        offset_y: 8.0,
        scale: 0.92,
        alpha_decay: 0.7,
        evol_alpha: 1.0,
        evol_beta: 1.0,
        yarn_alpha: 1.0,
        yarn_beta: 1.0,
        c_multiplier: 1.0,
    });

    let Some(store) = store else {
        return html! { <div class="rail-card rail-card--stack">{"Layers unavailable (store missing)"}</div> };
    };

    let on_add = {
        let store = store.clone();
        Callback::from(move |_| store.add_layer.emit(()))
    };

    let on_echo = {
        let store = store.clone();
        let echo_spec = echo_spec.clone();
        Callback::from(move |_| store.echo_layers.emit((*echo_spec).clone()))
    };

    let metas = (*store.metas).clone();
    let selected_id = (*store.selected_id).clone();

    let list = metas.iter().enumerate().map(|(idx, meta)| {
        let is_selected = selected_id.as_ref().map(|id| id == &meta.id).unwrap_or(false);
        let meta_id = meta.id.clone();
        let meta_id_for_dup = meta_id.clone();
        let meta_id_for_del = meta_id.clone();
        let meta_id_for_vis = meta_id.clone();
        let store_select = store.clone();
        let store_dup = store.clone();
        let store_del = store.clone();
        let store_vis = store.clone();
        let store_reorder = store.clone();
        let drag_from_start = drag_from.clone();
        let on_drag_start = Callback::from(move |_| {
            drag_from_start.set(Some(idx));
        });
        let on_drag_over = Callback::from(|e: DragEvent| e.prevent_default());
        let on_drop = {
            let drag_from_drop = drag_from.clone();
            Callback::from(move |e: DragEvent| {
                e.prevent_default();
                if let Some(from) = *drag_from_drop {
                    store_reorder.reorder_layers.emit((from, idx));
                }
                drag_from_drop.set(None);
            })
        };
        html! {
            <li key={meta.id.clone()} class={classes!("layer-item", if is_selected { Some("selected") } else { None })}
                draggable={"true"}
                ondragstart={on_drag_start}
                ondragover={on_drag_over}
                ondrop={on_drop}
            >
                <div class="layer-row">
                    <button class="link" onclick={{let meta_id = meta_id.clone(); Callback::from(move |_| store_select.select_layer.emit(Some(meta_id.clone())))}} aria-pressed={Some(is_selected.to_string())}>{ &meta.name }</button>
                    <div class="layer-actions">
                        <button class="link" onclick={{let meta_id_for_vis = meta_id_for_vis.clone(); Callback::from(move |_| store_vis.toggle_visibility.emit(meta_id_for_vis.clone()))}} aria-pressed={meta.visible.to_string()}>{ if meta.visible {"👁"} else {"🚫"} }</button>
                        <button class="link" onclick={{let meta_id_for_dup = meta_id_for_dup.clone(); Callback::from(move |_| store_dup.duplicate_layer.emit(meta_id_for_dup.clone()))}}>{"⧉"}</button>
                        <button class="link" onclick={{let meta_id_for_del = meta_id_for_del.clone(); Callback::from(move |_| store_del.delete_layer.emit(meta_id_for_del.clone()))}}>{"✕"}</button>
                    </div>
                </div>
            </li>
        }
    }).collect::<Html>();

    html! {
        <div class="stack-8" data-testid="layer-list">
            <div class="toolbar stack-4">
                <span class="text-label">{"Layers"}</span>
                <div class="inline-controls" data-testid="echo-controls">
                    <label class="sr-only" for="echo-count">{"Echo copies"}</label>
                    <input
                        id="echo-count"
                        type="number"
                        min="1"
                        value={echo_spec.count.to_string()}
                        oninput={{let echo_spec = echo_spec.clone(); Callback::from(move |e: InputEvent| {
                            if let Some(input) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                                let val = input.value().parse::<u32>().unwrap_or(1).max(1);
                                let mut spec = (*echo_spec).clone();
                                spec.count = val;
                                echo_spec.set(spec);
                            }
                        })}}
                    />
                    <label class="sr-only" for="echo-dx">{"Echo offset X"}</label>
                    <input
                        id="echo-dx"
                        type="number"
                        step="1"
                        value={echo_spec.offset_x.to_string()}
                        oninput={{let echo_spec = echo_spec.clone(); Callback::from(move |e: InputEvent| {
                            if let Some(input) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                                let val = input.value().parse::<f64>().unwrap_or(0.0);
                                let mut spec = (*echo_spec).clone();
                                spec.offset_x = val;
                                echo_spec.set(spec);
                            }
                        })}}
                    />
                    <label class="sr-only" for="echo-dy">{"Echo offset Y"}</label>
                    <input
                        id="echo-dy"
                        type="number"
                        step="1"
                        value={echo_spec.offset_y.to_string()}
                        oninput={{let echo_spec = echo_spec.clone(); Callback::from(move |e: InputEvent| {
                            if let Some(input) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                                let val = input.value().parse::<f64>().unwrap_or(0.0);
                                let mut spec = (*echo_spec).clone();
                                spec.offset_y = val;
                                echo_spec.set(spec);
                            }
                        })}}
                    />
                    <label class="sr-only" for="echo-scale">{"Echo scale per step"}</label>
                    <input
                        id="echo-scale"
                        type="number"
                        step="0.01"
                        min="0.01"
                        value={echo_spec.scale.to_string()}
                        oninput={{let echo_spec = echo_spec.clone(); Callback::from(move |e: InputEvent| {
                            if let Some(input) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                                let val = input.value().parse::<f64>().unwrap_or(1.0);
                                let mut spec = (*echo_spec).clone();
                                spec.scale = if val <= 0.0 { 0.01 } else { val };
                                echo_spec.set(spec);
                            }
                        })}}
                    />
                    <label class="sr-only" for="echo-alpha">{"Echo alpha decay"}</label>
                    <input
                        id="echo-alpha"
                        type="number"
                        step="0.05"
                        min="0.0"
                        value={echo_spec.alpha_decay.to_string()}
                        oninput={{let echo_spec = echo_spec.clone(); Callback::from(move |e: InputEvent| {
                            if let Some(input) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                                let val = input.value().parse::<f32>().unwrap_or(1.0);
                                let mut spec = (*echo_spec).clone();
                                spec.alpha_decay = if val < 0.0 { 0.0 } else { val };
                                echo_spec.set(spec);
                            }
                        })}}
                    />
                    <label class="sr-only" for="echo-ea">{"Evolution alpha multiplier"}</label>
                    <input
                        id="echo-ea"
                        type="number"
                        step="0.05"
                        min="0.0"
                        value={echo_spec.evol_alpha.to_string()}
                        oninput={{let echo_spec = echo_spec.clone(); Callback::from(move |e: InputEvent| {
                            if let Some(input) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                                let val = input.value().parse::<f64>().unwrap_or(1.0).max(0.0);
                                let mut spec = (*echo_spec).clone();
                                spec.evol_alpha = val;
                                echo_spec.set(spec);
                            }
                        })}}
                    />
                    <label class="sr-only" for="echo-eb">{"Evolution beta multiplier"}</label>
                    <input
                        id="echo-eb"
                        type="number"
                        step="0.05"
                        min="0.0"
                        value={echo_spec.evol_beta.to_string()}
                        oninput={{let echo_spec = echo_spec.clone(); Callback::from(move |e: InputEvent| {
                            if let Some(input) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                                let val = input.value().parse::<f64>().unwrap_or(1.0).max(0.0);
                                let mut spec = (*echo_spec).clone();
                                spec.evol_beta = val;
                                echo_spec.set(spec);
                            }
                        })}}
                    />
                    <label class="sr-only" for="echo-ya">{"Yarn alpha multiplier"}</label>
                    <input
                        id="echo-ya"
                        type="number"
                        step="0.05"
                        min="0.0"
                        value={echo_spec.yarn_alpha.to_string()}
                        oninput={{let echo_spec = echo_spec.clone(); Callback::from(move |e: InputEvent| {
                            if let Some(input) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                                let val = input.value().parse::<f64>().unwrap_or(1.0).max(0.0);
                                let mut spec = (*echo_spec).clone();
                                spec.yarn_alpha = val;
                                echo_spec.set(spec);
                            }
                        })}}
                    />
                    <label class="sr-only" for="echo-yb">{"Yarn beta multiplier"}</label>
                    <input
                        id="echo-yb"
                        type="number"
                        step="0.05"
                        min="0.0"
                        value={echo_spec.yarn_beta.to_string()}
                        oninput={{let echo_spec = echo_spec.clone(); Callback::from(move |e: InputEvent| {
                            if let Some(input) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                                let val = input.value().parse::<f64>().unwrap_or(1.0).max(0.0);
                                let mut spec = (*echo_spec).clone();
                                spec.yarn_beta = val;
                                echo_spec.set(spec);
                            }
                        })}}
                    />
                    <label class="sr-only" for="echo-c">{"c multiplier"}</label>
                    <input
                        id="echo-c"
                        type="number"
                        step="0.1"
                        min="1.0"
                        value={echo_spec.c_multiplier.to_string()}
                        oninput={{let echo_spec = echo_spec.clone(); Callback::from(move |e: InputEvent| {
                            if let Some(input) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                                let val = input.value().parse::<f64>().unwrap_or(1.0);
                                let mut spec = (*echo_spec).clone();
                                spec.c_multiplier = if val < 1.0 { 1.0 } else { val };
                                echo_spec.set(spec);
                            }
                        })}}
                    />
                    <button class="btn subtle" data-testid="echo-layers" onclick={on_echo}>{"Create echoes"}</button>
                </div>
                <button class="btn" onclick={on_add}>{"Add layer"}</button>
            </div>
            <ul class="layer-list" aria-label="Layer stack">
                { list }
            </ul>
        </div>
    }
}
