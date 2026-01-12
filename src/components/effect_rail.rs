use web_sys::HtmlInputElement;
use yew::prelude::*;

#[derive(Clone, PartialEq)]
struct EffectSlot {
    id: u32,
    label: String,
    bypassed: bool,
}

/// Horizontal rail with fixed Replicator head, add-pill slots, and inline arrows for reorder.
#[function_component(EffectRail)]
pub fn effect_rail() -> Html {
    let chain = use_state(|| vec![EffectSlot { id: 1, label: "Fx 1".to_string(), bypassed: false }]);
    let next_id = use_state(|| 2u32);
    let replicator_k = use_state(|| 1u32);
    let replicator_ghost = use_state(|| false);

    let insert_at = {
        let chain = chain.clone();
        let next_id = next_id.clone();
        Callback::from(move |position: usize| {
            let mut slots = (*chain).clone();
            let id = *next_id;
            next_id.set(id + 1);
            let clamped = position.min(slots.len());
            slots.insert(clamped, EffectSlot { id, label: format!("Fx {}", id), bypassed: false });
            chain.set(slots);
        })
    };

    let toggle_replicator_mode = {
        let replicator_ghost = replicator_ghost.clone();
        Callback::from(move |_| replicator_ghost.set(!*replicator_ghost))
    };

    let on_replicator_k_change = {
        let replicator_k = replicator_k.clone();
        Callback::from(move |evt: InputEvent| {
            if let Some(input) = evt.target_dyn_into::<HtmlInputElement>() {
                if let Ok(parsed) = input.value().parse::<u32>() {
                    if parsed >= 1 {
                        replicator_k.set(parsed);
                        return;
                    }
                }
                replicator_k.set(1);
            }
        })
    };

    let dec_replicator_k = {
        let replicator_k = replicator_k.clone();
        Callback::from(move |_| {
            let current = *replicator_k;
            let next = current.saturating_sub(1).max(1);
            replicator_k.set(next);
        })
    };

    let inc_replicator_k = {
        let replicator_k = replicator_k.clone();
        Callback::from(move |_| replicator_k.set(*replicator_k + 1))
    };

    let toggle_slot_bypass = {
        let chain = chain.clone();
        Callback::from(move |id: u32| {
            let mut slots = (*chain).clone();
            if let Some(slot) = slots.iter_mut().find(|slot| slot.id == id) {
                slot.bypassed = !slot.bypassed;
                chain.set(slots);
            }
        })
    };

    let move_left = {
        let chain = chain.clone();
        Callback::from(move |id: u32| {
            let mut slots = (*chain).clone();
            if let Some(idx) = slots.iter().position(|slot| slot.id == id) {
                if idx > 0 {
                    slots.swap(idx, idx - 1);
                    chain.set(slots);
                }
            }
        })
    };

    let move_right = {
        let chain = chain.clone();
        Callback::from(move |id: u32| {
            let mut slots = (*chain).clone();
            if let Some(idx) = slots.iter().position(|slot| slot.id == id) {
                if idx + 1 < slots.len() {
                    slots.swap(idx, idx + 1);
                    chain.set(slots);
                }
            }
        })
    };

    let render_add_pill = |position: usize, label: String| {
        let insert_at = insert_at.clone();
        html! {
            <button
                type="button"
                class="effect-rail__add"
                aria-label={label.clone()}
                onclick={Callback::from(move |_| insert_at.emit(position))}
            >
                <span aria-hidden="true">{"+"}</span>
                <span class="effect-rail__add-label">{"Add"}</span>
                <span class="sr-only">{label}</span>
            </button>
        }
    };

    let render_slot = |slot: &EffectSlot, idx: usize, len: usize| {
        let toggle_slot_bypass = toggle_slot_bypass.clone();
        let move_left = move_left.clone();
        let move_right = move_right.clone();
        let can_move_left = idx > 0;
        let can_move_right = idx + 1 < len;

        let slot_id = slot.id;
        let slot_label = slot.label.clone();

        html! {
            <div role="listitem" class="effect-slot" data-bypassed={slot.bypassed.to_string()}>
                <div class="effect-slot__info">
                    <span class="effect-slot__label">{ slot_label.clone() }</span>
                    <span class="effect-slot__meta">{format!("Slot {}", idx + 1)}</span>
                </div>
                <div class="effect-slot__controls">
                    <button
                        type="button"
                        class="rail-btn"
                        aria-pressed={(!slot.bypassed).to_string()}
                        onclick={Callback::from(move |_| toggle_slot_bypass.emit(slot_id))}
                    >
                        { if slot.bypassed { "Bypassed" } else { "Active" } }
                    </button>
                    <div class="effect-slot__arrows" aria-label="Reorder controls">
                        <button
                            type="button"
                            class="rail-btn rail-btn--ghost"
                            aria-label={format!("Move {} left", slot_label)}
                            onclick={Callback::from(move |_| move_left.emit(slot_id))}
                            disabled={!can_move_left}
                            aria-disabled={(!can_move_left).to_string()}
                        >
                            {"<"}
                        </button>
                        <button
                            type="button"
                            class="rail-btn rail-btn--ghost"
                            aria-label={format!("Move {} right", slot_label)}
                            onclick={Callback::from(move |_| move_right.emit(slot_id))}
                            disabled={!can_move_right}
                            aria-disabled={(!can_move_right).to_string()}
                        >
                            {">"}
                        </button>
                    </div>
                </div>
            </div>
        }
    };

    let slots = (*chain).clone();
    let total = slots.len();

    html! {
        <div class="stack-8" role="group" aria-label="Effect rail">
            <div class="effect-rail" role="list">
                <div role="listitem" class="effect-slot effect-slot--replicator" data-mode={if *replicator_ghost { "ghost" } else { "material" }}>
                    <div class="effect-slot__info">
                        <span class="effect-slot__label">{"Replicator"}</span>
                        <span class="effect-slot__meta">{format!("K = {}", *replicator_k)}</span>
                    </div>
                    <div class="effect-slot__controls effect-slot__controls--stacked">
                        <div class="replicator-k" aria-label="Replica count">
                            <span class="caption text-dim">{"K"}</span>
                            <div class="replicator-k__inputs">
                                <button type="button" class="rail-btn" aria-label="Decrease K" onclick={dec_replicator_k.clone()}>
                                    {"–"}
                                </button>
                                <input
                                    class="replicator-k__input"
                                    type="number"
                                    min="1"
                                    value={replicator_k.to_string()}
                                    oninput={on_replicator_k_change.clone()}
                                    aria-label="Replica count"
                                />
                                <button type="button" class="rail-btn" aria-label="Increase K" onclick={inc_replicator_k.clone()}>
                                    {"+"}
                                </button>
                            </div>
                        </div>
                        <button
                            type="button"
                            class="rail-btn"
                            aria-pressed={replicator_ghost.to_string()}
                            onclick={toggle_replicator_mode}
                        >
                            { if *replicator_ghost { "Ghost" } else { "Material" } }
                        </button>
                    </div>
                </div>

                { render_add_pill(0, "Add effect at head".to_string()) }

                { for slots.iter().enumerate().map(|(idx, slot)| {
                    html! {
                        <>
                            { render_slot(slot, idx, total) }
                            { render_add_pill(idx + 1, format!("Add after {}", slot.label)) }
                        </>
                    }
                }) }
            </div>
        </div>
    }
}
