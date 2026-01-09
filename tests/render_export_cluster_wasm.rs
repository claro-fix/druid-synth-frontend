use wasm_bindgen_test::*;
use yew::prelude::*;
use web_sys::{window, Document};
use pf_synth_preset_editor::{PublicRenderExportCluster, PublicRenderExportClusterProps};
use pf_synth_preset_editor::persistence::{set_render_trigger_policy, RenderTriggerPolicy};

wasm_bindgen_test_configure!(run_in_browser);

fn doc() -> Document {
    window().unwrap().document().unwrap()
}

#[wasm_bindgen_test]
fn cluster_manual_policy_shows_render_button_and_status_line() {
    set_render_trigger_policy(&RenderTriggerPolicy::Manual);
    let container = doc().create_element("div").unwrap();
    doc().body().unwrap().append_child(&container).unwrap();
    let props = PublicRenderExportClusterProps {
        loading: false,
        last_object_url: None,
        size_px: 1400,
        can_manual_render: true,
        on_render_now: Callback::from(|_| {}),
        on_download: Callback::from(|_| {}),
    };
    yew::Renderer::<PublicRenderExportCluster>::with_root_and_props(container.clone().into(), props).render();
    let render_btn = container.query_selector("[data-testid=render-now]").unwrap();
    assert!(render_btn.is_some(), "Render button should be present under Manual policy");
    let status_line = container.query_selector("[data-testid=status-line]").unwrap().unwrap();
    let text = status_line.text_content().unwrap();
    assert!(text.contains("1400 px"));
    assert!(text.contains("Manual"));
}

#[wasm_bindgen_test]
fn cluster_auto_policy_hides_render_button() {
    set_render_trigger_policy(&RenderTriggerPolicy::AutoDebounced);
    let container = doc().create_element("div").unwrap();
    doc().body().unwrap().append_child(&container).unwrap();
    let props = PublicRenderExportClusterProps {
        loading: false,
        last_object_url: None,
        size_px: 800,
        can_manual_render: false,
        on_render_now: Callback::from(|_| {}),
        on_download: Callback::from(|_| {}),
    };
    yew::Renderer::<PublicRenderExportCluster>::with_root_and_props(container.clone().into(), props).render();
    let render_btn = container.query_selector("[data-testid=render-now]").unwrap();
    assert!(render_btn.is_none(), "Render button should be absent under Auto policy");
    let download_btn = container.query_selector("[data-testid=download-btn]").unwrap().unwrap();
    // Disabled because no object URL yet.
    let disabled = download_btn.get_attribute("disabled");
    assert!(disabled.is_some(), "Download button should start disabled without object URL");
}
