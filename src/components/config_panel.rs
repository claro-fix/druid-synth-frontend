use yew::{function_component, html, Html};
use yew::prelude::*;

fn compose_filename(label: Option<&str>, size: u32) -> String {
    // TODO Task 51: domain tags integration
    match label {
        Some(s) if !s.trim().is_empty() => format!("{}_{}x{}.png", s.trim(), size, size),
        _ => format!("untitled_{}x{}.png", size, size),
    }
}

#[derive(Properties, PartialEq, Clone)]
pub struct ConfigPanelProps {
    pub size_px_state: UseStateHandle<u32>,
    pub label_handle: UseStateHandle<Option<String>>,
}

/// ConfigPanel: policy selector and filename preview.
#[function_component(ConfigPanel)]
pub fn config_panel(props: &ConfigPanelProps) -> Html {
    let label_opt = (*props.label_handle).clone();
    let size_px = *props.size_px_state;
    let preview = compose_filename(label_opt.as_deref(), size_px);
    html! {
        <div class="pfse-panel stack-12" data-testid="panel-config" aria-label="Config Panel" role="region">
            <h3 class="h6 m-0">{"Config"}</h3>
            <div class="mb-2" data-testid="policy-mode-select">
                <crate::components::render_policy_control::RenderPolicyControl />
            </div>
            <div class="row items-center" role="status" aria-label="Filename preview" data-testid="filename-preview">
                <span class="truncate" title={preview.clone()}>{ preview }</span>
            </div>
        </div>
    }
}
