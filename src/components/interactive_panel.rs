use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct InteractivePanelProps {
    pub preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
    pub render_trigger: Callback<crate::render_orchestrator::RenderTrigger>,
    pub scale_px_state: UseStateHandle<u32>,
    pub c_state: UseStateHandle<u32>,
    pub baseline_present: bool,
    pub on_save_baseline: Callback<()>,
    pub on_reset_baseline: Callback<()>,
    pub grid_resolution: UseStateHandle<u32>,
    pub activations: UseStateHandle<Vec<f32>>,
    pub activations_edit: UseStateHandle<Vec<String>>,
    pub muted: UseStateHandle<Vec<bool>>,
    pub on_grid_change: Callback<()>,
    #[prop_or_default]
    pub acts_reset_token: Option<u64>,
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
                    on_save_baseline={props.on_save_baseline.clone()}
                    on_reset_baseline={props.on_reset_baseline.clone()}
                    baseline_present={props.baseline_present}
                />
            </div>
            <div class="mt-2" aria-label="Activations editor">
                <crate::components::activations_grid::ActivationsGrid
                    resolution={props.grid_resolution.clone()}
                    activations={props.activations.clone()}
                    activations_edit={props.activations_edit.clone()}
                    muted={props.muted.clone()}
                    on_change={props.on_grid_change.clone()}
                    reset_token={props.acts_reset_token}
                />
            </div>
            <div class="mt-2">
                <crate::components::label_editor::LabelEditor
                    label_handle={props.label_handle.clone()}
                    on_commit={props.on_label_commit.clone()}
                />
            </div>
            <div class="mt-2">
                <crate::components::size_selector::SizeSelector
                    size_state={props.scale_px_state.clone()}
                    on_change={{
                        let rt = props.render_trigger.clone();
                        Callback::from(move |_: u32| {
                            rt.emit(crate::render_orchestrator::RenderTrigger::SettingsChanged);
                        })
                    }}
                />
            </div>
        </div>
    }
}
