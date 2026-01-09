use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct ExportPanelProps {
    pub loading: bool,
    pub can_manual_render: bool,
    pub on_render_now: Callback<web_sys::MouseEvent>,
    pub on_download: Callback<web_sys::MouseEvent>,
    pub has_object_url: bool,
    #[prop_or_default]
    pub size_px: Option<u32>,
}

/// ExportPanel wiring for manual render and download.
#[function_component(ExportPanel)]
pub fn export_panel(props: &ExportPanelProps) -> Html {
    // Gather policy & debounce for status line.
    let policy = crate::persistence::get_render_trigger_policy();
    let debounce_ms = crate::persistence::get_u32(crate::persistence::keys::RENDER_DEBOUNCE_MS, 300);
    let size_px = props.size_px.unwrap_or_else(|| crate::persistence::get_u32(crate::persistence::keys::DEFAULT_RENDER_PX, 1400));
    let policy_label = match policy {
        crate::persistence::RenderTriggerPolicy::AutoOnChange => "Auto",
        crate::persistence::RenderTriggerPolicy::AutoDebounced => "Debounced",
        crate::persistence::RenderTriggerPolicy::AutoImmediate => "Immediate",
        crate::persistence::RenderTriggerPolicy::Manual => "Manual",
    };
    let status_line = format!("{} px • {} • {} ms", size_px, policy_label, debounce_ms);
    let ready_prefix = if props.has_object_url { "Ready — " } else if props.loading { "Rendering — " } else { "" };
    html! {
        <div class="pfse-panel stack-12" data-testid="panel-export" aria-label="Export Panel" role="region">
            <h3 class="h6 m-0">{"Export"}</h3>
            <div class="row gap-2">
                { if props.can_manual_render { html!{<button class="btn" aria-label="Render Now" onclick={props.on_render_now.clone()} disabled={props.loading}>{ if props.loading {"Rendering..."} else {"Render"} }</button>} } else { html!{} } }
                <button class="btn" aria-label="Download" onclick={props.on_download.clone()} disabled={!props.has_object_url || props.loading}>{"Download"}</button>
            </div>
            <div class="row items-center" role="status" aria-label="Render status" data-testid="render-status">
                <span class="hint truncate" title={status_line.clone()}>{ format!("{}{}", ready_prefix, status_line) }</span>
            </div>
        </div>
    }
}
