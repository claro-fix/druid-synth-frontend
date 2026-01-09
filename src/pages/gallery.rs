use yew::prelude::*;

#[function_component(GalleryPage)]
pub fn gallery_page() -> Html {
    // Sample local items; in-scope data source is local-only.
    let items = use_state(|| {
        vec![
            crate::components::gallery_grid::PresetMeta { name: "Aurora".into() },
            crate::components::gallery_grid::PresetMeta { name: "Borealis".into() },
            crate::components::gallery_grid::PresetMeta { name: "Zephyr".into() },
            crate::components::gallery_grid::PresetMeta { name: "Cascade".into() },
        ]
    });
    let loading = use_state(|| false);
    html! {
        <div data-testid="page-gallery" aria-label="Gallery" style="display:flex; flex-direction:column; gap:12px;">
            <crate::components::gallery_grid::GalleryGrid items={(*items).clone()} loading={*loading} />
        </div>
    }
}
