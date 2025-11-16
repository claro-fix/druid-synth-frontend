use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct RenderControlsProps {
    pub loading: bool,
    pub last_object_url: Option<String>,
    pub trigger: Callback<crate::render_orchestrator::RenderTrigger>,
    pub args_log: Vec<crate::RenderArgs>,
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
            trigger.emit(crate::render_orchestrator::RenderTrigger::ExplicitUserRequest);
        })
    };
    let spinner = if props.loading {
        html! { <span class="spinner" aria-live="polite" aria-label="Rendering in progress"></span> }
    } else {
        html! {}
    };
    let status_text = if props.last_object_url.is_some() {
        html! { <span class="hint" aria-live="polite">{"Last render ready"}</span> }
    } else {
        html! { <span class="hint">{"No render yet"}</span> }
    };
    let preview = if let Some(url) = props.last_object_url.as_ref() {
        let alt_txt = if let Some(first) = props.args_log.first() { let short = &first.hash[..first.hash.len().min(8)]; format!("PF Synth render hash={} size={} scale={} policy={}", short, first.size_px, first.scale_px, first.policy_code) } else { "PF Synth render".to_string() }; html! { <img src={url.clone()} alt={alt_txt} class="render-preview" /> }
    } else {
        html! { <div class="render-placeholder">{"Render output placeholder"}</div> }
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
            <div id="postbox-live" aria-live="polite" class="sr-only">{ (*live_text).clone() }</div>
            <div class="postbox" role="log" aria-label="Recent render arguments">
                { for args_entries }
                { postbox_tail }
            </div>
        </div>
    }
}
// RenderControls component with spinner and postbox
