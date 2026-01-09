use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct HistoryNavButtonsProps {
    pub prev_id: Option<u64>,
    pub next_id: Option<u64>,
    pub on_select: Callback<u64>,
}

#[function_component(HistoryNavButtons)]
pub fn history_nav_buttons(props: &HistoryNavButtonsProps) -> Html {
    let on_prev = {
        let on_select = props.on_select.clone();
        Callback::from(move |_| {
            if let Some(id) = crate::history_ring::select_prev() {
                on_select.emit(id);
                // Optional: recover params for orchestrator here via crate::history_ring::get_selected_params()
            }
        })
    };
    let on_next = {
        let on_select = props.on_select.clone();
        Callback::from(move |_| {
            if let Some(id) = crate::history_ring::select_next() {
                on_select.emit(id);
            }
        })
    };
    html! {
        <div class="history-strip-controls" data-testid="history-strip-controls">
            <button class="btn cursor-pointer" id="thumb-prev-btn" data-testid="thumb-prev-btn" aria-label="Previous snapshot" onclick={on_prev} disabled={props.prev_id.is_none()}>{"Prev"}</button>
            <button class="btn cursor-pointer" id="thumb-next-btn" data-testid="thumb-next-btn" aria-label="Next snapshot" onclick={on_next} disabled={props.next_id.is_none()}>{"Next"}</button>
        </div>
    }
}
