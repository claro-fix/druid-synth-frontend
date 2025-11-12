use yew::prelude::*;
use crate::snapshots::SnapshotEntry;

#[derive(Properties, PartialEq)]
pub struct PrimaryCanvasRowProps {
    pub current: Option<SnapshotEntry>,
    pub previous: Option<SnapshotEntry>,
    pub show_recent: bool,
}

#[function_component(PrimaryCanvasRow)]
pub fn primary_canvas_row(props: &PrimaryCanvasRowProps) -> Html {
    let current_label =
        props.current.as_ref().map(|e| format!("Current snapshot {}", &e.hash[..e.hash.len().min(8)])).unwrap_or_else(|| "Current (none)".into());
    let previous_label =
        props.previous.as_ref().map(|e| format!("Previous snapshot {}", &e.hash[..e.hash.len().min(8)])).unwrap_or_else(|| "Previous (none)".into());
    if props.show_recent {
        html! {
            <div class="primary-canvas-row two-up" data-testid="primary-canvas-row-two" style="display:flex; gap:12px;">
                <div class="canvas-slot current" role="img" aria-label={current_label.clone()} style="flex:1; min-height:400px; background:#0d0f12; border:1px solid #222;" />
                <div class="canvas-slot previous" role="img" aria-label={previous_label.clone()} style="flex:1; min-height:400px; background:#0d0f12; border:1px solid #222;" />
            </div>
        }
    } else {
        html! {
            <div class="primary-canvas-row single" data-testid="primary-canvas-row-single" role="img" aria-label={current_label} style="min-height:400px; background:#0d0f12; border:1px solid #222;" />
        }
    }
}
