use yew::prelude::*;
use web_sys::HtmlInputElement;

use crate::components::discrete_number_slider::{quantize_value, DiscreteNumberSlider};
use crate::components::growth_updater::SetPair;

#[derive(Properties, PartialEq, Clone)]
pub struct EvolutionPanelProps {
    pub preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
    pub set_pair: SetPair,
    pub selected_n: UseStateHandle<usize>,
}

#[function_component(EvolutionPanel)]
pub fn evolution_panel(props: &EvolutionPanelProps) -> Html {
    let p = (*props.preset).clone();

    // Display formatter: prefer rational idx/denom when value lies on the current grid; otherwise fall back to decimal.
    let format_display = |value: f64, steps: usize| {
        if steps <= 1 {
            return format!("{:.3}", value);
        }
        let (idx, q) = quantize_value(value, 0.0, 1.0, steps);
        if (value - q).abs() <= 1e-6 {
            format!("{}/{}", idx, steps)
        } else {
            format!("{:.3}", value)
        }
    };

    // Step options for the slider UI; actual selected value is coming from the parent.
    let step_options: Vec<usize> = vec![1usize, 2, 3, 4, 5, 27, 625];
    let selected_n = props.selected_n.clone();

    // Local display state formatted to 3 decimals; kept in sync with preset.
    let display_a = use_state(|| format_display(p.evolution.alpha as f64, *selected_n));
    let display_b = use_state(|| format_display(p.evolution.beta as f64, *selected_n));
    {
        let display_a = display_a.clone();
        let display_b = display_b.clone();
        let preset = props.preset.clone();
        let selected_n = selected_n.clone();
        use_effect_with(((*preset).clone(), *selected_n), move |(pr, steps)| {
            display_a.set(format_display(pr.evolution.alpha as f64, *steps));
            display_b.set(format_display(pr.evolution.beta as f64, *steps));
            || ()
        });
    }

    // oninput bubbling from range: update local display and emit set_pair with quantized value.
    let on_col_input = {
        let display_a = display_a.clone();
        let display_b = display_b.clone();
        let set_pair = props.set_pair.clone();
        let selected_n = selected_n.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                let id = el.id();
                let raw = el.value_as_number() as f64;
                let d_step = *selected_n; // evolution range [0,1], direct mapping
                let (_idx, q) = quantize_value(raw, 0.0, 1.0, d_step);
                if id == "p-e-a" {
                    display_a.set(format_display(q, d_step));
                    set_pair.emit(("evolution", Some(q as f32), None));
                } else if id == "p-e-b" {
                    display_b.set(format_display(q, d_step));
                    set_pair.emit(("evolution", None, Some(q as f32)));
                }
            }
        })
    };

    // Commit callbacks from DiscreteNumberSlider (fires on change/blur/Enter)
    let on_commit_a = {
        let set_pair = props.set_pair.clone();
        Callback::from(move |v: f64| set_pair.emit(("evolution", Some(v as f32), None)))
    };
    let on_commit_b = {
        let set_pair = props.set_pair.clone();
        Callback::from(move |v: f64| set_pair.emit(("evolution", None, Some(v as f32))))
    };

    // Precompute the rendered Html for the displayed values so we don't use
    // `let` statements inside the `html!` macro (which is restricted).
    let display_a_str = (*display_a).clone();
    let display_a_node = match display_a_str.split_once('/') {
        Some((n, d)) => html! {
            <div class="ratio-column">
                <div class="ratio-num">{ n.to_string() }</div>
                <div class="ratio-hr" />
                <div class="ratio-den">{ d.to_string() }</div>
            </div>
        },
        None => html! { <div class="ratio-dec">{ display_a_str.clone() }</div> },
    };

    let display_b_str = (*display_b).clone();
    let display_b_node = match display_b_str.split_once('/') {
        Some((n, d)) => html! {
            <div class="ratio-column">
                <div class="ratio-num">{ n.to_string() }</div>
                <div class="ratio-hr" />
                <div class="ratio-den">{ d.to_string() }</div>
            </div>
        },
        None => html! { <div class="ratio-dec">{ display_b_str.clone() }</div> },
    };

    html! {
        <div class="panel panel--compact evolution-panel" data-testid="panel-evolution" role="region" aria-label="Evolution">
            <div class="yarn-container" oninput={on_col_input}>
                <div class="yarn-row">
                    <label for="p-e-a" class="evolution-label" data-testid="panel-evolution-e-a-label">{"α"}</label>
                    <div class="yarn-slider" data-testid="panel-evolution-e-a-slider">
                        <DiscreteNumberSlider
                            id={Some("p-e-a".to_string())}
                            name={Some("evolution_alpha".to_string())}
                            value={p.evolution.alpha as f64}
                            min={0.0}
                            max={1.0}
                            d_step={*selected_n}
                            d_step_options={step_options.clone()}
                            show_ratio={false}
                            on_commit={on_commit_a}
                        />
                    </div>
                    <div data-testid="panel-evolution-e-a-value" class="evolution-value">{ display_a_node }</div>
                </div>

                <div class="yarn-row">
                    <label for="p-e-b" class="evolution-label" data-testid="panel-evolution-e-b-label">{"β"}</label>
                    <div class="yarn-slider" data-testid="panel-evolution-e-b-slider">
                        <DiscreteNumberSlider
                            id={Some("p-e-b".to_string())}
                            name={Some("evolution_beta".to_string())}
                            value={p.evolution.beta as f64}
                            min={0.0}
                            max={1.0}
                            d_step={*selected_n}
                            d_step_options={step_options.clone()}
                            show_ratio={false}
                            on_commit={on_commit_b}
                        />
                    </div>
                    <div data-testid="panel-evolution-e-b-value" class="evolution-value">{ display_b_node }</div>
                </div>
            </div>
        </div>
    }
}
