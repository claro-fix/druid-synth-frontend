use yew::prelude::*;
use crate::components::render_status_util::format_status_line;

#[derive(Properties, PartialEq, Clone)]
pub struct RenderExportClusterProps {
    pub loading: bool,
    pub last_object_url: Option<String>,
    pub size_px: u32,
    pub can_manual_render: bool,
    pub on_render_now: Callback<web_sys::MouseEvent>,
    pub on_download: Callback<web_sys::MouseEvent>,
}

#[function_component(RenderExportCluster)]
pub fn render_export_cluster(props: &RenderExportClusterProps) -> Html {
    let policy = crate::persistence::get_render_trigger_policy();
    let debounce_ms = crate::persistence::get_u32(crate::persistence::keys::RENDER_DEBOUNCE_MS, 300);
    let status_core = format_status_line(props.size_px, &policy, debounce_ms);
    let prefix = if props.loading {
        "Rendering — "
    } else if props.last_object_url.is_some() {
        "Ready — "
    } else {
        ""
    };
    let status_line = format!("{}{}", prefix, status_core);
    html! {
        <div class="render-export-cluster" data-testid="render-export-cluster" aria-label="Render & Export" role="group">
            <div class="row gap-2 items-center">
                { if props.can_manual_render { html!{<button class="btn" data-testid="render-now" aria-label="Render Now" onclick={props.on_render_now.clone()} disabled={props.loading}>{ if props.loading {"Rendering..."} else {"Render"} }</button>} } else { html!{} } }
                <button class="btn" data-testid="download-btn" aria-label="Download" onclick={props.on_download.clone()} disabled={props.loading || props.last_object_url.is_none()}> {"Download"} </button>
                <span class="status-line hint" data-testid="status-line" role="status" aria-live="polite">{ status_line }</span>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn status_line_formats() {
        use crate::persistence::RenderTriggerPolicy as P;
        assert_eq!(format_status_line(1400, &P::AutoDebounced, 300), "1400 px • Debounced • 300 ms");
    }
}
