use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct InteractivePanelProps {
    pub preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
    pub render_trigger: Callback<crate::render_orchestrator::RenderTrigger>,
    pub scale_px_state: UseStateHandle<u32>,
    pub c_state: UseStateHandle<u32>,
    pub grid_resolution: UseStateHandle<u32>,
    pub activations: UseStateHandle<Vec<f32>>,
    pub activations_edit: UseStateHandle<Vec<String>>,
    pub muted: UseStateHandle<Vec<bool>>,
    pub on_grid_change: Callback<()>,
    pub label_handle: UseStateHandle<Option<String>>,
    pub on_label_commit: Callback<Option<String>>,
}

#[function_component(InteractivePanel)]
pub fn interactive_panel(props: &InteractivePanelProps) -> Html {
    html! {
        <div class="pfse-panel stack-12" data-testid="panel-interactive" aria-label="Interactive Panel" role="region">
            <h3 class="h6 m-0">{"Interactive"}</h3>
            <div>
                <crate::components::pf_synth_params_panel::PfSynthParamsPanel
                    preset={props.preset.clone()}
                    render_trigger={props.render_trigger.clone()}
                    scale_px={props.scale_px_state.clone()}
                    c_value={props.c_state.clone()}
                />
            </div>
            <div class="mt-2" aria-label="Activations editor">
                <crate::components::activations_grid::ActivationsGrid
                    resolution={props.grid_resolution.clone()}
                    activations={props.activations.clone()}
                    activations_edit={props.activations_edit.clone()}
                    muted={props.muted.clone()}
                    on_change={props.on_grid_change.clone()}
                />
            </div>
            <div class="mt-2">
                // Label editor relocated to Info page (Task 54 Phase 3). Placeholder hint.
                <p class="text-subtle" aria-label="Label edit hint">{"Label editing moved to Info tab."}</p>
            </div>
            <div class="mt-2"></div>
        </div>
    }
}
