use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct PfSynthControlsPanelProps {
    pub preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
    pub render_trigger: Callback<crate::render_orchestrator::RenderTrigger>,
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
    let content = html! {
        <>
            <div>
                <crate::components::pf_synth_params_panel::PfSynthParamsPanel
                    preset={props.preset.clone()}
                    render_trigger={props.render_trigger.clone()}
                    scale_px={props.scale_px_state.clone()}
                    width_px={props.width_px_state.clone()}
                    height_px={props.height_px_state.clone()}
                    checkerboard={props.checkerboard.clone()}
                    c_value={props.c_state.clone()}
                    show_canvas_and_render_size={props.show_canvas_and_render_size}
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
            <div class="mt-3" aria-label="Theta window section">
                <crate::components::theta_window_section::ThetaWindowSection
                    render_trigger={props.render_trigger.clone()}
                    on_change={Callback::from(|(_mode, _min, _max)| { /* Future: parameters affecting render args if needed */ })}
                />
            </div>
        </>
    };

    if props.embedded {
        html! {
            <section class="stack-12" aria-label="PF Synth Controls">
                <h4 class="h6 m-0">{"PF Synth Args"}</h4>
                { content }
            </section>
        }
    } else {
        html! {
            <div class="rail-card rail-card--stack" data-testid="panel-pf-synth-controls" aria-label="PF Synth Controls Panel" role="region">
                <div class="rail-header">
                    <div class="rail-title">{"PF Synth Controls"}</div>
                </div>
                { content }
            </div>
        }
    }
}
