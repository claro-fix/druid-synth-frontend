use yew::prelude::*;
use crate::components::growth_updater::SetPair;

#[derive(Properties, PartialEq, Clone)]
pub struct PfSynthControlsPanelProps {
    pub preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
    pub render_trigger: Callback<crate::render_dispatcher::RenderRequest>,
    pub set_pair: SetPair,
    pub scale_px_state: UseStateHandle<u32>,
    pub width_px_state: UseStateHandle<u32>,
    pub height_px_state: UseStateHandle<u32>,
    pub r_scale_px: UseStateHandle<f64>,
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
    // create per-panel step state so Steps controls can live outside the square interiors
    let evolution_steps = use_state(|| 4usize);
    let yarn_steps = use_state(|| 4usize);

    // Hooks for C intensity panel callback
    let toast_api = use_context::<crate::components::toast::ToastApi>();
    let canvas_store = crate::components::canvas_store::use_canvas_store();

    let on_evolution_steps_change = {
        let evolution_steps = evolution_steps.clone();
        Callback::from(move |v: usize| evolution_steps.set(v))
    };
    let on_yarn_steps_change = {
        let yarn_steps = yarn_steps.clone();
        Callback::from(move |v: usize| yarn_steps.set(v))
    };

    html! {
        <>
            <div class="rail-section" aria-label="Sizing" role="region">
                <crate::components::sizing_panel::SizingPanel
                    r_scale_px={props.r_scale_px.clone()}
                    c_state={props.c_state.clone()}
                    render_trigger={props.render_trigger.clone()}
                />
            </div>

            <div class="rail-section" aria-label="Source Channel Editor" data-testid="source-channel-editor" role="region">
                <crate::components::activations_grid::ActivationsGrid
                    resolution={props.grid_resolution.clone()}
                    activations={props.activations.clone()}
                    activations_edit={props.activations_edit.clone()}
                    muted={props.muted.clone()}
                    on_change={props.on_grid_change.clone()}
                />
            </div>

            <div class="rail-section" aria-label="C Intensity" data-testid="panel-sizing-c-section" role="region">
                <div class="panel panel--compact sizing-panel-c" data-testid="panel-sizing-c-panel" role="region" aria-label="C Intensity" style="margin-top:var(--pfse-spacing-2);">
                    <div class="yarn-row">
                        <label for="p-c" class="yarn-label" data-testid="panel-sizing-c">{"C"}</label>
                        <div class="yarn-slider" style="flex:1;" data-testid="p-c">
                            <crate::components::discrete_number_slider::DiscreteNumberSlider
                                id={Some("p-c".to_string())}
                                name={Some("p-c".to_string())}
                                aria_label={Some("Intensity C".to_string())}
                                value={*props.c_state as f64}
                                min={crate::validation::C_MIN as f64}
                                max={crate::validation::C_MAX as f64}
                                d_step={(crate::validation::C_MAX - crate::validation::C_MIN) as usize}
                                show_ratio={false}
                                show_fraction_value={false}
                                show_value_meta={false}
                                on_commit={{
                                    let c_state = props.c_state.clone();
                                    let canvas_store = canvas_store.clone();
                                    let toast_api = toast_api.clone();
                                    Callback::from(move |val: f64| {
                                        let c_candidate = val.round() as u32;
                                        if c_candidate == *c_state {
                                            return;
                                        }
                                        match crate::validation::validate_c(c_candidate) {
                                            Ok(c_ok) => {
                                                c_state.set(c_ok);
                                                if let Some(store) = canvas_store.as_ref() {
                                                    let mut doc = (*store.doc).clone();
                                                    let mut changed = false;
                                                    for entry in doc.entries.iter_mut() {
                                                        if entry.args.c != c_ok {
                                                            entry.args.c = c_ok;
                                                            changed = true;
                                                        }
                                                    }
                                                    if changed {
                                                        store.doc.set(doc);
                                                    }
                                                }
                                            }
                                            Err(msg) => {
                                                if let Some(api) = toast_api.as_ref() {
                                                    api.add.emit(crate::components::toast::ToastRequest {
                                                        message: msg.into(),
                                                        action_label: None,
                                                        on_action: None,
                                                        kind: Some(crate::components::toast::ToastKind::Error),
                                                        duration_ms: Some(2500),
                                                    });
                                                }
                                            }
                                        }
                                    })
                                }}
                                d_step_options={vec![]}
                            />
                        </div>
                        <div data-testid="panel-sizing-c-value" class="yarn-value">{ format!("{}", *props.c_state) }</div>
                    </div>
                </div>
            </div>

            <div class="rail-section" aria-label="Evolution & Yarn" data-testid="panel-evolution-yarn-host" role="region">
                <div class="panels-header" style="display:flex; gap:12px;">
                    <div style="flex:1; display:flex; align-items:center; justify-content:space-between;">
                        <div class="caption">{"Evolution"}</div>
                        <label class="caption text-dim">{"Steps"}
                            <select class="select" value={format!("{}", *evolution_steps)} onchange={
                                let cb = on_evolution_steps_change.clone();
                                Callback::from(move |e: Event| {
                                    if let Some(sel) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                                        if let Ok(v) = sel.value().parse::<usize>() { cb.emit(v); }
                                    }
                                })
                            }>
                                { for vec![1usize,2,3,4,5,27,625].iter().map(|n| {
                                    let n_str = format!("{}", n);
                                    let is_selected = *n == *evolution_steps;
                                    html! { <option value={n_str.clone()} selected={is_selected}>{ n_str }</option> }
                                }) }
                            </select>
                        </label>
                    </div>
                    <div style="flex:1; display:flex; align-items:center; justify-content:space-between;">
                        <div class="caption">{"Yarn"}</div>
                        <label class="caption text-dim">{"Steps"}
                            <select class="select" value={format!("{}", *yarn_steps)} onchange={
                                let cb = on_yarn_steps_change.clone();
                                Callback::from(move |e: Event| {
                                    if let Some(sel) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                                        if let Ok(v) = sel.value().parse::<usize>() { cb.emit(v); }
                                    }
                                })
                            }>
                                { for vec![1usize,2,3,4,5,27,625].iter().map(|n| {
                                    let n_str = format!("{}", n);
                                    let is_selected = *n == *yarn_steps;
                                    html! { <option value={n_str.clone()} selected={is_selected}>{ n_str }</option> }
                                }) }
                            </select>
                        </label>
                    </div>
                </div>

                <div class="panels-row" style="display:flex; gap:var(--pfse-spacing-3); margin-top:var(--pfse-spacing-2);">
                    <div class="panel--square">
                        <crate::components::evolution_panel::EvolutionPanel preset={props.preset.clone()} set_pair={props.set_pair.clone()} selected_n={evolution_steps.clone()} />
                    </div>
                    <div class="panel--square">
                        <crate::components::yarn_panel::YarnPanel preset={props.preset.clone()} set_pair={props.set_pair.clone()} selected_n={yarn_steps.clone()} />
                    </div>
                </div>
            </div>
        </>
    }
}
