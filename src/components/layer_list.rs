use yew::prelude::*;

use crate::components::canvas_store::use_canvas_store;
use crate::model::trace::TraceState;
use crate::model::fx::FxBoxState;

#[function_component(LayerList)]
pub fn layer_list() -> Html {
    let store = use_canvas_store();
    let Some(store) = store else {
        return html! { <div class="rail-card rail-card--stack">{"Layers unavailable (store missing)"}</div> };
    };

    let on_add = {
        let store = store.clone();
        Callback::from(move |_| store.add_layer.emit(()))
    };

    let metas = (*store.metas).clone();
    let selected_id = (*store.selected_id).clone();
    let entries = (*store.doc).entries.clone();

    let list = metas
        .iter()
        .enumerate()
        .map(|(idx, meta)| {
            let is_selected = selected_id.as_ref().map(|id| id == &meta.id).unwrap_or(false);
            let traces = if meta.traces.is_empty() { vec![TraceState::default()] } else { meta.traces.clone() };
            let fx_chain = if meta.fx_chain.is_empty() { vec![FxBoxState::replicator_identity()] } else { meta.fx_chain.clone() };
            let stats = entries.get(idx).map(|entry| {
                let trace_sum: f64 = entry.args.v.iter().copied().sum();
                trace_sum
            });
            let trace_sum = stats.unwrap_or(0.0);
            let trace_count = traces.len();
            let fx_count = fx_chain.len();
            let replicator_k = match fx_chain.first() {
                Some(FxBoxState::Replicator { k, .. }) => *k,
                _ => 1,
            };

            let select_layer = {
                let store = store.clone();
                let meta_id = meta.id.clone();
                Callback::from(move |_| store.select_layer.emit(Some(meta_id.clone())))
            };

            let toggle_visibility = {
                let store = store.clone();
                let meta_id = meta.id.clone();
                Callback::from(move |_| store.toggle_visibility.emit(meta_id.clone()))
            };

            let duplicate_layer = {
                let store = store.clone();
                let meta_id = meta.id.clone();
                Callback::from(move |_| store.duplicate_layer.emit(meta_id.clone()))
            };

            let delete_layer = {
                let store = store.clone();
                let meta_id = meta.id.clone();
                Callback::from(move |_| store.delete_layer.emit(meta_id.clone()))
            };

            html! {
                <li
                    key={meta.id.clone()}
                    class={classes!("layer-item", is_selected.then_some("selected"))}
                    aria-selected={is_selected.to_string()}
                >
                    <div class="layer-row layer-row--title">
                        <button class="layer-name" onclick={select_layer.clone()} aria-pressed={Some(is_selected.to_string())}>
                            { &meta.name }
                        </button>
                        <button
                            class="layer-icon-btn"
                            onclick={toggle_visibility}
                            aria-pressed={meta.visible.to_string()}
                            aria-label={if meta.visible {"Hide layer"} else {"Show layer"}}
                        >
                            { if meta.visible {"👁"} else {"🚫"} }
                        </button>
                    </div>
                    <div class="layer-row layer-row--subtitle">
                        <div class="layer-meta">
                            <span class="layer-pill">{format!("Traces: {}", trace_count)}</span>
                            <span class="layer-pill">{format!("FX: {}", fx_count)}</span>
                            <span class="layer-pill">{format!("Sum: {:.2}", trace_sum)}</span>
                        </div>
                        <div class="layer-actions">
                            <button class="layer-icon-btn" onclick={duplicate_layer} aria-label="Duplicate layer">{"⧉"}</button>
                            <button class="layer-icon-btn" onclick={delete_layer} aria-label="Delete layer">{"✕"}</button>
                        </div>
                    </div>
                    <div class="layer-row layer-row--trace-tabs" aria-label="Trace tabs">
                        <div class="layer-trace-tabs">
                            { for traces.iter().enumerate().map(|(t_idx, _)| html! {
                                <button class="layer-pill" aria-pressed={(t_idx == 0).to_string()}>
                                    { format!("Trace {}", t_idx + 1) }
                                </button>
                            }) }
                            <button class="layer-pill layer-pill--ghost" aria-pressed="false">{"+ Add trace"}</button>
                        </div>
                        <div class="layer-replicator" aria-label="Replicator">
                            <span class="caption text-dim">{"Replicator K"}</span>
                            <div class="layer-replicator-controls">
                                <button class="layer-icon-btn" aria-label="Decrease replicas" disabled={true}>{"–"}</button>
                                <input class="layer-replicator-input" type="number" min="1" value={replicator_k.to_string()} disabled={true} aria-label="Replica count" />
                                <button class="layer-icon-btn" aria-label="Increase replicas" disabled={true}>{"+"}</button>
                            </div>
                        </div>
                    </div>
                </li>
            }
        })
        .collect::<Html>();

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
