use yew::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::MouseEvent;
use crate::history_ring::Entry as RingEntry;

#[derive(Properties, PartialEq)]
pub struct HistoryStripProps {
    // Entries are expected in presentation order (oldest → newest) for left→right layout.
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
    // Focus the selected item when selection changes to preserve keyboard context
    {
        let container_ref = container_ref.clone();
        let sel = props.selected_id;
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
    let mut display: Vec<&RingEntry> = props.entries.iter().collect();
    // Exclude previous when show_recent to enforce K-1 rule if a matching id is provided
    if props.show_recent {
        if let Some(pid) = props.previous_id {
            display.retain(|e| e.id != pid);
        }
    }
    // Presentation order: newest last (left→right oldest→newest)
    // Compute navigation bounds within the visible display list
    let (prev_sel, next_sel) = if let Some(sel) = props.selected_id {
        if let Some(pos) = display.iter().position(|e| e.id == sel) {
            let prev = if pos > 0 { Some(display[pos - 1].id) } else { None };
            let next = if pos + 1 < display.len() { Some(display[pos + 1].id) } else { None };
            (prev, next)
        } else {
            (None, None)
        }
    } else {
        (None, None)
    };
    let on_prev = {
        let on_select = props.on_select.clone();
        Callback::from(move |_| {
            if let Some(id) = prev_sel {
                on_select.emit(id);
            }
        })
    };
    let on_next = {
        let on_select = props.on_select.clone();
        Callback::from(move |_| {
            if let Some(id) = next_sel {
                on_select.emit(id);
            }
        })
    };
    html! {
        <div ref={container_ref}
            class="history-strip" data-testid="history-strip" role="listbox" aria-label="Snapshots history" style="display:flex; align-items:center; gap:6px; overflow-x:auto;">
            <button type="button" class="btn" data-testid="history-prev-btn" aria-label="Previous snapshot" onclick={on_prev.clone()} disabled={prev_sel.is_none()}>{"Prev"}</button>
            { for display.into_iter().map(|e| {
                let short = &e.hash8;
                let selected = props.selected_id == Some(e.id);
                let is_previous = props.show_recent && props.previous_id == Some(e.id);
                let mut label = format!("Snapshot {} {}", e.id, short);
                if is_previous {
                    label.push_str(" – Restore to Easel");
                }
                let src = if let Some(u) = e.url.as_ref() { if !u.is_empty() && u != "about:blank" { u.clone() } else { format!("https://via.placeholder.com/90x60?text={}", short) } } else { format!("https://via.placeholder.com/90x60?text={}", short) };
                let on_click = {
                    let on_select = props.on_select.clone();
                    let on_restore = props.on_restore_previous.clone();
                    let id = e.id;
                    let is_prev2 = is_previous;
                    Callback::from(move |evt: MouseEvent| {
                        if is_prev2 {
                            if let Some(cb) = on_restore.as_ref() {
                                cb.emit(evt);
                                return;
                            }
                        }
                        on_select.emit(id)
                    })
                };
                html! {
                    <button type="button"
                        class={classes!("history-thumb", if selected {"history-thumb--selected"} else {""})}
                        role="option"
                        aria-label={label.clone()}
                        aria-selected={selected.to_string()}
                        onclick={on_click}
                        data-snapshot-id={e.id.to_string()}
                        data-is-previous={if is_previous {"true"} else {"false"}}
                        title={if is_previous {"Restore to Easel"} else {"Open snapshot preview"}}
                        style="min-width:90px; height:60px; background:#111; border:1px solid #222; padding:0; display:inline-flex; align-items:center; justify-content:center; overflow:hidden;">
                        <img src={src}
                             alt={label.clone()}
                             width={90.to_string()}
                             height={60.to_string()}
                             style="display:block; width:90px; height:60px; object-fit:cover;" />
                    </button>
                }
            }) }
            <button type="button" class="btn" data-testid="history-next-btn" aria-label="Next snapshot" onclick={on_next.clone()} disabled={next_sel.is_none()}>{"Next"}</button>
        </div>
    }
}
