use yew::prelude::*;
use crate::components::render_status_util::format_status_line;
use crate::render_orchestrator::{BloomStatus, RenderMode};

// Mode labels are kept in helpers to allow unit testing without rendering.
fn mode_badge_label(render_mode: RenderMode) -> &'static str {
    match render_mode {
        RenderMode::WasmBloom => "Bloom preview",
        RenderMode::BackendOnly => "Backend only",
    }
}

fn mode_toggle_label(render_mode: RenderMode) -> &'static str {
    match render_mode {
        RenderMode::WasmBloom => "Force backend",
        RenderMode::BackendOnly => "Use bloom preview",
    }
}

#[derive(Properties, PartialEq, Clone)]
pub struct RenderExportClusterProps {
    pub loading: bool,
    pub last_object_url: Option<String>,
    pub width_px: u32,
    pub height_px: u32,
    pub bloom_status: Option<BloomStatus>,
    pub backend_in_flight: bool,
    pub render_mode: RenderMode,
    pub can_manual_render: bool,
    pub on_render_now: Callback<web_sys::MouseEvent>,
    pub on_download_png: Callback<web_sys::MouseEvent>,
    pub on_download_json: Callback<web_sys::MouseEvent>,
    pub on_toggle_render_mode: Callback<web_sys::MouseEvent>,
}

#[function_component(RenderExportCluster)]
pub fn render_export_cluster(props: &RenderExportClusterProps) -> Html {
    // Toast API for request/success feedback
    let toast_api = use_context::<crate::components::toast::ToastApi>();
    let request_toast_id = use_state(|| None::<u64>);
    let policy = crate::persistence::get_render_trigger_policy();
    let debounce_ms = crate::persistence::get_u32(crate::persistence::keys::RENDER_DEBOUNCE_MS, 300);
    let render_px = props.width_px.min(props.height_px);
    let status_core = format_status_line(props.width_px, props.height_px, render_px, &policy, debounce_ms);
    let prefix = if props.loading {
        match props.bloom_status.as_ref() {
            Some(status) if status.complete => "Finalizing — ",
            Some(_) => "Blooming — ",
            None => "Rendering — ",
        }
    } else if props.last_object_url.is_some() {
        "Ready — "
    } else {
        ""
    };
    let status_line = format!("{}{}", prefix, status_core);

    let mode_badge = mode_badge_label(props.render_mode);
    let mode_toggle_label = mode_toggle_label(props.render_mode);

    // Inline badges for bloom progress and backend swap status.
    let bloom_badge = props.bloom_status.as_ref().map(|status| {
        let pass_num = status.pass.unwrap_or(0).saturating_add(1);
        let label = if status.complete { "Bloom complete".to_string() } else { format!("Bloom pass {}/7", pass_num) };
        html! { <span class="layer-pill" data-testid="bloom-badge">{ label }</span> }
    });
    let backend_badge = if props.backend_in_flight {
        let label = if props.bloom_status.as_ref().map(|b| b.complete).unwrap_or(false) { "Backend finalizing" } else { "Backend rendering" };
        Some(html! { <span class="layer-pill layer-pill--ghost" data-testid="backend-badge">{ label }</span> })
    } else {
        None
    };
    let show_badges = bloom_badge.is_some() || backend_badge.is_some();
    let bloom_badge_node = bloom_badge.unwrap_or_else(|| html! {});
    let backend_badge_node = backend_badge.unwrap_or_else(|| html! {});
    // Wire success toast when loading transitions to ready with a URL
    {
        let toast_api = toast_api.clone();
        let request_toast_id = request_toast_id.clone();
        let loading = props.loading;
        let url_opt = props.last_object_url.clone();
        use_effect_with((loading, url_opt), move |(loading, url_opt)| {
            if !*loading {
                if url_opt.is_some() {
                    if let Some(api) = toast_api.as_ref() {
                        if let Some(id) = *request_toast_id {
                            api.dismiss.emit(id);
                            request_toast_id.set(None);
                        }
                        // Also ensure any "Render requested" toast is removed by message, as a guard
                        api.dismiss_message.emit("Render requested".to_string());
                        api.add.emit(crate::components::toast::ToastRequest {
                            message: "Render complete".into(),
                            action_label: None,
                            on_action: None,
                            kind: Some(crate::components::toast::ToastKind::Success),
                            duration_ms: Some(1400),
                        });
                    }
                }
            }
            || ()
        });
    }

    // Render button handler to post a request toast
    let on_render_click = {
        let toast_api = toast_api.clone();
        let request_toast_id = request_toast_id.clone();
        let on_render_now = props.on_render_now.clone();
        Callback::from(move |e: web_sys::MouseEvent| {
            if let Some(api) = toast_api.as_ref() {
                if let Some(id) = *request_toast_id {
                    api.dismiss.emit(id);
                }
                let id = (api.add_with_id)(crate::components::toast::ToastRequest {
                    message: "Render requested".into(),
                    action_label: None,
                    on_action: None,
                    kind: Some(crate::components::toast::ToastKind::Info),
                    duration_ms: None,
                });
                if id != 0 {
                    request_toast_id.set(Some(id));
                }
            }
            on_render_now.emit(e);
        })
    };

    html! {
        <div class="render-export-cluster stack-8" data-testid="render-export-cluster" aria-label="Render & Export" role="group">
            <div class="row gap-2 items-center">
                { if props.can_manual_render {
                    html! { <button class="btn" data-testid="render-now" aria-label="Render Now" onclick={on_render_click.clone()} disabled={props.loading}>{ if props.loading {"Rendering..."} else {"Render"} }</button> }
                } else { html! {} } }
                <span class="status-line hint" data-testid="status-line" role="status" aria-live="polite">{ status_line }</span>
            </div>
            { if show_badges {
                html! {
                    <div class="row gap-2 items-center" data-testid="render-status-badges" aria-live="polite" role="status">
                        { bloom_badge_node.clone() }
                        { backend_badge_node.clone() }
                        <span class="layer-pill layer-pill--ghost" data-testid="render-mode-badge">{ mode_badge }</span>
                    </div>
                }
            } else { html! {} } }
            <div class="row gap-2 items-center">
                <button class="btn btn-primary" data-testid="download-png" aria-label="Download PNG" onclick={props.on_download_png.clone()} disabled={props.loading || props.last_object_url.is_none()}> {"Download PNG"} </button>
                <button class="btn" data-testid="download-json" aria-label="Download JSON" onclick={props.on_download_json.clone()} disabled={props.loading}> {"Download JSON"} </button>
                <button class="btn btn-ghost" data-testid="render-mode-toggle" aria-label={mode_toggle_label} onclick={props.on_toggle_render_mode.clone()}>
                    { mode_toggle_label }
                </button>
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
        assert_eq!(format_status_line(1400, 1400, 1400, &P::AutoDebounced, 300), "1400×1400 px (render 1400) • Debounced • 300 ms");
    }

    #[test]
    fn mode_labels_match_spec() {
        assert_eq!(mode_badge_label(RenderMode::WasmBloom), "Bloom preview");
        assert_eq!(mode_badge_label(RenderMode::BackendOnly), "Backend only");
        assert_eq!(mode_toggle_label(RenderMode::WasmBloom), "Force backend");
        assert_eq!(mode_toggle_label(RenderMode::BackendOnly), "Use bloom preview");
    }
}
