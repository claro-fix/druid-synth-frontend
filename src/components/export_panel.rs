use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct ExportPanelProps {
    pub loading: bool,
    pub can_manual_render: bool,
    pub on_render_now: Callback<web_sys::MouseEvent>,
    pub on_download: Callback<web_sys::MouseEvent>,
    pub has_object_url: bool,
}

/// ExportPanel wiring for manual render and download.
#[function_component(ExportPanel)]
pub fn export_panel(props: &ExportPanelProps) -> Html {
    html! {
        <div class="pfse-panel stack-12" data-testid="panel-export" aria-label="Export Panel" role="region">
            <h3 class="h6 m-0">{"Export"}</h3>
            <div class="row gap-2">
                { if props.can_manual_render { html!{<button class="btn" aria-label="Render Now" onclick={props.on_render_now.clone()} disabled={props.loading}>{ if props.loading {"Rendering..."} else {"Render"} }</button>} } else { html!{} } }
                <button class="btn" aria-label="Download" onclick={props.on_download.clone()} disabled={!props.has_object_url || props.loading}>{"Download"}</button>
            </div>
        </div>
    }
}
