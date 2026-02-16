use south_north::style::Color;
use yew::prelude::*;

use crate::components::color_chip::ColorChip;
use crate::components::traces::trace_controls::{FillToggle, SamplesInput, ShadingPresetSelect, StrokeColorPickerTrigger, StrokeWidthSlider, ThetaPresetSelect};
use crate::model::trace::{ShadingPreset, TraceRenderMode, TraceState, TraceThetaPreset};

#[derive(Properties, PartialEq, Clone)]
pub struct TraceRowProps {
    pub trace: TraceState,
    pub display_preset: TraceThetaPreset,
    pub display_min: f64,
    pub display_max: f64,
    pub is_active: bool,
    pub samples: usize,
    #[prop_or_default]
    pub row_testid: Option<String>,
    pub on_select: Callback<()>,
    pub on_set_stroke_width: Callback<f64>,
    pub on_set_fill: Callback<bool>,
    pub on_set_theta_preset: Callback<TraceThetaPreset>,
    pub on_set_theta_start: Callback<f64>,
    pub on_set_theta_end: Callback<f64>,
    pub on_open_stroke_picker: Callback<()>,
    pub on_open_fill_picker: Callback<()>,
    pub on_set_fill_alpha: Callback<f32>,
    pub on_set_samples: Callback<usize>,
    pub on_set_shading: Callback<ShadingPreset>,
}

#[function_component(TraceRow)]
pub fn trace_row(props: &TraceRowProps) -> Html {
    let trace = &props.trace;
    let row_testid = props
        .row_testid
        .clone()
        .unwrap_or_else(|| format!("trace-row-{}", trace.id));

    html! {
        <div
            class={classes!("trace-row", props.is_active.then_some("trace-row--active"))}
            role="listitem"
            data-testid={row_testid}
            onclick={{
                let on_select = props.on_select.clone();
                Callback::from(move |_| on_select.emit(()))
            }}
        >
            <div class="trace-row__cell trace-row__cell--d-full">
                <div class="trace-row__title-row">
                    <span class="caption text-dim">{"Color and Thickness"}</span>
                </div>
                <div class="trace-row__stroke-control">
                    <StrokeColorPickerTrigger
                        color={trace.stroke_color}
                        data_testid={Some(format!("trace-stroke-color-{}", trace.id))}
                        on_open_picker={props.on_open_stroke_picker.clone()}
                    />
                    <StrokeWidthSlider
                        value={trace.stroke_width as f64}
                        min={0.5}
                        max={12.0}
                        d_step={23}
                        show_fraction_value={false}
                        id={Some(format!("trace-stroke-width-{}", trace.id))}
                        aria_label={Some(String::from("Stroke width"))}
                        on_commit={props.on_set_stroke_width.clone()}
                    />
                </div>
            </div>

            <div class="trace-row__cell trace-row__cell--theta trace-row__cell--stack">
                <label class="column" aria-label="Theta preset">
                    <span class="caption text-dim">{"Theta preset"}</span>
                    <ThetaPresetSelect
                        value={props.display_preset.clone()}
                        data_testid={Some(format!("trace-theta-preset-{}", trace.id))}
                        on_change={props.on_set_theta_preset.clone()}
                    />
                </label>
            </div>

            <div class="trace-row__cell trace-row__cell--shading trace-row__cell--stack">
                <label class="column" aria-label="Shading preset">
                    <span class="caption text-dim">{"Shading preset"}</span>
                    <ShadingPresetSelect
                        value={trace.shading.clone()}
                        data_testid={Some(format!("trace-shading-preset-{}", trace.id))}
                        on_change={props.on_set_shading.clone()}
                    />
                </label>
            </div>

            {
                if trace.fill {
                    html! {
                        <>
                            <div class="trace-row__cell trace-row__cell--fillchip trace-row__cell--stack">
                                <label class="column" aria-label="Fill color">
                                    <span class="caption text-dim">{"Fill color"}</span>
                                    <div class="trace-row__fill-row">
                                        <div class={classes!("reserved-color-chip", (!trace.fill).then_some("trace-row__hidden"))} aria-label="Fill color" data-testid={format!("trace-fill-color-{}", trace.id)}>
                                            <ColorChip
                                                color={trace.fill_color}
                                                on_open_picker={props.on_open_fill_picker.clone()}
                                            />
                                        </div>
                                    </div>
                                </label>
                            </div>

                            <div class="trace-row__cell trace-row__cell--samples trace-row__cell--stack">
                                <label class="column" aria-label="Number samples">
                                    <span class="caption text-dim">{"Number samples"}</span>
                                    <SamplesInput
                                        samples={props.samples}
                                        data_testid={Some(format!("trace-samples-{}", trace.id))}
                                        on_change={props.on_set_samples.clone()}
                                    />
                                </label>
                            </div>

                            <div class="trace-row__cell trace-row__cell--filltoggle trace-row__cell--stack">
                                <label class="column" aria-label="Fill controls">
                                    <span class="caption text-dim">{"Fill"}</span>
                                    <FillToggle
                                        fill={true}
                                        on_set_fill={props.on_set_fill.clone()}
                                    />
                                </label>
                            </div>

                            <div class="trace-row__cell trace-row__cell--fillalpha trace-row__cell--stack">
                                <label class="column" aria-label="Fill alpha">
                                    <span class="caption text-dim">{"Fill alpha"}</span>
                                    <input
                                        type="number"
                                        step="0.01"
                                        min="0"
                                        max="1"
                                        value={format!("{:.2}", trace.fill_alpha)}
                                        oninput={{
                                            let on_alpha = props.on_set_fill_alpha.clone();
                                            Callback::from(move |e: InputEvent| {
                                                if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                                                    if let Ok(raw) = inp.value().parse::<f32>() {
                                                        let clamped = raw.clamp(0.0, 1.0);
                                                        on_alpha.emit(clamped);
                                                    }
                                                }
                                            })
                                        }}
                                        class={classes!("input", "input--numeric", "reserved-numeric", (!trace.fill).then_some("trace-row__hidden"))}
                                        aria-label="Fill alpha"
                                    />
                                </label>
                            </div>
                        </>
                    }
                } else {
                    html! {
                        <>
                            <div class="trace-row__cell trace-row__cell--fillchip trace-row__cell--stack">
                                <label class={classes!("column", (!trace.fill).then_some("trace-row__hidden"))} aria-label="Fill color" aria-hidden={(!trace.fill).to_string()}>
                                    <span class="caption text-dim">{"Fill color"}</span>
                                    <div class="trace-row__fill-row">
                                        <div class="reserved-color-chip" data-testid={format!("trace-fill-color-{}", trace.id)}></div>
                                    </div>
                                </label>
                            </div>
                            <div class="trace-row__cell trace-row__cell--samples trace-row__cell--stack">
                                <label class="column" aria-label="Number samples">
                                    <span class="caption text-dim">{"Number samples"}</span>
                                    <SamplesInput
                                        samples={props.samples}
                                        data_testid={Some(format!("trace-samples-{}", trace.id))}
                                        on_change={props.on_set_samples.clone()}
                                    />
                                </label>
                            </div>
                            <div class="trace-row__cell trace-row__cell--filltoggle trace-row__cell--stack">
                                <label class="column" aria-label="Fill controls">
                                    <span class="caption text-dim">{"Fill"}</span>
                                    <FillToggle
                                        fill={false}
                                        on_set_fill={props.on_set_fill.clone()}
                                    />
                                </label>
                            </div>
                            <div class="trace-row__cell trace-row__cell--fillalpha trace-row__cell--stack">
                                <label class={classes!("column", (!trace.fill).then_some("trace-row__hidden"))} aria-label="Fill alpha" aria-hidden={(!trace.fill).to_string()}>
                                    <span class="caption text-dim">{"Fill alpha"}</span>
                                    <input
                                        type="number"
                                        step="0.01"
                                        min="0"
                                        max="1"
                                        value={format!("{:.2}", trace.fill_alpha)}
                                        class="input input--numeric reserved-numeric"
                                        aria-label="Fill alpha"
                                        disabled=true
                                    />
                                </label>
                            </div>
                        </>
                    }
                }
            }
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;
    use yew::prelude::*;

    #[test]
    fn trace_row_wires_callbacks() {
        let trace = TraceState {
            id: 3,
            fill: true,
            ..TraceState::default()
        };

        let select_hit = Rc::new(Cell::new(0));
        let stroke_hit = Rc::new(Cell::new(0));
        let fill_hit = Rc::new(Cell::new(0));
        let preset_hit = Rc::new(Cell::new(0));
        let theta_start_hit = Rc::new(Cell::new(0));
        let theta_end_hit = Rc::new(Cell::new(0));
        let stroke_picker_hit = Rc::new(Cell::new(0));
        let fill_picker_hit = Rc::new(Cell::new(0));
        let fill_alpha_hit = Rc::new(Cell::new(0));
        let samples_hit = Rc::new(Cell::new(0));
        let shading_hit = Rc::new(Cell::new(0));

        let on_select = {
            let hit = select_hit.clone();
            Callback::from(move |()| hit.set(hit.get() + 1))
        };
        let on_set_stroke_width = {
            let hit = stroke_hit.clone();
            Callback::from(move |_v: f64| hit.set(hit.get() + 1))
        };
        let on_set_fill = {
            let hit = fill_hit.clone();
            Callback::from(move |_v: bool| hit.set(hit.get() + 1))
        };
        let on_set_theta_preset = {
            let hit = preset_hit.clone();
            Callback::from(move |_p: TraceThetaPreset| hit.set(hit.get() + 1))
        };
        let on_set_theta_start = {
            let hit = theta_start_hit.clone();
            Callback::from(move |_v: f64| hit.set(hit.get() + 1))
        };
        let on_set_theta_end = {
            let hit = theta_end_hit.clone();
            Callback::from(move |_v: f64| hit.set(hit.get() + 1))
        };
        let on_open_stroke_picker = {
            let hit = stroke_picker_hit.clone();
            Callback::from(move |()| hit.set(hit.get() + 1))
        };
        let on_open_fill_picker = {
            let hit = fill_picker_hit.clone();
            Callback::from(move |()| hit.set(hit.get() + 1))
        };
        let on_set_fill_alpha = {
            let hit = fill_alpha_hit.clone();
            Callback::from(move |_v: f32| hit.set(hit.get() + 1))
        };
        let on_set_samples = {
            let hit = samples_hit.clone();
            Callback::from(move |_v: usize| hit.set(hit.get() + 1))
        };
        let on_set_shading = {
            let hit = shading_hit.clone();
            Callback::from(move |_s: ShadingPreset| hit.set(hit.get() + 1))
        };

        let _view = html! {
            <TraceRow
                trace={trace.clone()}
                display_preset={TraceThetaPreset::Custom(-1.0, 1.0)}
                display_min={-1.0}
                display_max={1.0}
                is_active={true}
                samples={32}
                on_select={on_select.clone()}
                on_set_stroke_width={on_set_stroke_width.clone()}
                on_set_fill={on_set_fill.clone()}
                on_set_theta_preset={on_set_theta_preset.clone()}
                on_set_theta_start={on_set_theta_start.clone()}
                on_set_theta_end={on_set_theta_end.clone()}
                on_open_stroke_picker={on_open_stroke_picker.clone()}
                on_open_fill_picker={on_open_fill_picker.clone()}
                on_set_fill_alpha={on_set_fill_alpha.clone()}
                on_set_samples={on_set_samples.clone()}
                on_set_shading={on_set_shading.clone()}
            />
        };

        on_select.emit(());
        on_set_stroke_width.emit(2.0);
        on_set_fill.emit(false);
        on_set_theta_preset.emit(TraceThetaPreset::A);
        on_set_theta_start.emit(-2.0);
        on_set_theta_end.emit(2.0);
        on_open_stroke_picker.emit(());
        on_open_fill_picker.emit(());
        on_set_fill_alpha.emit(0.5);
        on_set_samples.emit(64);
        on_set_shading.emit(ShadingPreset::Hard);

        assert_eq!(select_hit.get(), 1);
        assert_eq!(stroke_hit.get(), 1);
        assert_eq!(fill_hit.get(), 1);
        assert_eq!(preset_hit.get(), 1);
        assert_eq!(theta_start_hit.get(), 1);
        assert_eq!(theta_end_hit.get(), 1);
        assert_eq!(stroke_picker_hit.get(), 1);
        assert_eq!(fill_picker_hit.get(), 1);
        assert_eq!(fill_alpha_hit.get(), 1);
        assert_eq!(samples_hit.get(), 1);
        assert_eq!(shading_hit.get(), 1);
    }

    #[test]
    fn trace_row_handles_points_mode() {
        let trace = TraceState {
            id: 7,
            render_mode: TraceRenderMode::Points,
            fill: false,
            stroke_color: Color::from_srgb(0.2, 0.3, 0.4, 1.0),
            ..TraceState::default()
        };

        let samples_hit = Rc::new(Cell::new(0));
        let on_set_samples = {
            let hit = samples_hit.clone();
            Callback::from(move |_v: usize| hit.set(hit.get() + 1))
        };

        let _view = html! {
            <TraceRow
                trace={trace.clone()}
                display_preset={TraceThetaPreset::Entire}
                display_min={trace.theta_start}
                display_max={trace.theta_end}
                is_active={false}
                samples={12}
                on_select={Callback::from(|()| {})}
                on_set_stroke_width={Callback::from(|_v: f64| {})}
                on_set_fill={Callback::from(|_v: bool| {})}
                on_set_theta_preset={Callback::from(|_p: TraceThetaPreset| {})}
                on_set_theta_start={Callback::from(|_v: f64| {})}
                on_set_theta_end={Callback::from(|_v: f64| {})}
                on_open_stroke_picker={Callback::from(|()| {})}
                on_open_fill_picker={Callback::from(|()| {})}
                on_set_fill_alpha={Callback::from(|_v: f32| {})}
                on_set_samples={on_set_samples.clone()}
                on_set_shading={Callback::from(|_s: ShadingPreset| {})}
            />
        };

        on_set_samples.emit(5);
        assert_eq!(samples_hit.get(), 1);
    }
}
