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
    let on_render = {
        let trigger = props.trigger.clone();
        Callback::from(move |_e: MouseEvent| {
            trigger.emit(crate::render_orchestrator::RenderTrigger::ExplicitUserRequest);
        })
    };
        let spinner = if props.loading {
            html! { <span class="spinner" aria-live="polite" aria-label="Rendering in progress" style="width:16px; height:16px; border:2px solid #666; border-top-color:#fff; border-radius:50%; animation:spin 0.8s linear infinite;"></span> }
        } else { html!{} };
        let status_text = if props.last_object_url.is_some() {
            html!{ <span class="hint" aria-live="polite">{"Last render ready"}</span> }
        } else {
            html!{ <span class="hint">{"No render yet"}</span> }
        };
        let preview = if let Some(url) = props.last_object_url.as_ref() {
            html!{ <img src={url.clone()} alt="PF Synth render" style="max-width:100%; border:1px solid #444;" /> }
        } else {
            html!{ <div style="width:100%; height:160px; display:flex; align-items:center; justify-content:center; background:#111; color:#666; font-size:12px;">{"Render output placeholder"}</div> }
        };
        let args_entries = props.args_log.iter().map(|a| {
            let short = &a.hash[..a.hash.len().min(8)];
            html! {
                <div tabindex="0" class="args-entry" style="padding:4px; border:1px solid #333; background:#181818;">
                    {format!("#{} {} size={} scale={} E({:.3},{:.3}) Y({:.3},{:.3}) policy={}{}", a.req_id, short, a.size_px, a.scale_px, a.evol_alpha, a.evol_beta, a.yarn_alpha, a.yarn_beta, a.policy_code, if a.include_label { " label" } else { "" })}
                </div>
            }
        });
        let postbox_tail = if props.args_log.is_empty() {
            html!{ <div class="args-empty" style="padding:4px; color:#555;">{"No render arguments logged yet"}</div> }
        } else { html!{} };
        html! {
            <div class="panel" role="group" aria-label="Render Controls" style="display:flex; flex-direction:column; gap:8px;">
                <div style="display:flex; gap:8px; align-items:center;">
                    <button id="render-now" class="btn" aria-label="Render Now" onclick={on_render} disabled={props.loading}>{ if props.loading { "Rendering..." } else { "Render Now" } }</button>
                    { spinner }
                    { status_text }
                </div>
                { preview }
                <div class="postbox" role="log" aria-label="Recent render arguments" style="display:flex; flex-direction:column; gap:4px; max-height:240px; overflow:auto; font-size:11px;">
                    { for args_entries }
                    { postbox_tail }
                </div>
            </div>
        }
}
// RenderControls component with spinner and postbox
