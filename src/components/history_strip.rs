use yew::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{MouseEvent, HtmlElement};
use crate::history_ring::Entry as RingEntry;
use crate::history_helpers::{THUMB_SIZES, history_filter_visible, compute_nav_neighbors};
use crate::history_service::{HistoryState};
use crate::components::{thumbnail_size_slider::ThumbnailSizeSlider, history_nav_buttons::HistoryNavButtons, thumbnail::Thumbnail};

#[derive(Properties, PartialEq)]
pub struct HistoryStripProps {
    /// Entries are expected in presentation order (oldest → newest) for left→right layout.
    pub entries: Vec<RingEntry>,
    pub show_recent: bool,
    pub previous_id: Option<u64>,
    pub selected_id: Option<u64>,
    pub on_select: Callback<u64>,
    #[prop_or_default]
    pub on_restore_previous: Option<Callback<MouseEvent>>,
}

#[function_component(HistoryStrip)]
pub fn history_strip(props: &HistoryStripProps) -> Html {
    let container_ref = use_node_ref();
    let size_index = use_state(|| 2usize); // default index
    let thumb_size = THUMB_SIZES[*size_index];
    // Determine effective selected id: prefer provided selection, else default to newest entry
    let newest_id = props.entries.last().map(|e| e.id);
    let effective_selected_id = props.selected_id.or(newest_id);
    // Focus the selected item when selection changes to preserve keyboard context
    {
        let container_ref = container_ref.clone();
        let sel = effective_selected_id;
        use_effect_with(sel, move |&sid| {
            if let Some(id) = sid {
                if let Some(el) = container_ref.cast::<web_sys::Element>() {
                    let selector = format!("[data-snapshot-id='{}']", id);
                    if let Ok(Some(node)) = el.query_selector(&selector) {
                        if let Ok(btn) = node.dyn_into::<web_sys::HtmlElement>() {
                            let _ = btn.focus();
                        }
                    }
                }
            }
        });
    }
    // Build filtered references (oldest→newest) via pure helper for testability.
    // Build HistoryState service instance (cheap clone of entries) and compute filtered + neighbors.
    let service_computed = {
        let state = HistoryState {
            entries_oldest_to_newest: props.entries.clone(),
            previous_id: props.previous_id,
            show_recent: props.show_recent,
            selected_id: effective_selected_id,
            size_index: *size_index,
        };
        state.compute()
    };
    let prev_sel = service_computed.prev_nav;
    let next_sel = service_computed.next_nav;
    let filtered_refs: Vec<RingEntry> = service_computed.filtered_refs.clone();
    // If there's no external selection yet but we have entries, emit selection for newest to sync parent state
    {
        let on_select = props.on_select.clone();
        let effective_selected_id = effective_selected_id;
        use_effect_with((effective_selected_id, filtered_refs.len()), move |(sid, len)| {
            if sid.is_none() && *len > 0 {
                // select newest (last entry in props.entries)
                if let Some(newest) = effective_selected_id {
                    on_select.emit(newest);
                }
            }
        });
    }
    // Navigation handled via HistoryNavButtons invoking global ring selection
    let on_size_change = {
        let size_index = size_index.clone();
        Callback::from(move |new_idx: usize| size_index.set(new_idx))
    };
    // Apply CSS variable for size to scroll container once mounted or size changes
    {
        let container_ref = container_ref.clone();
        let size = thumb_size;
        use_effect_with(size, move |&s| {
            if let Some(el) = container_ref.cast::<HtmlElement>() {
                let _ = el.style().set_property("--pfse-thumb-size", &format!("{}px", s));
            }
        });
    }
    html! {
        <div ref={container_ref}
            class="history-strip" data-testid="history-strip" role="listbox" aria-label="Snapshots history">
            <div class="history-strip-controls" data-testid="history-strip-controls">
                <HistoryNavButtons prev_id={prev_sel} next_id={next_sel} on_select={props.on_select.clone()} />
                <ThumbnailSizeSlider size_index={*size_index} on_change={on_size_change} />
            </div>
            <div class="history-strip-scroll" data-testid="history-strip-scroll">
            { for filtered_refs.into_iter().enumerate().map(|(idx,e)| {
                let is_previous = props.show_recent && props.previous_id == Some(e.id);
                html! { <Thumbnail
                    id={e.id}
                    label={e.hash8.clone()}
                    url={e.url.clone()}
                    size_px={thumb_size}
                    selected={effective_selected_id == Some(e.id)}
                    is_previous={is_previous}
                    on_select={props.on_select.clone()}
                    on_restore_previous={props.on_restore_previous.clone()}
                    index={idx}
                /> }
            }) }
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone)]
    struct DummyEntry {
        id: u64,
    }

    fn ids(v: &[&RingEntry]) -> Vec<u64> {
        v.iter().map(|e| e.id).collect()
    }

    #[test]
    fn filtering_preserves_two_entries() {
        // Simulate 2 entries with previous pointing to first; expect both kept.
        let e1 = RingEntry { id: 1, hash8: "a".into(), url: None, params: None };
        let e2 = RingEntry { id: 2, hash8: "b".into(), url: None, params: None };
        let mut display: Vec<&RingEntry> = vec![&e1, &e2];
        let previous_id = Some(1);
        if display.len() > 2 {
            if let Some(pid) = previous_id {
                display.retain(|e| e.id != pid);
            }
        }
        assert_eq!(ids(&display), vec![1, 2]);
    }

    #[test]
    fn filtering_applies_after_third_entry() {
        // With 3 entries newest last (presentation) and previous=second, expect previous filtered.
        let e1 = RingEntry { id: 1, hash8: "a".into(), url: None, params: None }; // oldest
        let e2 = RingEntry { id: 2, hash8: "b".into(), url: None, params: None }; // previous
        let e3 = RingEntry { id: 3, hash8: "c".into(), url: None, params: None }; // newest
        let mut display: Vec<&RingEntry> = vec![&e1, &e2, &e3];
        let previous_id = Some(2);
        if display.len() > 2 {
            if let Some(pid) = previous_id {
                display.retain(|e| e.id != pid);
            }
        }
        assert_eq!(ids(&display), vec![1, 3]);
    }
}
