// Deprecated legacy ExportPanel test replaced: ensures new public cluster export exists.
use pf_synth_preset_editor::PublicRenderExportCluster;
use pf_synth_preset_editor::render_orchestrator::RenderMode;

#[test]
fn render_export_cluster_public_reexport_exists() {
    // Just ensure the public symbol can be referred to (type identity not asserted here).
    fn _accept<T>(_t: T) {}
    _accept::<fn() -> yew::Html>(
        || yew::html! {<PublicRenderExportCluster loading={false} last_object_url={None::<String>} error_message={None::<String>} width_px={1400u32} height_px={1400u32} bloom_status={None} backend_in_flight={false} render_mode={RenderMode::WasmBloom} can_manual_render={true} on_render_now={yew::Callback::from(|_|{})} on_download_png={yew::Callback::from(|_|{})} on_download_json={yew::Callback::from(|_|{})} on_toggle_render_mode={yew::Callback::from(|_|{})} />},
    );
}
