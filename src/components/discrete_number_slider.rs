//! Helpers for DiscreteNumberSlider component (quantization + positioning)
//!
//! These are pure functions used by the UI component. Kept minimal and well-tested.

/// Quantize a value into an index and quantized value using `d_step` subdivisions.
///
/// Rules (authoritative):
/// - If `d_step <= 1` or `max == min` -> single bucket: index=0, quantized=min.
/// - `step = (max - min) / d_step`
/// - `raw_index = (value - min) / step`
/// - `index = clamp(round(raw_index), 0, d_step)`
/// - `quantized = min + index * step`
pub fn quantize_value(value: f64, min: f64, max: f64, d_step: usize) -> (usize, f64) {
    if d_step <= 1 || (max - min).abs() <= std::f64::EPSILON {
        return (0usize, min);
    }
    let d_step_f = d_step as f64;
    let step = (max - min) / d_step_f;
    if !step.is_finite() || step == 0.0 {
        return (0usize, min);
    }
    let raw_index = (value - min) / step;
    let mut idx = raw_index.round();
    if !idx.is_finite() {
        idx = 0.0;
    }
    if idx < 0.0 {
        idx = 0.0;
    }
    if idx > d_step_f {
        idx = d_step_f;
    }
    let index = idx as usize;
    let quantized = min + (index as f64) * step;
    (index, quantized)
}

/// Percent position (0.0..100.0) for a given index in 0..=d_step.
pub fn percent_for_index(index: usize, d_step: usize) -> f32 {
    if d_step <= 1 {
        return 0.0_f32;
    }
    let steps = d_step as f32;
    let idx = index as f32;
    ((idx / steps) * 100.0).clamp(0.0, 100.0)
}

use yew::prelude::*;
use web_sys::HtmlInputElement;

/// DiscreteNumberSlider: semantic, commit-only discrete slider using native `input[type=range]`.
///
/// The component displays the nearest selectable position for a canonical `value` and emits
/// `on_commit(quantized_value)` only when the user commits (change/blur/Enter).
#[derive(Properties, Clone, PartialEq)]
pub struct DiscreteNumberSliderProps {
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub d_step: usize,
    #[prop_or_default]
    pub d_step_options: Vec<usize>,
    #[prop_or(true)]
    pub show_ratio: bool,
    #[prop_or(true)]
    pub show_fraction_value: bool,
    #[prop_or(true)]
    pub show_value_meta: bool,
    #[prop_or(false)]
    pub disabled: bool,
    /// Optional ARIA label when the visible label is not present in the DOM.
    #[prop_or_default]
    pub aria_label: Option<String>,
    /// Optional `name` so the value is serialized when placed inside a `<form>`.
    #[prop_or_default]
    pub name: Option<String>,
    /// Optional `id` to link with `<label for="...">` or `<output for="...">`.
    #[prop_or_default]
    pub id: Option<String>,
    // Note: aria_orientation removed — sliders are now horizontal by design.
    pub on_commit: Callback<f64>,
}

#[function_component(DiscreteNumberSlider)]
pub fn discrete_number_slider(props: &DiscreteNumberSliderProps) -> Html {
    let props = props.clone();

    // initial visual index and quantized value derived from canonical value
    let (initial_idx, initial_q) = quantize_value(props.value, props.min, props.max, props.d_step);
    let visual_index = use_state(|| initial_idx);
    let display_value = use_state(|| initial_q);

    // Keep visual state in sync when canonical value or steps change
    {
        let visual_index = visual_index.clone();
        let display_value = display_value.clone();
        let v = props.value;
        let min = props.min;
        let max = props.max;
        let d_step = props.d_step;
        use_effect_with((v, min, max, d_step), move |(v, min, max, d_step)| {
            let (idx, q) = quantize_value(*v, *min, *max, *d_step);
            visual_index.set(idx);
            display_value.set(q);
            || ()
        });
    }

    // Compute HTML range step; ensure non-zero
    let step_val = if props.d_step <= 1 {
        // Single bucket - use full range as step
        (props.max - props.min).max(1.0)
    } else {
        let s = (props.max - props.min) / (props.d_step as f64);
        if s <= 0.0 || !s.is_finite() {
            1.0
        } else {
            s
        }
    };

    let min_attr = format!("{}", props.min);
    let max_attr = format!("{}", props.max);
    let step_attr = format!("{}", step_val);
    let value_attr = format!("{}", *display_value);

    // Single-bucket commit once on mount
    {
        let props = props.clone();
        use_effect_with(props.d_step, move |d| {
            if *d <= 1 {
                props.on_commit.emit(props.min);
            }
            || ()
        });
    }

    // oninput: update local visual/display state but don't commit
    let oninput = {
        let visual_index = visual_index.clone();
        let display_value = display_value.clone();
        let props = props.clone();
        Callback::from(move |e: web_sys::InputEvent| {
            if let Some(input) = e.target_dyn_into::<HtmlInputElement>() {
                let raw = input.value_as_number() as f64;
                let (idx, q) = quantize_value(raw, props.min, props.max, props.d_step);
                visual_index.set(idx);
                display_value.set(q);
            }
        })
    };

    // onchange: user commit (mouse release / value change)
    let onchange = {
        let props = props.clone();
        let display_value = display_value.clone();
        let visual_index = visual_index.clone();
        Callback::from(move |e: web_sys::Event| {
            if let Some(input) = e.target_dyn_into::<HtmlInputElement>() {
                let raw = input.value_as_number() as f64;
                let (idx, q) = quantize_value(raw, props.min, props.max, props.d_step);
                visual_index.set(idx);
                display_value.set(q);
                props.on_commit.emit(q);
            }
        })
    };

    // blur: commit
    let onblur = {
        let props = props.clone();
        let display_value = display_value.clone();
        let visual_index = visual_index.clone();
        Callback::from(move |e: web_sys::FocusEvent| {
            if let Some(input) = e.target_dyn_into::<HtmlInputElement>() {
                let raw = input.value_as_number() as f64;
                let (idx, q) = quantize_value(raw, props.min, props.max, props.d_step);
                visual_index.set(idx);
                display_value.set(q);
                props.on_commit.emit(q);
            }
        })
    };

    // Enter: commit immediately
    let onkeydown = {
        let props = props.clone();
        let display_value = display_value.clone();
        Callback::from(move |e: web_sys::KeyboardEvent| {
            if e.key() == "Enter" {
                props.on_commit.emit(*display_value);
                e.prevent_default();
            }
        })
    };

    // Compute rational expression numerator/denominator when possible.
    let idx = *visual_index as usize;
    let mut rational_text = None::<String>;
    // denom_f = d_step / (max - min) -> should be integer (N) for evolutionary and yarn cases
    let denom_f = if (props.max - props.min).abs() > 0.0 { (props.d_step as f64) / (props.max - props.min) } else { 0.0 };
    if denom_f.is_finite() && denom_f > 0.0 {
        let denom_rounded = denom_f.round();
        if (denom_f - denom_rounded).abs() < 1e-9 {
            let denom = denom_rounded as usize;
            // numerator is the visual index (do not reduce)
            rational_text = Some(format!("{}/{}", idx, denom));
        }
    }
    // fallback: try brute-force search for small denominators up to props.d_step
    if rational_text.is_none() {
        let mut found = None::<(usize, usize)>;
        let eps = 1e-9;
        for d in 1..=props.d_step.max(1) {
            let n = (*display_value * (d as f64)).round();
            if (n - (*display_value * (d as f64))).abs() < eps {
                found = Some((n as usize, d));
                break;
            }
        }
        if let Some((n, d)) = found {
            rational_text = Some(format!("{}/{}", n, d));
        }
    }
    // final fallback: show decimal string
    let rational_display = rational_text.unwrap_or_else(|| format!("{:.6}", *display_value));
    let value_display = if props.show_fraction_value {
        rational_display.clone()
    } else {
        // Prefer simple decimal output: whole numbers as int, half-steps as one decimal, otherwise 2 decimals.
        let val = *display_value;
        let frac = (val.fract()).abs();
        if (val - val.round()).abs() < 1e-9 {
            format!("{:.0}", val)
        } else if ((val * 2.0).round() - val * 2.0).abs() < 1e-6 {
            format!("{:.1}", val)
        } else {
            format!("{:.2}", val)
        }
    };

    let wrapper_class = "number-slider".to_string();

    html! {
        <div class={wrapper_class}>
            <input
                type="range"
                id={props.id.clone().unwrap_or_default()}
                name={props.name.clone().unwrap_or_default()}
                value={value_attr}
                min={min_attr.clone()}
                max={max_attr.clone()}
                step={step_attr}
                class={"number-slider__range"}
                disabled={props.disabled}
                aria-label={props.aria_label.clone()}
                aria-valuemin={min_attr.clone()}
                aria-valuemax={max_attr.clone()}
                aria-valuenow={format!("{}", *display_value)}
                aria-valuetext={value_display.clone()}
                oninput={oninput}
                onchange={onchange}
                onblur={onblur}
                onkeydown={onkeydown}
            />
            { if props.show_value_meta {
                html! {<div class="number-slider__meta" >
                    <output class="number-slider__value">{ value_display.clone() }</output>
                </div>}
            } else { html!{} } }
            { if props.show_ratio {
                html! { <div class="number-slider__ratio">{ format!("{}/{}", *visual_index + 1, props.d_step + 1) }</div> }
            } else { html!{} } }
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantize_value_basic() {
        let (idx, q) = quantize_value(2.0, 0.5, 12.0, 23);
        assert_eq!(idx, 3);
        assert!((q - 2.0).abs() < 1e-12);
    }

    #[test]
    fn quantize_value_clamps_low() {
        let (idx, q) = quantize_value(0.0, 0.5, 12.0, 23);
        assert_eq!(idx, 0);
        assert!((q - 0.5).abs() < 1e-12);
    }

    #[test]
    fn quantize_value_clamps_high() {
        let (idx, q) = quantize_value(100.0, 0.5, 12.0, 23);
        assert_eq!(idx, 23);
        assert!((q - 12.0).abs() < 1e-12);
    }

    #[test]
    fn percent_for_index_bounds() {
        assert_eq!(percent_for_index(0, 23), 0.0);
        assert_eq!(percent_for_index(23, 23), 100.0);
    }

    #[test]
    fn quantize_single_bucket() {
        let (idx, q) = quantize_value(5.0, 1.0, 1.0, 1);
        assert_eq!(idx, 0);
        assert!((q - 1.0).abs() < 1e-12);
    }
}
