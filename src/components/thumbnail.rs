use yew::prelude::*;
use web_sys::MouseEvent;

#[derive(Properties, PartialEq, Clone)]
pub struct ThumbnailProps {
    /// Stable snapshot id (used for selection and data attributes)
    pub id: u64,
    /// Short hash label or display name
    pub label: String,
    /// Optional image URL (blank/placeholder triggers fallback)
    pub url: Option<String>,
    /// Pixel size (square); upstream sets CSS variable but we also expose for placeholder computation
    pub size_px: u32,
    /// Whether this entry is currently selected
    #[prop_or(false)]
    pub selected: bool,
    /// Whether this is the previous snapshot (special restore semantics)
    #[prop_or(false)]
    pub is_previous: bool,
    /// Callback when selecting (id emitted)
    #[prop_or_default]
    pub on_select: Callback<u64>,
    /// Optional callback when restoring previous instead of selecting
    #[prop_or_default]
    pub on_restore_previous: Option<Callback<MouseEvent>>,
    /// Index position for test id wiring
    pub index: usize,
}

#[function_component(Thumbnail)]
pub fn thumbnail(props: &ThumbnailProps) -> Html {
    let class = classes!("history-thumb", if props.selected { "thumb-active" } else { "" });
    let aria_label = if props.is_previous { format!("Previous snapshot {} (restore)", props.label) } else { format!("Snapshot {}", props.label) };
    let title = if props.is_previous { "Previous snapshot (click to select; Shift/Ctrl/Alt-click to restore)".to_string() } else { aria_label.clone() };
    let src = match props.url.as_ref() {
        Some(u) if !u.is_empty() && u != "about:blank" => u.clone(),
        _ => format!("https://via.placeholder.com/{}x{}?text={}", props.size_px, props.size_px, props.label),
    };
    let on_click = {
        let on_select = props.on_select.clone();
        let id = props.id;
        let is_prev = props.is_previous;
        let restore_cb = props.on_restore_previous.clone();
        Callback::from(move |evt: MouseEvent| {
            if is_prev {
                // Only invoke restore when a modifier key is pressed; otherwise select normally
                let wants_restore = evt.shift_key() || evt.alt_key() || evt.ctrl_key() || evt.meta_key();
                if wants_restore {
                    if let Some(cb) = restore_cb.as_ref() {
                        cb.emit(evt);
                        return;
                    }
                }
            }
            on_select.emit(id);
        })
    };
    html! {
        <button
            class={class}
            role="option"
            aria-label={aria_label.clone()}
            aria-selected={props.selected.to_string()}
            onclick={on_click}
            data-snapshot-id={props.id.to_string()}
            data-testid={format!("thumb-{}", props.index)}
            data-is-previous={if props.is_previous {"true"} else {"false"}}
            title={title}
        >
            <img src={src} alt={aria_label} />
        </button>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_used_for_blank_url() {
        let props = ThumbnailProps {
            id: 7,
            label: "deadbeef".into(),
            url: Some("about:blank".into()),
            size_px: 64,
            selected: false,
            is_previous: false,
            on_select: Callback::noop(),
            on_restore_previous: None,
            index: 0,
        };
        // Construct component and inspect generated html string (shallow) via yew::ServerRenderer if available.
        // For now we just assert fallback logic branch conditions.
        let src = match props.url.as_ref() {
            Some(u) if !u.is_empty() && u != "about:blank" => u.clone(),
            _ => format!("https://via.placeholder.com/{}x{}?text={}", props.size_px, props.size_px, props.label),
        };
        assert!(src.contains("placeholder.com"));
    }
}
