use yew::prelude::*;
use crate::components::render_status_util::format_status_line;

/// Error surfaces only when idle with no rendered URL so the inline message is actionable.
fn should_show_error(loading: bool, last_object_url: &Option<String>, error_message: &Option<String>) -> bool {
    error_message.is_some() && !loading && last_object_url.is_none()
}

/// Prefix string used to keep status text concise while reflecting loading state.
fn status_prefix(loading: bool, has_url: bool) -> &'static str {
    if loading {
        "Rendering — "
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
    pub can_manual_render: bool,
    pub on_render_now: Callback<crate::render_dispatcher::RenderRequest>,
    pub on_download_png: Callback<web_sys::MouseEvent>,
    pub on_download_json: Callback<web_sys::MouseEvent>,
}

#[function_component(RenderExportCluster)]
pub fn render_export_cluster(props: &RenderExportClusterProps) -> Html {
    // Toast API for request/success feedback
    let toast_api = use_context::<crate::components::toast::ToastApi>();
    let request_toast_id = use_state(|| None::<u64>);
    let policy = crate::persistence::get_render_trigger_policy();
    let debounce_ms = crate::persistence::get_u32(crate::persistence::keys::RENDER_DEBOUNCE_MS, 400);
    let render_px = props.width_px.min(props.height_px);
    let status_core = format_status_line(props.width_px, props.height_px, render_px, &policy, debounce_ms);
    let prefix = status_prefix(props.loading, props.last_object_url.is_some());
    let status_line = format!("{}{}", prefix, status_core);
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
                        // api.add.emit(crate::components::toast::ToastRequest {
                        //     message: "Render complete".into(),
                        //     action_label: None,
                        //     on_action: None,
                        //     kind: Some(crate::components::toast::ToastKind::Success),
                        //     duration_ms: Some(1400),
                        // });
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
            let _ = e; // event unused; kept for future extension
            on_render_now.emit(crate::render_dispatcher::RenderRequest::explicit(crate::render_dispatcher::RenderCause::ManualButton));
        })
    };

    html! {
        <div class="render-export-cluster stack-8" data-testid="render-export-cluster" aria-label="Render & Export" role="group">
            <div class="row gap-2 items-center">
                { if props.can_manual_render {
                    html! {
                        <>
                            <button class="btn" data-testid="render-now" aria-label="Render Now (Ctrl/Cmd+Enter)" title="Shortcut: Ctrl/Cmd+Enter" onclick={on_render_click.clone()} disabled={props.loading}>{ if props.loading {"Rendering..."} else {"Render"} }</button>
                            <span class="hint" aria-hidden="true">{"Ctrl/Cmd+Enter"}</span>
                        </>
                    }
                } else { html! {} } }
                <span class="status-line hint" data-testid="status-line" role="status" aria-live="polite">{ status_line }</span>
            </div>
            { if let Some(msg) = props.error_message.as_ref().filter(|_| should_show_error(props.loading, &props.last_object_url, &props.error_message)) {
                html! {
                    <div class="hint text-error" data-testid="render-error" role="alert" aria-live="polite">{ msg.clone() }</div>
                }
            } else { html! {} } }
            <div class="row gap-2 items-center">
                <button class="btn btn-primary" data-testid="download-png" aria-label="Download PNG" onclick={props.on_download_png.clone()} disabled={props.loading || props.last_object_url.is_none()}> {"Download PNG"} </button>
                <button class="btn" data-testid="download-json" aria-label="Download JSON" onclick={props.on_download_json.clone()} disabled={props.loading}> {"Download JSON"} </button>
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
        assert_eq!(format_status_line(1400, 1400, 1400, &P::AutoDebounced, 400), "1400×1400 px (render 1400) • Debounced • 400 ms");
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
        assert_eq!(status_prefix(true, false), "Rendering — ");
        assert_eq!(status_prefix(false, true), "Ready — ");
        assert_eq!(status_prefix(false, false), "");
    }
}
