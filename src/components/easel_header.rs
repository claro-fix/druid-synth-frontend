use yew::prelude::*;
use wasm_bindgen::JsCast;
use crate::persistence::{get_render_trigger_policy, RenderTriggerPolicy};

fn sanitize_label(input: &str) -> String {
    // Trim
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return "Untitled".to_string();
    }
    // Collapse spaces
    let mut collapsed = String::with_capacity(trimmed.len());
    let mut prev_space = false;
    for ch in trimmed.chars() {
        if ch.is_whitespace() {
            if !prev_space {
                collapsed.push(' ');
            }
            prev_space = true;
            continue;
        }
        prev_space = false;
        // Remove control characters
        if ch.is_control() {
            continue;
        }
        // Whitelist
        if ch.is_alphanumeric() || matches!(ch, ' ' | '_' | '-' | '(' | ')' | '.' | '+' | '&') {
            collapsed.push(ch);
        } else {
            collapsed.push('_');
        }
        if collapsed.len() >= 64 {
            break;
        }
    }
    let out = collapsed.trim();
    if out.is_empty() {
        "Untitled".to_string()
    } else {
        out.to_string()
    }
}

#[derive(Properties, PartialEq)]
pub struct EaselHeaderProps {
    pub preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
    pub render_trigger: Callback<crate::render_orchestrator::RenderTrigger>,
}

#[function_component(EaselHeader)]
pub fn easel_header(props: &EaselHeaderProps) -> Html {
    let preset = props.preset.clone();
    let render_trigger = props.render_trigger.clone();
    let original_label = preset.label.clone();
    let edit_value = use_state(|| original_label.clone().unwrap_or_else(|| "Untitled".into()));
    let sanitized_preview = {
        let edit_value = edit_value.clone();
        use_memo(edit_value.clone(), move |_| sanitize_label(&edit_value))
    };
    let dirty = (*sanitized_preview) != original_label.clone().unwrap_or_else(|| "Untitled".into());

    let on_input = {
        let edit_value = edit_value.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(t) = e.target() {
                if let Ok(inp) = t.dyn_into::<web_sys::HtmlInputElement>() {
                    edit_value.set(inp.value());
                }
            }
        })
    };

    let on_save = {
        let preset = preset.clone();
        let edit_value = edit_value.clone();
        let render_trigger = render_trigger.clone();
        Callback::from(move |_| {
            let mut p = (*preset).clone();
            let sanitized = sanitize_label(&edit_value);
            p.label = Some(sanitized);
            preset.set(p);
            // Trigger render respecting policy
            let policy = get_render_trigger_policy();
            match policy {
                RenderTriggerPolicy::Manual => {
                    // Manual still should allow explicit request
                    render_trigger.emit(crate::render_orchestrator::RenderTrigger::ExplicitUserRequest);
                }
                _ => {
                    render_trigger.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
                }
            }
        })
    };

    let on_discard = {
        let edit_value = edit_value.clone();
        Callback::from(move |_| {
            edit_value.set(original_label.clone().unwrap_or_else(|| "Untitled".into()));
        })
    };

    html! {
        <div class="easel-header" style="display:flex; align-items:center; gap:12px;">
            <div style="display:flex; flex-direction:column;">
                <label for="preset-label" style="font-size:12px;">{"Label"}</label>
                <input id="preset-label" type="text" value={(*edit_value).clone()} oninput={on_input} style="min-width:220px;" aria-label="Preset label" />
            </div>
            <div style="font-size:11px; color:#888; max-width:240px;" aria-live="polite">{format!("Sanitized: {}", (*sanitized_preview))}</div>
            <button class="btn" onclick={on_save.clone()} disabled={!dirty}>{"Save"}</button>
            <button class="btn" onclick={on_discard} disabled={!dirty}>{"Discard"}</button>
        </div>
    }
}

// Export sanitize for testing
pub fn sanitize_label_public(s: &str) -> String {
    sanitize_label(s)
}
