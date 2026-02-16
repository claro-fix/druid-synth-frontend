use yew::prelude::*;

use crate::components::traces::helpers::display_theta_preset;
use crate::components::traces::TraceRow;
use crate::components::traces::TraceRowProps;
use crate::model::trace::{ShadingPreset, TraceState, TraceThetaPreset};

#[derive(Properties, PartialEq, Clone)]
pub struct TraceListProps {
    pub traces: Vec<TraceState>,
    pub selected_trace: usize,
    pub samples: usize,
    pub on_select_trace: Callback<usize>,
    pub on_set_stroke_width: Callback<(usize, f64)>,
    pub on_set_fill: Callback<(usize, bool)>,
    pub on_set_theta_preset: Callback<(usize, TraceThetaPreset)>,
    pub on_set_theta_start: Callback<(usize, f64)>,
    pub on_set_theta_end: Callback<(usize, f64)>,
    pub on_open_stroke_picker: Callback<usize>,
    pub on_open_fill_picker: Callback<usize>,
    pub on_set_fill_alpha: Callback<(usize, f32)>,
    pub on_set_samples: Callback<(usize, usize)>,
    pub on_set_shading: Callback<(usize, ShadingPreset)>,
}

#[function_component(TraceList)]
pub fn trace_list(props: &TraceListProps) -> Html {
    html! {
        <>
            { for props.traces.iter().enumerate().map(|(t_idx, trace)| {
                let display_preset = display_theta_preset(trace);
                let (display_min, display_max) = display_preset
                    .window()
                    .unwrap_or((trace.theta_start, trace.theta_end));
                let is_active = t_idx == props.selected_trace;

                let on_select = {
                    let cb = props.on_select_trace.clone();
                    let t_idx = t_idx;
                    Callback::from(move |_| cb.emit(t_idx))
                };
                let on_set_stroke_width = {
                    let cb = props.on_set_stroke_width.clone();
                    let t_idx = t_idx;
                    Callback::from(move |v: f64| cb.emit((t_idx, v)))
                };
                let on_set_fill = {
                    let cb = props.on_set_fill.clone();
                    let t_idx = t_idx;
                    Callback::from(move |v: bool| cb.emit((t_idx, v)))
                };
                let on_set_theta_preset = {
                    let cb = props.on_set_theta_preset.clone();
                    let t_idx = t_idx;
                    Callback::from(move |p: TraceThetaPreset| cb.emit((t_idx, p)))
                };
                let on_set_theta_start = {
                    let cb = props.on_set_theta_start.clone();
                    let t_idx = t_idx;
                    Callback::from(move |v: f64| cb.emit((t_idx, v)))
                };
                let on_set_theta_end = {
                    let cb = props.on_set_theta_end.clone();
                    let t_idx = t_idx;
                    Callback::from(move |v: f64| cb.emit((t_idx, v)))
                };
                let on_open_stroke_picker = {
                    let cb = props.on_open_stroke_picker.clone();
                    let t_idx = t_idx;
                    Callback::from(move |_| cb.emit(t_idx))
                };
                let on_open_fill_picker = {
                    let cb = props.on_open_fill_picker.clone();
                    let t_idx = t_idx;
                    Callback::from(move |_| cb.emit(t_idx))
                };
                let on_set_fill_alpha = {
                    let cb = props.on_set_fill_alpha.clone();
                    let t_idx = t_idx;
                    Callback::from(move |v: f32| cb.emit((t_idx, v)))
                };
                let on_set_samples = {
                    let cb = props.on_set_samples.clone();
                    let t_idx = t_idx;
                    Callback::from(move |v: usize| cb.emit((t_idx, v)))
                };
                let on_set_shading = {
                    let cb = props.on_set_shading.clone();
                    let t_idx = t_idx;
                    Callback::from(move |s: ShadingPreset| cb.emit((t_idx, s)))
                };

                html! {
                    <TraceRow
                            key={format!("trace-{}", trace.id)}
                        trace={trace.clone()}
                        display_preset={display_preset.clone()}
                        display_min={display_min}
                        display_max={display_max}
                        is_active={is_active}
                        samples={props.samples}
                        on_select={on_select}
                        on_set_stroke_width={on_set_stroke_width}
                        on_set_fill={on_set_fill}
                        on_set_theta_preset={on_set_theta_preset}
                        on_set_theta_start={on_set_theta_start}
                        on_set_theta_end={on_set_theta_end}
                        on_open_stroke_picker={on_open_stroke_picker}
                        on_open_fill_picker={on_open_fill_picker}
                        on_set_fill_alpha={on_set_fill_alpha}
                        on_set_samples={on_set_samples}
                        on_set_shading={on_set_shading}
                    />
                }
            }) }
        </>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use south_north::style::Color;
    use std::cell::RefCell;
    use std::rc::Rc;
    use yew::html;
    use crate::model::trace::TraceRenderMode;

    #[test]
    fn trace_list_forwards_callbacks_with_indices() {
        let traces = vec![
            TraceState { id: 1, stroke_width: 1.0, render_mode: TraceRenderMode::Stroke, fill: false, ..TraceState::default() },
            TraceState { id: 2, render_mode: TraceRenderMode::Points, fill: true, fill_color: Color::from_srgb(0.2, 0.3, 0.4, 1.0), ..TraceState::default() },
        ];

        let seen_stroke = Rc::new(RefCell::new(Vec::new()));
        let seen_fill = Rc::new(RefCell::new(Vec::new()));
        let seen_preset = Rc::new(RefCell::new(Vec::new()));
        let seen_start = Rc::new(RefCell::new(Vec::new()));
        let seen_end = Rc::new(RefCell::new(Vec::new()));
        let seen_stroke_picker = Rc::new(RefCell::new(Vec::new()));
        let seen_fill_picker = Rc::new(RefCell::new(Vec::new()));
        let seen_alpha = Rc::new(RefCell::new(Vec::new()));
        let seen_samples = Rc::new(RefCell::new(Vec::new()));
        let seen_shading = Rc::new(RefCell::new(Vec::new()));
        let seen_select = Rc::new(RefCell::new(Vec::new()));

        let on_select_trace = {
            let seen = seen_select.clone();
            Callback::from(move |idx: usize| seen.borrow_mut().push(idx))
        };
        let on_set_stroke_width = {
            let seen = seen_stroke.clone();
            Callback::from(move |(idx, v): (usize, f64)| seen.borrow_mut().push((idx, v)))
        };
        let on_set_fill = {
            let seen = seen_fill.clone();
            Callback::from(move |(idx, v): (usize, bool)| seen.borrow_mut().push((idx, v)))
        };
        let on_set_theta_preset = {
            let seen = seen_preset.clone();
            Callback::from(move |(idx, p): (usize, TraceThetaPreset)| seen.borrow_mut().push((idx, p)))
        };
        let on_set_theta_start = {
            let seen = seen_start.clone();
            Callback::from(move |(idx, v): (usize, f64)| seen.borrow_mut().push((idx, v)))
        };
        let on_set_theta_end = {
            let seen = seen_end.clone();
            Callback::from(move |(idx, v): (usize, f64)| seen.borrow_mut().push((idx, v)))
        };
        let on_open_stroke_picker = {
            let seen = seen_stroke_picker.clone();
            Callback::from(move |idx: usize| seen.borrow_mut().push(idx))
        };
        let on_open_fill_picker = {
            let seen = seen_fill_picker.clone();
            Callback::from(move |idx: usize| seen.borrow_mut().push(idx))
        };
        let on_set_fill_alpha = {
            let seen = seen_alpha.clone();
            Callback::from(move |(idx, v): (usize, f32)| seen.borrow_mut().push((idx, v)))
        };
        let on_set_samples = {
            let seen = seen_samples.clone();
            Callback::from(move |(idx, v): (usize, usize)| seen.borrow_mut().push((idx, v)))
        };
        let on_set_shading = {
            let seen = seen_shading.clone();
            Callback::from(move |(idx, s): (usize, ShadingPreset)| seen.borrow_mut().push((idx, s)))
        };

        let _view = html! {
            <TraceList
                traces={traces.clone()}
                selected_trace={0}
                samples={48}
                on_select_trace={on_select_trace.clone()}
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

        on_select_trace.emit(1);
        on_set_stroke_width.emit((1, 2.5));
        on_set_fill.emit((1, true));
        on_set_theta_preset.emit((0, TraceThetaPreset::A));
        on_set_theta_start.emit((1, -0.5));
        on_set_theta_end.emit((1, 0.5));
        on_open_stroke_picker.emit(0);
        on_open_fill_picker.emit(1);
        on_set_fill_alpha.emit((0, 0.75));
        on_set_samples.emit((1, 64));
        on_set_shading.emit((0, ShadingPreset::Soft));

        assert_eq!(*seen_select.borrow(), vec![1]);
        assert_eq!(*seen_stroke.borrow(), vec![(1, 2.5)]);
        assert_eq!(*seen_fill.borrow(), vec![(1, true)]);
        assert_eq!(*seen_preset.borrow(), vec![(0, TraceThetaPreset::A)]);
        assert_eq!(*seen_start.borrow(), vec![(1, -0.5)]);
        assert_eq!(*seen_end.borrow(), vec![(1, 0.5)]);
        assert_eq!(*seen_stroke_picker.borrow(), vec![0]);
        assert_eq!(*seen_fill_picker.borrow(), vec![1]);
        assert_eq!(*seen_alpha.borrow(), vec![(0, 0.75)]);
        assert_eq!(*seen_samples.borrow(), vec![(1, 64)]);
        assert_eq!(*seen_shading.borrow(), vec![(0, ShadingPreset::Soft)]);
    }
}
