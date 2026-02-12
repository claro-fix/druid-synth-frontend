use yew::prelude::*;
use crate::components::discrete_number_slider::DiscreteNumberSlider;
use crate::components::discrete_number_slider::quantize_value;
use crate::components::growth_updater::SetPair;
use web_sys::HtmlInputElement;

#[derive(Properties, PartialEq, Clone)]
pub struct YarnPanelProps {
    pub preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
    pub set_pair: SetPair,
    pub selected_n: UseStateHandle<usize>,
}

#[function_component(YarnPanel)]
pub fn yarn_panel(props: &YarnPanelProps) -> Html {
    let p = (*props.preset).clone();

    // Display formatter: prefer rational idx/den when value lies on the current grid; fall back to decimal when off-grid.
    let format_display = |value: f64, steps: usize| {
        let d_step = steps * 2; // yarn spans [0,2] using 2N buckets
        if d_step <= 1 {
            return format!("{:.3}", value);
        }
        let (idx, q) = quantize_value(value, 0.0, 2.0, d_step);
        if (value - q).abs() <= 1e-6 {
            format!("{}/{}", idx, d_step)
        } else {
            format!("{:.3}", value)
        }
    };

    // Step options for the slider UI; the selected value is provided by the parent.
    let step_options: Vec<usize> = vec![1usize, 2, 3, 4, 5, 27, 625];
    let selected_n = props.selected_n.clone();

    // Local display state using rational when on-grid, decimal when off-grid.
    let display_a = use_state(|| format_display(p.yarn.alpha as f64, *selected_n));
    let display_b = use_state(|| format_display(p.yarn.beta as f64, *selected_n));

    // Keep displayed values in sync when preset or steps change.
    {
        let display_a = display_a.clone();
        let display_b = display_b.clone();
        let preset = props.preset.clone();
        let selected_n = selected_n.clone();
        use_effect_with(((*preset).clone(), *selected_n), move |(pr, steps)| {
            display_a.set(format_display(pr.yarn.alpha as f64, *steps));
            display_b.set(format_display(pr.yarn.beta as f64, *steps));
            || ()
        });
    }

    // Input event handler attached to the grid container (bubbles up from inner input)
    let on_col_input = {
        let display_a = display_a.clone();
        let display_b = display_b.clone();
        let set_pair = props.set_pair.clone();
        let selected_n = selected_n.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                let id = el.id();
                let raw = el.value_as_number() as f64;
                // Use the selected quantization: for yarn we use selected_n * 2 steps across [0,2]
                let d_step = (*selected_n) * 2usize;
                let (_idx, q) = quantize_value(raw, 0.0, 2.0, d_step);
                if id == "p-y-a" {
                    display_a.set(format_display(q, *selected_n));
                    set_pair.emit(("yarn", Some(q as f32), None));
                } else if id == "p-y-b" {
                    display_b.set(format_display(q, *selected_n));
                    set_pair.emit(("yarn", None, Some(q as f32)));
                }
            }
        })
    };

    // Commit callbacks (DiscreteNumberSlider emits only on change/blur/Enter)
    let on_commit_a = {
        let set_pair = props.set_pair.clone();
        Callback::from(move |v: f64| {
            set_pair.emit(("yarn", Some(v as f32), None));
        })
    };
    let on_commit_b = {
        let set_pair = props.set_pair.clone();
        Callback::from(move |v: f64| {
            set_pair.emit(("yarn", None, Some(v as f32)));
        })
    };

    // Precompute rendered Html for displayed yarn values (fraction or decimal).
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
        <div class="panel panel--compact yarn-panel" data-testid="panel-yarn" role="region" aria-label="Yarn">
            <div class="yarn-container" oninput={on_col_input}>
                <div class="yarn-row">
                    <label for="p-y-a" class="yarn-label" data-testid="panel-yarn-y-a-label">{"Ω"}</label>
                    <div class="yarn-slider" data-testid="panel-yarn-y-a-slider">
                        <DiscreteNumberSlider
                            id={Some("p-y-a".to_string())}
                            name={Some("yarn_alpha".to_string())}
                            value={p.yarn.alpha as f64}
                            min={0.0}
                            max={2.0}
                            d_step={(*selected_n) * 2}
                            d_step_options={step_options.clone()}
                            show_ratio={false}
                            on_commit={on_commit_a}
                        />
                    </div>
                    <div data-testid="panel-yarn-y-a-value" class="yarn-value">{ display_a_node }</div>
                </div>
                <div class="yarn-row">
                    <label for="p-y-b" class="yarn-label" data-testid="panel-yarn-y-b-label">{"Σ"}</label>
                    <div class="yarn-slider" data-testid="panel-yarn-y-b-slider">
                        <DiscreteNumberSlider
                            id={Some("p-y-b".to_string())}
                            name={Some("yarn_beta".to_string())}
                            value={p.yarn.beta as f64}
                            min={0.0}
                            max={2.0}
                            d_step={(*selected_n) * 2}
                            d_step_options={step_options.clone()}
                            show_ratio={false}
                            on_commit={on_commit_b}
                        />
                    </div>
                    <div data-testid="panel-yarn-y-b-value" class="yarn-value">{ display_b_node }</div>
                </div>
            </div>
        </div>
    }
}
