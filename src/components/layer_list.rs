use yew::prelude::*;
use web_sys::DragEvent;

use crate::components::canvas_store::use_canvas_store;

#[function_component(LayerList)]
pub fn layer_list() -> Html {
    let store = use_canvas_store();
    let drag_from = use_state(|| None::<usize>);

    let Some(store) = store else {
        return html! { <div class="rail-card rail-card--stack">{"Layers unavailable (store missing)"}</div> };
    };

    let on_add = {
        let store = store.clone();
        Callback::from(move |_| store.add_layer.emit(()))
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
    <div class="rail-card rail-card--stack" data-testid="layer-list" role="region" aria-label="Layers">
        <div class="rail-header">
            <div class="rail-title">{"Layers"}</div>
            <div class="rail-actions">
                <button class="rail-btn rail-btn--primary" onclick={on_add.clone()} aria-label="Add layer">{"Add layer"}</button>
            </div>
        </div>

        <div class="rail-section" aria-label="Layer list">
            <ul class="layer-list" role="listbox">
                { list }
            </ul>
        </div>
    </div>
    }
}
