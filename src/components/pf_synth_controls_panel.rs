use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct PfSynthControlsPanelProps {
    pub preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
    pub render_trigger: Callback<crate::render_dispatcher::RenderRequest>,
    pub scale_px_state: UseStateHandle<u32>,
    pub width_px_state: UseStateHandle<u32>,
    pub height_px_state: UseStateHandle<u32>,
    pub checkerboard: UseStateHandle<bool>,
    pub c_state: UseStateHandle<u32>,
    pub grid_resolution: UseStateHandle<u32>,
    pub activations: UseStateHandle<Vec<f32>>,
    pub activations_edit: UseStateHandle<Vec<String>>,
    pub muted: UseStateHandle<Vec<bool>>,
    pub on_grid_change: Callback<()>,
    pub label_handle: UseStateHandle<Option<String>>,
    pub on_label_commit: Callback<Option<String>>,
    pub show_canvas_and_render_size: bool,
    #[prop_or(false)]
    pub embedded: bool,
}

#[function_component(PfSynthControlsPanel)]
pub fn pf_synth_controls_panel(props: &PfSynthControlsPanelProps) -> Html {
    html! {
            <div class="rail-section" aria-label="Source Channel Editor" data-testid="source-channel-editor" role="region">
                <crate::components::activations_grid::ActivationsGrid
                    resolution={props.grid_resolution.clone()}
                    activations={props.activations.clone()}
                    activations_edit={props.activations_edit.clone()}
                    muted={props.muted.clone()}
                    on_change={props.on_grid_change.clone()}
                />
            </div>
    }
}
