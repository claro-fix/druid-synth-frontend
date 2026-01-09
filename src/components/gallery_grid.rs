use yew::prelude::*;
use wasm_bindgen::JsCast;

#[derive(Clone, PartialEq)]
pub struct PresetMeta {
    pub name: String,
}

#[derive(Properties, PartialEq, Clone)]
pub struct GalleryGridProps {
    pub items: Vec<PresetMeta>,
    #[prop_or(false)]
    pub loading: bool,
}

#[function_component(GalleryGrid)]
pub fn gallery_grid(props: &GalleryGridProps) -> Html {
    // Keep a local selection index
    let selected = use_state(|| None::<usize>);
    let mut items = props.items.clone();
    items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    let len = items.len();

    if props.loading {
        // Loading skeletons
        return html! {
            <div class="gallery-grid grid-auto" role="listbox" aria-label="Presets (loading)">
                { (0..8).map(|i| html!{ <div key={i} class="skeleton" aria-hidden="true" /> }).collect::<Html>() }
            </div>
        };
    }

    if items.is_empty() {
        return html! {
            <div class="gallery-empty" role="note" aria-label="No presets">
                <p>{"No presets available."}</p>
                <p><a href="#" aria-label="Open documentation">{"See documentation to create or import presets."}</a></p>
            </div>
        };
    }

    let on_keydown = {
        let selected = selected.clone();
        let len = len;
        Callback::from(move |e: web_sys::KeyboardEvent| {
            let key = e.key();
            let mut idx = (*selected).unwrap_or(0);
            match key.as_str() {
                "ArrowRight" => {
                    idx = (idx.saturating_add(1)).min(len.saturating_sub(1));
                }
                "ArrowLeft" => {
                    idx = idx.saturating_sub(1);
                }
                "Enter" | " " | "Space" => {
                    // Select the currently focused thumbnail if present.
                    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                        if let Some(active) = doc.active_element() {
                            if let Some(testid) = active.get_attribute("data-testid") {
                                if let Some(suffix) = testid.strip_prefix("thumb-") {
                                    if let Ok(n) = suffix.parse::<usize>() {
                                        selected.set(Some(n));
                                    }
                                }
                            }
                        }
                    }
                    e.prevent_default();
                    return;
                }
                _ => return,
            }
            // Clamp within bounds and update selection
            selected.set(Some(idx));
            // Attempt to focus the selected thumbnail for a11y
            if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                let sel = format!("[data-testid='thumb-{}']", idx);
                if let Ok(Some(el)) = doc.query_selector(&sel) {
                    let _ = el.dyn_into::<web_sys::HtmlElement>().map(|h| h.focus());
                }
            }
            e.prevent_default();
        })
    };

    html! {
        <div class="gallery-grid grid-auto" role="listbox" aria-label="Presets" tabindex="0" onkeydown={on_keydown}>
            { for items.iter().enumerate().map(|(i, it)| {
                let is_sel = (*selected)==Some(i);
                let selected_setter = selected.clone();
                html!{
                    <crate::components::thumbnail::Thumbnail
                        key={format!("{}-{}", it.name, i)}
                        id={i as u64}
                        label={it.name.clone()}
                        url={None::<String>}
                        size_px={72u32}
                        selected={is_sel}
                        is_previous={false}
                        index={i}
                        on_select={{ Callback::from(move |_| selected_setter.set(Some(i))) }}
                        on_restore_previous={None::<Callback<web_sys::MouseEvent>>}
                    />
                }
            }) }
        </div>
    }
}
