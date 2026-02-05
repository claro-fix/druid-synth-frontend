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

/// DiscreteNumberSlider: commit-only discrete slider (component skeleton).
///
/// API (props): `value`, `min`, `max`, `d_step`, `d_step_options`, `show_ratio`, `disabled`, `aria_label`, `on_commit`.
///
/// This skeleton computes the initial visual index from `value` via `quantize_value` and maintains
/// local visual state. Full pointer/keyboard behavior is implemented in a later phase.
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
    #[prop_or(false)]
    pub disabled: bool,
    #[prop_or_default]
    pub aria_label: Option<String>,
    pub on_commit: Callback<f64>,
}

#[function_component(DiscreteNumberSlider)]
pub fn discrete_number_slider(props: &DiscreteNumberSliderProps) -> Html {
    let props = props.clone();

    // initial visual index derived from canonical value
    let (initial_idx, _q) = quantize_value(props.value, props.min, props.max, props.d_step);
    let visual_index = use_state(|| initial_idx);
    // Keep visual index in sync when canonical value or steps change
    {
        let visual_index = visual_index.clone();
        let v = props.value;
        let min = props.min;
        let max = props.max;
        let d_step = props.d_step;
        use_effect_with((v, min, max, d_step), move |(v, min, max, d_step)| {
            let (idx, _q) = quantize_value(*v, *min, *max, *d_step);
            visual_index.set(idx);
            || ()
        });
    }

    let dragging = use_state(|| false);
    let track_ref = use_node_ref();

    let pct = percent_for_index(*visual_index, props.d_step);
    let fill_style = format!("width: {:.3}%", pct);
    let thumb_style = format!("left: {:.3}%", pct);

    // Click handler (simple immediate-commit behavior for skeleton)
    let on_click = {
        let track_ref = track_ref.clone();
        let props = props.clone();
        let visual_index = visual_index.clone();
        Callback::from(move |e: MouseEvent| {
            if props.disabled {
                return;
            }
            if let Some(el) = track_ref.cast::<web_sys::HtmlElement>() {
                let rect = el.get_bounding_client_rect();
                let x = e.client_x() as f64 - rect.left();
                let frac = if rect.width() > 0.0 { (x / rect.width()).clamp(0.0, 1.0) } else { 0.0 };
                let raw_index = frac * (props.d_step as f64);
                let idx = raw_index.round().clamp(0.0, props.d_step as f64) as usize;
                visual_index.set(idx);
                let step = if props.d_step <= 1 { 0.0 } else { (props.max - props.min) / (props.d_step as f64) };
                let quantized = props.min + (idx as f64) * step;
                props.on_commit.emit(quantized);
            }
        })
    };

    html! {
        <div class="number-slider" role="group" aria-label={props.aria_label.clone().unwrap_or_else(|| "Discrete number slider".into())} aria-disabled={props.disabled.to_string()}>
            <div class="number-slider__track" ref={track_ref} onclick={on_click}>
                <div class="number-slider__fill" style={fill_style}></div>
                <div class="number-slider__thumb" style={thumb_style} tabindex={AttrValue::from(if props.disabled { "-1" } else { "0" })}></div>
            </div>
            { if props.show_ratio {
                html! { <div class="number-slider__ratio">{ format!("{}/{}", *visual_index + 1, props.d_step + 1) }</div> }
            } else { html!{} } }
        </div>
    }
}
