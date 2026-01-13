use yew::prelude::*;
use crate::components::render_status_util::format_status_line;
use crate::render_orchestrator::{BloomStatus, RenderMode};

/// Human-friendly badge label describing the active render mode.
fn mode_badge_label(render_mode: RenderMode) -> &'static str {
    match render_mode {
        RenderMode::WasmBloom => "Bloom preview",
        RenderMode::BackendOnly => "Backend only",
    }
}

/// CTA label for toggling between bloom preview and backend-only rendering.
fn mode_toggle_label(render_mode: RenderMode) -> &'static str {
    match render_mode {
        RenderMode::WasmBloom => "Force backend",
        RenderMode::BackendOnly => "Use bloom preview",
    }
}

/// Returns true when the backend is running after a completed bloom preview.
fn backend_swap_active(bloom_status: &Option<BloomStatus>, backend_in_flight: bool) -> bool {
    backend_in_flight && bloom_status.as_ref().map(|b| b.complete).unwrap_or(false)
}

/// Badge text for the backend when bloom has already completed.
fn backend_badge_label(bloom_status: &Option<BloomStatus>) -> &'static str {
    if bloom_status.as_ref().map(|b| b.complete).unwrap_or(false) {
        "Backend finalizing"
    } else {
        "Backend rendering"
    }
}

/// Error surfaces only when idle with no rendered URL so the inline message is actionable.
fn should_show_error(loading: bool, last_object_url: &Option<String>, error_message: &Option<String>) -> bool {
    error_message.is_some() && !loading && last_object_url.is_none()
}

/// Prefix string used to keep status text concise while reflecting loading state and bloom progress.
fn status_prefix(loading: bool, bloom_status: &Option<BloomStatus>, has_url: bool) -> &'static str {
    if loading {
        match bloom_status.as_ref() {
            Some(status) if status.complete => "Finalizing — ",
            Some(_) => "Blooming — ",
            None => "Rendering — ",
        }
    } else if has_url {
        "Ready — "
    } else {
        ""
    }
}

#[derive(Properties, PartialEq, Clone)]
pub struct RenderExportClusterProps {
    pub loading: bool,
    pub last_object_url: Option<String>,
    pub error_message: Option<String>,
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
    let prefix = status_prefix(props.loading, &props.bloom_status, props.last_object_url.is_some());
    let status_line = format!("{}{}", prefix, status_core);

    let mode_badge = mode_badge_label(props.render_mode);
    let mode_toggle_label = mode_toggle_label(props.render_mode);

    let backend_swap = backend_swap_active(&props.bloom_status, props.backend_in_flight);

    // Inline badges for bloom progress and backend swap status.
    let bloom_badge = props.bloom_status.as_ref().map(|status| {
        let pass_num = status.pass.unwrap_or(0).saturating_add(1);
        let label = if status.complete { "Bloom complete".to_string() } else { format!("Bloom pass {}/7", pass_num) };
        html! { <span class="layer-pill" data-testid="bloom-badge">{ label }</span> }
    });
    let backend_badge = if props.backend_in_flight {
        let label = backend_badge_label(&props.bloom_status);
        Some(html! { <span class="layer-pill layer-pill--ghost" data-testid="backend-badge">{ label }</span> })
    } else {
        None
    };
    let backend_swap_badge =
        if backend_swap { Some(html! { <span class="layer-pill layer-pill--ghost" data-testid="backend-swap">{"Backend swap"}</span> }) } else { None };
    let show_badges = bloom_badge.is_some() || backend_badge.is_some() || backend_swap_badge.is_some();
    let bloom_badge_node = bloom_badge.unwrap_or_else(|| html! {});
    let backend_badge_node = backend_badge.unwrap_or_else(|| html! {});
    let backend_swap_badge_node = backend_swap_badge.unwrap_or_else(|| html! {});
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
            { if let Some(msg) = props.error_message.as_ref().filter(|_| should_show_error(props.loading, &props.last_object_url, &props.error_message)) {
                html! {
                    <div class="hint text-error" data-testid="render-error" role="alert" aria-live="polite">{ msg.clone() }</div>
                }
            } else { html! {} } }
            { if show_badges {
                html! {
                    <div class="row gap-2 items-center" data-testid="render-status-badges" aria-live="polite" role="status">
                        { bloom_badge_node.clone() }
                        { backend_badge_node.clone() }
                        { backend_swap_badge_node.clone() }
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

    #[test]
    fn backend_swap_only_when_bloom_complete_and_backend_in_flight() {
        let bloom_incomplete = Some(BloomStatus { req_id: 1, pass: Some(2), complete: false });
        let bloom_complete = Some(BloomStatus { req_id: 1, pass: Some(6), complete: true });
        assert!(!backend_swap_active(&None, true));
        assert!(!backend_swap_active(&bloom_incomplete, true));
        assert!(backend_swap_active(&bloom_complete, true));
        assert!(!backend_swap_active(&bloom_complete, false));
    }

    #[test]
    fn backend_badge_label_reflects_completion() {
        let bloom_incomplete = Some(BloomStatus { req_id: 1, pass: Some(2), complete: false });
        let bloom_complete = Some(BloomStatus { req_id: 1, pass: Some(6), complete: true });
        assert_eq!(backend_badge_label(&None), "Backend rendering");
        assert_eq!(backend_badge_label(&bloom_incomplete), "Backend rendering");
        assert_eq!(backend_badge_label(&bloom_complete), "Backend finalizing");
    }

    #[test]
    fn error_shown_only_when_present_and_not_loading_and_no_url() {
        let err = Some("boom".to_string());
        assert!(should_show_error(false, &None, &err));
        assert!(!should_show_error(true, &None, &err));
        assert!(!should_show_error(false, &Some("url".into()), &err));
        assert!(!should_show_error(false, &None, &None));
    }

    #[test]
    fn status_prefix_reflects_loading_and_completion() {
        let bloom_incomplete = Some(BloomStatus { req_id: 1, pass: Some(2), complete: false });
        let bloom_complete = Some(BloomStatus { req_id: 1, pass: Some(6), complete: true });
        assert_eq!(status_prefix(true, &None, false), "Rendering — ");
        assert_eq!(status_prefix(true, &bloom_incomplete, false), "Blooming — ");
        assert_eq!(status_prefix(true, &bloom_complete, false), "Finalizing — ");
        assert_eq!(status_prefix(false, &bloom_incomplete, true), "Ready — ");
        assert_eq!(status_prefix(false, &bloom_incomplete, false), "");
    }
}
