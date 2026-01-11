use yew::{function_component, html, Html};
use yew::prelude::*;

fn compose_filename(label: Option<&str>, width: u32, height: u32) -> String {
    // TODO Task 51: domain tags integration
    match label {
        Some(s) if !s.trim().is_empty() => format!("{}_{}x{}.png", s.trim(), width, height),
        _ => format!("untitled_{}x{}.png", width, height),
    }
}

#[derive(Properties, PartialEq, Clone)]
pub struct ConfigPanelProps {
    pub width_px_state: UseStateHandle<u32>,
    pub height_px_state: UseStateHandle<u32>,
    pub label_handle: UseStateHandle<Option<String>>,
}

/// ConfigPanel: policy selector and filename preview.
#[function_component(ConfigPanel)]
pub fn config_panel(props: &ConfigPanelProps) -> Html {
    let label_opt = (*props.label_handle).clone();
    let width_px = *props.width_px_state;
    let height_px = *props.height_px_state;
    let preview = compose_filename(label_opt.as_deref(), width_px, height_px);
    html! {
        <div class="rail-card rail-card--stack" data-testid="panel-config" aria-label="Config Panel" role="region">
            <div class="rail-header">
                <div class="rail-title">{"Config"}</div>
            </div>
            <div class="mb-2" data-testid="policy-mode-select">
                <crate::components::render_policy_control::RenderPolicyControl />
            </div>
            <div class="row items-center" role="status" aria-label="Filename preview" data-testid="filename-preview">
                <span class="truncate" title={preview.clone()}>{ preview }</span>
            </div>
        </div>
    }
}
