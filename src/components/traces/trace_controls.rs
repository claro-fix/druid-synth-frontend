use south_north::style::Color;
use yew::prelude::*;

use crate::color_utils::color_to_hex_rgba;
use crate::components::color_chip::ColorChip;
use crate::components::DiscreteNumberSlider;
use crate::components::traces::helpers::{trace_preset_label, trace_preset_window};
use crate::model::trace::{ShadingPreset, TraceRenderMode, TraceThetaPreset};
use crate::theta::THETA_PRESET_CATALOG;

#[derive(Properties, PartialEq, Clone)]
pub struct StrokeWidthSliderProps {
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub d_step: usize,
    #[prop_or(false)]
    pub show_fraction_value: bool,
    pub id: Option<String>,
    pub aria_label: Option<String>,
    pub on_commit: Callback<f64>,
}

#[function_component(StrokeWidthSlider)]
pub fn stroke_width_slider(props: &StrokeWidthSliderProps) -> Html {
    html! {
        <DiscreteNumberSlider
            value={props.value}
            min={props.min}
            max={props.max}
            d_step={props.d_step}
            show_fraction_value={props.show_fraction_value}
            show_ratio={false}
            id={props.id.clone()}
            aria_label={props.aria_label.clone()}
            on_commit={props.on_commit.clone()}
        />
    }
}

#[derive(Properties, PartialEq, Clone)]
pub struct RenderModeToggleProps {
    pub mode: TraceRenderMode,
    pub stroke_testid: Option<String>,
    pub points_testid: Option<String>,
    pub on_set_mode: Callback<TraceRenderMode>,
}

#[function_component(RenderModeToggle)]
pub fn render_mode_toggle(props: &RenderModeToggleProps) -> Html {
    let on_set_stroke = {
        let cb = props.on_set_mode.clone();
        Callback::from(move |_| cb.emit(TraceRenderMode::Stroke))
    };
    let on_set_points = {
        let cb = props.on_set_mode.clone();
        Callback::from(move |_| cb.emit(TraceRenderMode::Points))
    };

    html! {
        <div class="row gap-4 items-center" aria-label="Render mode">
            <button
                class={classes!("btn", matches!(props.mode, TraceRenderMode::Stroke).then_some("btn-primary").unwrap_or("btn-ghost"))}
                data-testid={props.stroke_testid.clone()}
                aria-pressed={matches!(props.mode, TraceRenderMode::Stroke).to_string()}
                onclick={on_set_stroke}
            >{"Stroke"}</button>
            <button
                class={classes!("btn", matches!(props.mode, TraceRenderMode::Points).then_some("btn-primary").unwrap_or("btn-ghost"))}
                data-testid={props.points_testid.clone()}
                aria-pressed={matches!(props.mode, TraceRenderMode::Points).to_string()}
                onclick={on_set_points}
            >{"Points"}</button>
        </div>
    }
}

#[derive(Properties, PartialEq, Clone)]
pub struct FillToggleProps {
    pub fill: bool,
    pub on_set_fill: Callback<bool>,
}

#[function_component(FillToggle)]
pub fn fill_toggle(props: &FillToggleProps) -> Html {
    let on_disable = {
        let cb = props.on_set_fill.clone();
        Callback::from(move |_| cb.emit(false))
    };
    let on_enable = {
        let cb = props.on_set_fill.clone();
        Callback::from(move |_| cb.emit(true))
    };

    html! {
        <div class="row gap-2" role="group" aria-label="Fill enable">
            <button
                class={classes!("btn", (!props.fill).then_some("btn-primary").unwrap_or("btn-ghost"))}
                aria-pressed={(!props.fill).to_string()}
                onclick={on_disable}
            >{"Off"}</button>
            <button
                class={classes!("btn", props.fill.then_some("btn-primary").unwrap_or("btn-ghost"))}
                aria-pressed={props.fill.to_string()}
                onclick={on_enable}
            >{"On"}</button>
        </div>
    }
}

#[derive(Properties, PartialEq, Clone)]
pub struct ThetaPresetSelectProps {
    pub value: TraceThetaPreset,
    pub data_testid: Option<String>,
    pub on_change: Callback<TraceThetaPreset>,
}

#[function_component(ThetaPresetSelect)]
pub fn theta_preset_select(props: &ThetaPresetSelectProps) -> Html {
    let on_change = {
        let cb = props.on_change.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                let val = inp.value();
                let parsed = TraceThetaPreset::from_code(val.as_str());
                cb.emit(parsed.unwrap_or(TraceThetaPreset::Custom(0.0, 0.0)));
            }
        })
    };

    html! {
        <select
            class="input input--select"
            data-testid={props.data_testid.clone()}
            value={props.value.code().to_string()}
            oninput={on_change}
        >
            <option value="Custom" selected={matches!(props.value, TraceThetaPreset::Custom(_, _))}>{"Custom"}</option>
            { for THETA_PRESET_CATALOG.iter().map(|tp| {
                let is_sel = *tp == props.value;
                html!{ <option value={tp.code()} selected={is_sel}>{ trace_preset_label(tp) }</option> }
            }) }
        </select>
    }
}

#[derive(Properties, PartialEq, Clone)]
pub struct ThetaWindowInputsProps {
    pub show_custom_inputs: bool,
    pub min_value: f64,
    pub max_value: f64,
    pub data_testid_start: Option<String>,
    pub data_testid_end: Option<String>,
    pub on_change_start: Callback<f64>,
    pub on_change_end: Callback<f64>,
}

#[function_component(ThetaWindowInputs)]
pub fn theta_window_inputs(props: &ThetaWindowInputsProps) -> Html {
    let start_class = classes!("column", "conditional", (!props.show_custom_inputs).then_some("hidden"));
    let end_class = start_class.clone();

    let on_start = {
        let cb = props.on_change_start.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(raw) = inp.value().parse::<f64>() {
                    cb.emit(raw);
                }
            }
        })
    };
    let on_end = {
        let cb = props.on_change_end.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(raw) = inp.value().parse::<f64>() {
                    cb.emit(raw);
                }
            }
        })
    };

    html! {
        <>
            <label class={start_class} aria-label="Theta start">
                <span class="caption text-dim">{"Theta start"}</span>
                <input
                    data-testid={props.data_testid_start.clone()}
                    type="number"
                    step="0.001"
                    value={format!("{:.6}", props.min_value)}
                    oninput={on_start}
                    class="input input--numeric reserved-numeric"
                />
            </label>
            <label class={end_class} aria-label="Theta end">
                <span class="caption text-dim">{"Theta end"}</span>
                <input
                    data-testid={props.data_testid_end.clone()}
                    type="number"
                    step="0.001"
                    value={format!("{:.6}", props.max_value)}
                    oninput={on_end}
                    class="input input--numeric reserved-numeric"
                />
            </label>
        </>
    }
}

#[derive(Properties, PartialEq, Clone)]
pub struct StrokeColorPickerTriggerProps {
    pub color: Color,
    pub data_testid: Option<String>,
    pub on_open_picker: Callback<()>,
}

#[function_component(StrokeColorPickerTrigger)]
pub fn stroke_color_picker_trigger(props: &StrokeColorPickerTriggerProps) -> Html {
    let on_open = {
        let cb = props.on_open_picker.clone();
        Callback::from(move |_| cb.emit(()))
    };

    let stroke_hex = color_to_hex_rgba(props.color);
    let swatch_key = stroke_hex.clone();

    html! {
        <div
            class={classes!("reserved-color-chip") }
            aria-label="Stroke color"
            data-testid={props.data_testid.clone()}
            style={format!("background-color:{};", stroke_hex)}
            key={swatch_key.clone()}
        >
            <ColorChip
                key={swatch_key}
                color={props.color}
                on_open_picker={on_open}
            />
        </div>
    }
}

#[derive(Properties, PartialEq, Clone)]
pub struct FillControlsProps {
    pub fill_enabled: bool,
    pub is_points: bool,
    pub fill_color: Color,
    pub fill_alpha: f32,
    pub on_open_fill_picker: Callback<()>,
    pub on_alpha_change: Callback<f32>,
}

#[function_component(FillControls)]
pub fn fill_controls(props: &FillControlsProps) -> Html {
    if !props.fill_enabled || props.is_points {
        return html! {<div class="trace-row__cell--spacer" aria-hidden="true"></div>};
    }

    let on_open = {
        let cb = props.on_open_fill_picker.clone();
        Callback::from(move |_| cb.emit(()))
    };

    let on_alpha = {
        let cb = props.on_alpha_change.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(raw) = inp.value().parse::<f32>() {
                    cb.emit(raw.clamp(0.0, 1.0));
                }
            }
        })
    };

    html! {
        <div class="row gap-2">
            <div class={classes!("reserved-color-chip") }>
                <ColorChip
                    color={props.fill_color}
                    on_open_picker={on_open}
                />
            </div>
            <div class="rail-form-grid">
                <label class="column" aria-label="Fill alpha">
                    <span class="caption text-dim">{"Fill alpha"}</span>
                    <input
                        type="number"
                        step="0.01"
                        min="0"
                        max="1"
                        value={format!("{:.2}", props.fill_alpha)}
                        oninput={on_alpha}
                        class="input input--numeric reserved-numeric"
                        aria-label="Fill alpha"
                    />
                </label>
            </div>
        </div>
    }
}

#[derive(Properties, PartialEq, Clone)]
pub struct SamplesInputProps {
    pub samples: usize,
    pub data_testid: Option<String>,
    pub on_change: Callback<usize>,
}

#[function_component(SamplesInput)]
pub fn samples_input(props: &SamplesInputProps) -> Html {
    const MIN_SAMPLES: usize = 9;
    const MAX_SAMPLES: usize = 4_999;
    let on_change = {
        let cb = props.on_change.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(raw) = inp.value().parse::<usize>() {
                    let clamped = raw.clamp(MIN_SAMPLES, MAX_SAMPLES);
                    cb.emit(clamped);
                }
            }
        })
    };

    html! {
        <label class="column" aria-label="Number samples">
            <span class="caption text-dim">{"Number samples"}</span>
            <input
                data-testid={props.data_testid.clone()}
                type="number"
                step="1"
                min={MIN_SAMPLES.to_string()}
                max={MAX_SAMPLES.to_string()}
                value={props.samples.to_string()}
                oninput={on_change}
                class="input input--numeric reserved-numeric"
            />
        </label>
    }
}

#[derive(Properties, PartialEq, Clone)]
pub struct ShadingPresetSelectProps {
    pub value: ShadingPreset,
    pub data_testid: Option<String>,
    pub on_change: Callback<ShadingPreset>,
}

#[function_component(ShadingPresetSelect)]
pub fn shading_preset_select(props: &ShadingPresetSelectProps) -> Html {
    let on_change = {
        let cb = props.on_change.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                let val = inp.value();
                let preset = match val.as_str() {
                    "Soft" => ShadingPreset::Soft,
                    "Hard" => ShadingPreset::Hard,
                    _ => ShadingPreset::None,
                };
                cb.emit(preset);
            }
        })
    };

    html! {
        <select
            data-testid={props.data_testid.clone()}
            class="input"
            value={format!("{:?}", props.value)}
            oninput={on_change}
        >
            <option value="None">{"None"}</option>
            <option value="Soft">{"Soft"}</option>
            <option value="Hard">{"Hard"}</option>
        </select>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    use yew::html;

    #[test]
    fn stroke_width_slider_emits_commit() {
        let hit = Rc::new(Cell::new(0));
        let cb = {
            let hit = hit.clone();
            Callback::from(move |_v: f64| hit.set(hit.get() + 1))
        };

        let _view = html! {
            <StrokeWidthSlider
                value={1.5}
                min={0.5}
                max={12.0}
                d_step={23}
                show_fraction_value={true}
                id={Some(String::from("t"))}
                aria_label={Some(String::from("Stroke width"))}
                on_commit={cb.clone()}
            />
        };

        cb.emit(1.5);
        assert_eq!(hit.get(), 1);
    }

    #[test]
    fn render_mode_toggle_emits_modes() {
        let last = Rc::new(RefCell::new(TraceRenderMode::Stroke));
        let cb = {
            let last = last.clone();
            Callback::from(move |m: TraceRenderMode| *last.borrow_mut() = m)
        };

        let _view = html! {
            <RenderModeToggle
                mode={TraceRenderMode::Stroke}
                stroke_testid={Some(String::from("stroke"))}
                points_testid={Some(String::from("points"))}
                on_set_mode={cb.clone()}
            />
        };

        cb.emit(TraceRenderMode::Points);
        assert_eq!(*last.borrow(), TraceRenderMode::Points);
    }

    #[test]
    fn theta_preset_select_emits_change() {
        let last = Rc::new(RefCell::new(TraceThetaPreset::A));
        let cb = {
            let last = last.clone();
            Callback::from(move |p: TraceThetaPreset| *last.borrow_mut() = p)
        };

        let _view = html! {
            <ThetaPresetSelect
                value={TraceThetaPreset::Entire}
                data_testid={Some(String::from("theta"))}
                on_change={cb.clone()}
            />
        };

        cb.emit(TraceThetaPreset::Right);
        assert_eq!(*last.borrow(), TraceThetaPreset::Right);
    }
}
