use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct RenderControlsProps {
    pub loading: bool,
    pub last_object_url: Option<String>,
    pub trigger: Callback<crate::render_dispatcher::RenderRequest>,
    pub args_log: Vec<crate::RenderArgs>,
    /// Current canvas width in pixels
    pub width_px: u32,
    /// Current canvas height in pixels
    pub height_px: u32,
}

/// Human-friendly label for policy
fn policy_label(p: &crate::persistence::RenderTriggerPolicy) -> &'static str {
    use crate::persistence::RenderTriggerPolicy as P;
    match p {
        P::AutoOnChange => "Auto",
        P::AutoDebounced => "Debounced",
        P::AutoImmediate => "Immediate",
        P::Manual => "Manual",
    }
}

/// Format compact EXIF-like status "<width>x<height> px (render <min>) • <policy> • <debounce_ms> ms"
pub fn format_status_line(width_px: u32, height_px: u32, policy: &crate::persistence::RenderTriggerPolicy, debounce_ms: u32) -> String {
    let render_px = width_px.min(height_px);
    format!("{}×{} px (render {}) • {} • {} ms", width_px, height_px, render_px, policy_label(policy), debounce_ms)
}

#[function_component(RenderControls)]
pub fn render_controls(props: &RenderControlsProps) -> Html {
    // Live region announcing newest postbox entry; updates when top entry changes
    let live_text = use_state(|| String::new());
    {
        let live_text = live_text.clone();
        let top = props.args_log.first().cloned();
        let latest_id = props.args_log.first().map(|a| a.req_id).unwrap_or(0);
        use_effect_with(latest_id, move |id| {
            if *id != 0 {
                if let Some(a) = top.as_ref() {
                    let short = &a.hash[..a.hash.len().min(8)];
                    live_text.set(format!(
                        "Render #{} {} ready (size {} scale {} policy {})",
                        a.req_id, short, a.size_px, a.scale_px, a.policy_code
                    ));
                }
            }
            || ()
        });
    }
    let on_render = {
        let trigger = props.trigger.clone();
        Callback::from(move |_e: MouseEvent| {
            trigger.emit(crate::render_dispatcher::RenderRequest::explicit(crate::render_dispatcher::RenderCause::ManualButton));
        })
    };
    let spinner = if props.loading {
        html! { <span class="spinner" aria-live="polite" aria-label="Rendering in progress"></span> }
    } else {
        html! {}
    };
    // Deterministic status line with size/policy/debounce formatting
    let policy = crate::persistence::get_render_trigger_policy();
    let debounce_ms = crate::persistence::get_u32(crate::persistence::keys::RENDER_DEBOUNCE_MS, 400);
    let formatted = format_status_line(props.width_px, props.height_px, &policy, debounce_ms);
    let status_text = if props.last_object_url.is_some() {
        html! { <span class="hint" role="note" aria-live="off">{format!("Ready — {}", formatted)}</span> }
    } else {
        html! { <span class="hint" role="note" aria-live="off">{format!("No render yet — {}", formatted)}</span> }
    };
    // Use prop last_object_url exclusively (wired by parent via orchestrator snapshot)
    let preview_url_opt = props.last_object_url.clone();
    let preview = if let Some(url) = preview_url_opt.as_ref() {
        let alt_txt = if let Some(first) = props.args_log.first() { let short = &first.hash[..first.hash.len().min(8)]; format!("PF Synth render hash={} size={} scale={} policy={}", short, first.size_px, first.scale_px, first.policy_code) } else { "PF Synth render".to_string() }; html! { <img src={url.clone()} alt={alt_txt} class="render-preview" /> }
    } else {
        html! { <div class="render-placeholder">{"No render yet — choose a size and click Render Now"}</div> }
    };
    let args_entries = props.args_log.iter().map(|a| {
            let short = &a.hash[..a.hash.len().min(8)];
            html! {
                <div tabindex="0" class="args-entry">
                    {format!("#{} {} size={} scale={} E({:.3},{:.3}) Y({:.3},{:.3}) policy={}{}", a.req_id, short, a.size_px, a.scale_px, a.evol_alpha, a.evol_beta, a.yarn_alpha, a.yarn_beta, a.policy_code, if a.include_label { " label" } else { "" })}
                </div>
            }
        });
    let postbox_tail = if props.args_log.is_empty() {
        html! { <div class="args-empty">{"No render arguments logged yet"}</div> }
    } else {
        html! {}
    };
    html! {
        <div class="panel column" role="group" aria-label="Render Controls">
            <div class="toolbar">
                <button id="render-now" class="btn" aria-label="Render Now" onclick={on_render} disabled={props.loading}>{ if props.loading { "Rendering..." } else { "Render Now" } }</button>
                { spinner }
                { status_text }
            </div>
            { preview }
            <div id="postbox-live" aria-live="off" class="sr-only">{ (*live_text).clone() }</div>
            <div class="postbox" role="log" aria-label="Recent render arguments">
                { for args_entries }
                { postbox_tail }
            </div>
        </div>
    }
}
// RenderControls component with spinner and postbox

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_line_formatting() {
        use crate::persistence::RenderTriggerPolicy as P;
        assert_eq!(format_status_line(1400, 1400, &P::AutoDebounced, 400), "1400×1400 px (render 1400) • Debounced • 400 ms");
        assert_eq!(format_status_line(1920, 1080, &P::Manual, 500), "1920×1080 px (render 1080) • Manual • 500 ms");
        assert_eq!(format_status_line(1024, 1024, &P::AutoImmediate, 150), "1024×1024 px (render 1024) • Immediate • 150 ms");
    }
}
