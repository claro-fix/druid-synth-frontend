use yew::prelude::*;
use crate::snapshots::SnapshotEntry;

#[derive(Properties, PartialEq)]
pub struct HistoryStripProps {
    pub entries: Vec<SnapshotEntry>, // newest at end
    pub show_recent: bool,
    pub previous_id: Option<u32>,
    pub selected_id: Option<u32>,
    pub on_select: Callback<u32>,
    #[prop_or_default]
    pub on_restore_previous: Option<Callback<()>>,
}

#[function_component(HistoryStrip)]
pub fn history_strip(props: &HistoryStripProps) -> Html {
    let mut display: Vec<&SnapshotEntry> = props.entries.iter().collect();
    // Exclude previous when show_recent to enforce K-1 rule
    if props.show_recent {
        if let Some(pid) = props.previous_id {
            display.retain(|e| e.id != pid);
        }
    }
    // Newest-first presentation: reverse iterate
    display.reverse();
    html! {
        <div class="history-strip" data-testid="history-strip" style="display:flex; gap:6px; overflow-x:auto;">
            { for display.into_iter().map(|e| {
                let short = &e.hash[..e.hash.len().min(8)];
                let selected = props.selected_id == Some(e.id);
                let label = format!("Snapshot {} {}", e.id, short);
                let on_click = {
                    let on_select = props.on_select.clone();
                    let on_restore = props.on_restore_previous.clone();
                    let id = e.id;
                    let is_previous = props.show_recent && props.previous_id == Some(e.id);
                    Callback::from(move |_| {
                        if is_previous {
                            if let Some(cb) = on_restore.as_ref() {
                                cb.emit(());
                                return;
                            }
                        }
                        on_select.emit(id)
                    })
                };
                html! {
                    <button type="button"
                        class={classes!("history-thumb", if selected {"history-thumb--selected"} else {""})}
                        aria-label={label.clone()}
                        aria-selected={selected.to_string()}
                        onclick={on_click}
                        data-snapshot-id={e.id.to_string()}
                        style="min-width:90px; height:60px; background:#111; border:1px solid #222; font-size:10px; color:#ccc;">
                        {short}
                    </button>
                }
            }) }
        </div>
    }
}
