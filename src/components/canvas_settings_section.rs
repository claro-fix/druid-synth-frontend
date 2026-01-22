use yew::prelude::*;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Orientation {
    Square,
    Portrait,
    Landscape,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct RatioSpec {
    label: &'static str,
    value: &'static str,
    width: u32,
    height: u32,
}

const RATIO_SQUARE: RatioSpec = RatioSpec { label: "1:1", value: "1:1", width: 1, height: 1 };
const RATIO_4_5: RatioSpec = RatioSpec { label: "4:5", value: "4:5", width: 4, height: 5 };
const RATIO_3_4: RatioSpec = RatioSpec { label: "3:4", value: "3:4", width: 3, height: 4 };
const RATIO_2_3: RatioSpec = RatioSpec { label: "2:3", value: "2:3", width: 2, height: 3 };
const RATIO_5_7: RatioSpec = RatioSpec { label: "5:7", value: "5:7", width: 5, height: 7 };
const RATIO_9_16: RatioSpec = RatioSpec { label: "9:16", value: "9:16", width: 9, height: 16 };
const RATIO_GOLDEN_TALL: RatioSpec = RatioSpec { label: "Golden (1:1.618)", value: "golden_tall", width: 1000, height: 1618 };
const RATIO_5_4: RatioSpec = RatioSpec { label: "5:4", value: "5:4", width: 5, height: 4 };
const RATIO_4_3: RatioSpec = RatioSpec { label: "4:3", value: "4:3", width: 4, height: 3 };
const RATIO_3_2: RatioSpec = RatioSpec { label: "3:2", value: "3:2", width: 3, height: 2 };
const RATIO_7_5: RatioSpec = RatioSpec { label: "7:5", value: "7:5", width: 7, height: 5 };
const RATIO_16_9: RatioSpec = RatioSpec { label: "16:9", value: "16:9", width: 16, height: 9 };
const RATIO_GOLDEN_WIDE: RatioSpec = RatioSpec { label: "Golden (1.618:1)", value: "golden_wide", width: 1618, height: 1000 };

const SQUARE_RATIOS: &[RatioSpec] = &[RATIO_SQUARE];
const PORTRAIT_RATIOS: &[RatioSpec] = &[RATIO_4_5, RATIO_3_4, RATIO_2_3, RATIO_5_7, RATIO_9_16, RATIO_GOLDEN_TALL];
const LANDSCAPE_RATIOS: &[RatioSpec] = &[RATIO_5_4, RATIO_4_3, RATIO_3_2, RATIO_7_5, RATIO_16_9, RATIO_GOLDEN_WIDE];
const ALL_RATIOS: &[RatioSpec] = &[
    RATIO_SQUARE,
    RATIO_4_5,
    RATIO_3_4,
    RATIO_2_3,
    RATIO_5_7,
    RATIO_9_16,
    RATIO_GOLDEN_TALL,
    RATIO_5_4,
    RATIO_4_3,
    RATIO_3_2,
    RATIO_7_5,
    RATIO_16_9,
    RATIO_GOLDEN_WIDE,
];

fn ratio_from_value(value: &str) -> RatioSpec {
    ALL_RATIOS.iter().find(|r| r.value == value).copied().unwrap_or(RATIO_SQUARE)
}

fn compute_from_long_edge(orientation: Orientation, ratio: RatioSpec, long_edge: u32) -> (u32, u32) {
    let (rw, rh) = (ratio.width as f64, ratio.height as f64);
    match orientation {
        Orientation::Square => (long_edge, long_edge),
        Orientation::Portrait => {
            let h = long_edge;
            let w = ((h as f64) * (rw / rh)).round() as u32;
            (w, h)
        }
        Orientation::Landscape => {
            let w = long_edge;
            let h = ((w as f64) * (rh / rw)).round() as u32;
            (w, h)
        }
    }
}

fn compute_from_width(orientation: Orientation, ratio: RatioSpec, width: u32) -> (u32, u32) {
    let (rw, rh) = (ratio.width as f64, ratio.height as f64);
    match orientation {
        Orientation::Square => (width, width),
        Orientation::Portrait => {
            let h = ((width as f64) * (rh / rw)).round() as u32;
            (width, h)
        }
        Orientation::Landscape => {
            let h = ((width as f64) * (rh / rw)).round() as u32;
            (width, h)
        }
    }
}

fn compute_from_height(orientation: Orientation, ratio: RatioSpec, height: u32) -> (u32, u32) {
    let (rw, rh) = (ratio.width as f64, ratio.height as f64);
    match orientation {
        Orientation::Square => (height, height),
        Orientation::Portrait => {
            let w = ((height as f64) * (rw / rh)).round() as u32;
            (w, height)
        }
        Orientation::Landscape => {
            let w = ((height as f64) * (rw / rh)).round() as u32;
            (w, height)
        }
    }
}

#[derive(Properties, PartialEq, Clone)]
pub struct CanvasSettingsSectionProps {
    pub width_px: UseStateHandle<u32>,
    pub height_px: UseStateHandle<u32>,
    pub orientation: UseStateHandle<Orientation>,
    pub aspect_value: UseStateHandle<String>,
    pub ratio_locked: UseStateHandle<bool>,
    pub checkerboard: UseStateHandle<bool>,
    pub render_trigger: Callback<crate::render_dispatcher::RenderRequest>,
}

const MIN_SIZE: u32 = crate::scale_validation::SCALE_MIN;
const MAX_SIZE: u32 = crate::scale_validation::SCALE_MAX;
const PRESETS: &[u32] = &[128, 256, 512, 768, 1024, 1400, 1920, 2560, 3840, 4096, 5120, 5600];

#[function_component(CanvasSettingsSection)]
pub fn canvas_settings_section(props: &CanvasSettingsSectionProps) -> Html {
    let debounce = use_mut_ref(|| None::<gloo::timers::callback::Timeout>);
    let schedule_render = {
        let debounce = debounce.clone();
        let rt = props.render_trigger.clone();
        Callback::from(move |_| {
            if let Some(t) = debounce.borrow_mut().take() {
                t.cancel();
            }
            let rt2 = rt.clone();
            *debounce.borrow_mut() = Some(gloo::timers::callback::Timeout::new(250, move || {
                rt2.emit(crate::render_dispatcher::RenderRequest::auto(crate::render_dispatcher::RenderCause::SizeChanged));
            }));
        })
    };

    let width_px_state = props.width_px.clone();
    let height_px_state = props.height_px.clone();

    let width_raw = use_state(|| width_px_state.to_string());
    let height_raw = use_state(|| height_px_state.to_string());
    let error_msg = use_state(|| None::<String>);

    let ratios_for_orientation = |orientation: Orientation| -> &'static [RatioSpec] {
        match orientation {
            Orientation::Square => SQUARE_RATIOS,
            Orientation::Portrait => PORTRAIT_RATIOS,
            Orientation::Landscape => LANDSCAPE_RATIOS,
        }
    };

    let enforce_bounds = |w: u32, h: u32| -> Result<(u32, u32), String> {
        if w < MIN_SIZE || w > MAX_SIZE || h < MIN_SIZE || h > MAX_SIZE {
            return Err(format!("Range {}..{} px", MIN_SIZE, MAX_SIZE));
        }
        Ok((w, h))
    };

    let set_dimensions = {
        let width_px = width_px_state.clone();
        let height_px = height_px_state.clone();
        let width_raw = width_raw.clone();
        let height_raw = height_raw.clone();
        let schedule_render = schedule_render.clone();
        move |w: u32, h: u32| {
            let mut changed = false;
            if *width_px != w {
                width_px.set(w);
                changed = true;
            }
            if *height_px != h {
                height_px.set(h);
                changed = true;
            }
            width_raw.set(w.to_string());
            height_raw.set(h.to_string());
            if changed {
                schedule_render.emit(());
            }
        }
    };

    let compute_from_long_edge = |orientation: Orientation, ratio: RatioSpec, long_edge: u32| -> (u32, u32) {
        let (rw, rh) = (ratio.width as f64, ratio.height as f64);
        match orientation {
            Orientation::Square => (long_edge, long_edge),
            Orientation::Portrait => {
                let h = long_edge;
                let w = ((h as f64) * (rw / rh)).round() as u32;
                (w, h)
            }
            Orientation::Landscape => {
                let w = long_edge;
                let h = ((w as f64) * (rh / rw)).round() as u32;
                (w, h)
            }
        }
    };

    let on_orientation_change = {
        let orientation = props.orientation.clone();
        let aspect_value = props.aspect_value.clone();
        let ratios_for_orientation = ratios_for_orientation.clone();
        let enforce_bounds = enforce_bounds.clone();
        let set_dimensions = set_dimensions.clone();
        let error_msg = error_msg.clone();
        let width_px = width_px_state.clone();
        let height_px = height_px_state.clone();
        Callback::from(move |e: Event| {
            if let Some(sel) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                let val = sel.value();
                let new_orientation = match val.as_str() {
                    "square" => Orientation::Square,
                    "portrait" => Orientation::Portrait,
                    _ => Orientation::Landscape,
                };
                orientation.set(new_orientation);
                let allowed = ratios_for_orientation(new_orientation);
                let current_value = (*aspect_value).clone();
                let mut ratio = ratio_from_value(&current_value);
                if !allowed.iter().any(|r| r.value == ratio.value) {
                    if let Some(first) = allowed.first() {
                        ratio = *first;
                        aspect_value.set(first.value.to_string());
                    } else {
                        ratio = RATIO_SQUARE;
                        aspect_value.set(RATIO_SQUARE.value.to_string());
                    }
                }
                let long_edge = match new_orientation {
                    Orientation::Square => (*width_px).max(*height_px),
                    Orientation::Portrait => (*width_px).max(*height_px),
                    Orientation::Landscape => (*width_px).max(*height_px),
                }
                .clamp(MIN_SIZE, MAX_SIZE);
                let (w, h) = compute_from_long_edge(new_orientation, ratio, long_edge);
                match enforce_bounds(w, h) {
                    Ok((wf, hf)) => {
                        error_msg.set(None);
                        set_dimensions(wf, hf);
                    }
                    Err(msg) => error_msg.set(Some(msg)),
                }
            }
        })
    };

    let on_aspect_change = {
        let aspect_value = props.aspect_value.clone();
        let orientation = props.orientation.clone();
        let enforce_bounds = enforce_bounds.clone();
        let set_dimensions = set_dimensions.clone();
        let error_msg = error_msg.clone();
        let width_px = width_px_state.clone();
        let height_px = height_px_state.clone();
        Callback::from(move |e: Event| {
            if let Some(sel) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                let val = sel.value();
                let new_ratio = ratio_from_value(val.as_str());
                aspect_value.set(val);
                let ori = *orientation;
                let long_edge = match ori {
                    Orientation::Square => (*width_px).max(*height_px),
                    Orientation::Portrait => (*height_px).max(*width_px),
                    Orientation::Landscape => (*width_px).max(*height_px),
                }
                .clamp(MIN_SIZE, MAX_SIZE);
                let (w, h) = compute_from_long_edge(ori, new_ratio, long_edge);
                match enforce_bounds(w, h) {
                    Ok((wf, hf)) => {
                        error_msg.set(None);
                        set_dimensions(wf, hf);
                    }
                    Err(msg) => error_msg.set(Some(msg)),
                }
            }
        })
    };

    let on_width_input = {
        let aspect_value = props.aspect_value.clone();
        let orientation = props.orientation.clone();
        let enforce_bounds = enforce_bounds.clone();
        let set_dimensions = set_dimensions.clone();
        let error_msg = error_msg.clone();
        let ratio_locked = props.ratio_locked.clone();
        let height_px = height_px_state.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let raw = inp.value();
                match crate::scale_validation::validate_scale(&raw, MIN_SIZE, MAX_SIZE) {
                    Ok(w) => {
                        if *ratio_locked {
                            let ratio = ratio_from_value(&*aspect_value);
                            let (w_new, h_new) = compute_from_width(*orientation, ratio, w);
                            match enforce_bounds(w_new, h_new) {
                                Ok((wf, hf)) => {
                                    error_msg.set(None);
                                    set_dimensions(wf, hf);
                                }
                                Err(msg) => error_msg.set(Some(msg)),
                            }
                        } else {
                            error_msg.set(None);
                            set_dimensions(w, *height_px);
                        }
                    }
                    Err(err) => {
                        let msg = match err {
                            crate::scale_validation::ScaleValidationError::Empty => "Enter a size".to_string(),
                            crate::scale_validation::ScaleValidationError::NonNumeric => "Invalid number".to_string(),
                            crate::scale_validation::ScaleValidationError::OutOfRange(_, _) => format!("Range {}..{} px", MIN_SIZE, MAX_SIZE),
                        };
                        error_msg.set(Some(msg));
                    }
                }
            }
        })
    };
    let on_height_input = {
        let aspect_value = props.aspect_value.clone();
        let orientation = props.orientation.clone();
        let enforce_bounds = enforce_bounds.clone();
        let set_dimensions = set_dimensions.clone();
        let error_msg = error_msg.clone();
        let ratio_locked = props.ratio_locked.clone();
        let width_px = width_px_state.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let raw = inp.value();
                match crate::scale_validation::validate_scale(&raw, MIN_SIZE, MAX_SIZE) {
                    Ok(h) => {
                        if *ratio_locked {
                            let ratio = ratio_from_value(&*aspect_value);
                            let (w_new, h_new) = compute_from_height(*orientation, ratio, h);
                            match enforce_bounds(w_new, h_new) {
                                Ok((wf, hf)) => {
                                    error_msg.set(None);
                                    set_dimensions(wf, hf);
                                }
                                Err(msg) => error_msg.set(Some(msg)),
                            }
                        } else {
                            error_msg.set(None);
                            set_dimensions(*width_px, h);
                        }
                    }
                    Err(err) => {
                        let msg = match err {
                            crate::scale_validation::ScaleValidationError::Empty => "Enter a size".to_string(),
                            crate::scale_validation::ScaleValidationError::NonNumeric => "Invalid number".to_string(),
                            crate::scale_validation::ScaleValidationError::OutOfRange(_, _) => format!("Range {}..{} px", MIN_SIZE, MAX_SIZE),
                        };
                        error_msg.set(Some(msg));
                    }
                }
            }
        })
    };

    let on_preset = {
        let orientation = props.orientation.clone();
        let aspect_value = props.aspect_value.clone();
        let compute_from_long_edge = compute_from_long_edge.clone();
        let enforce_bounds = enforce_bounds.clone();
        let set_dimensions = set_dimensions.clone();
        let error_msg = error_msg.clone();
        Callback::from(move |e: Event| {
            if let Some(sel) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                if let Ok(px) = sel.value().parse::<u32>() {
                    let ratio = ratio_from_value(&*aspect_value);
                    let (w, h) = compute_from_long_edge(*orientation, ratio, px);
                    match enforce_bounds(w, h) {
                        Ok((wf, hf)) => {
                            error_msg.set(None);
                            set_dimensions(wf, hf);
                        }
                        Err(msg) => error_msg.set(Some(msg)),
                    }
                }
            }
        })
    };

    let on_toggle_checkerboard = {
        let checker = props.checkerboard.clone();
        Callback::from(move |_| checker.set(!*checker))
    };

    let allowed_ratios = ratios_for_orientation(*props.orientation);
    let current_long_edge = match *props.orientation {
        Orientation::Square => (*props.width_px).max(*props.height_px),
        Orientation::Portrait => (*props.height_px).max(*props.width_px),
        Orientation::Landscape => (*props.width_px).max(*props.height_px),
    };

    html! {
        <section class="panel-section" data-testid="canvas-settings" aria-labelledby="canvas-settings-label">
            <header id="canvas-settings-label" class="section-heading">{"Canvas"}</header>

            <div class="controls-group" role="group" aria-label="Canvas orientation">
                <label class="label" for="canvas-orientation-select">{"Orientation"}</label>
                <select id="canvas-orientation-select" class="input input--select" data-testid="canvas-orientation-select" aria-label="Canvas orientation" onchange={on_orientation_change}>
                    <option value="square" selected={*props.orientation == Orientation::Square}>{"Square"}</option>
                    <option value="portrait" selected={*props.orientation == Orientation::Portrait}>{"Portrait"}</option>
                    <option value="landscape" selected={*props.orientation == Orientation::Landscape}>{"Landscape"}</option>
                </select>
            </div>

            <div class="controls-group" role="group" aria-label="Aspect ratio">
                <label class="label" for="canvas-aspect-select">{"Aspect"}</label>
                <select id="canvas-aspect-select" class="input input--select" data-testid="canvas-aspect-select" aria-label="Canvas aspect ratio" onchange={on_aspect_change}>
                    { for allowed_ratios.iter().map(|r| html!{
                        <option value={r.value} selected={*props.aspect_value == r.value}>{ r.label }</option>
                    }) }
                </select>
            </div>

            <div class="controls-group" role="group" aria-label="Canvas size presets">
                <label class="label" for="canvas-size-select">{"Preset"}</label>
                <select id="canvas-size-select" class="input input--select" onchange={on_preset} data-testid="canvas-size-select" aria-label="Canvas size preset">
                    { for PRESETS.iter().map(|px| html!{ <option value={px.to_string()} selected={*px == current_long_edge}>{ format!("{} px", px) }</option> }) }
                </select>
            </div>

            <div class="controls-group" role="group" aria-label="Canvas dimensions">
                <label class="label">{"Width"}</label>
                <input class={classes!("input","input--numeric", if error_msg.is_some(){"input--invalid"} else {""})} type="text" value={(*width_raw).clone()} oninput={on_width_input} aria-label="Canvas width (px)" aria-invalid={error_msg.is_some().to_string()} placeholder={format!("{}..{}", MIN_SIZE, MAX_SIZE)} />
                <label class="label">{"Height"}</label>
                <input class={classes!("input","input--numeric", if error_msg.is_some(){"input--invalid"} else {""})} type="text" value={(*height_raw).clone()} oninput={on_height_input} aria-label="Canvas height (px)" aria-invalid={error_msg.is_some().to_string()} placeholder={format!("{}..{}", MIN_SIZE, MAX_SIZE)} />
                { if let Some(msg) = error_msg.as_ref() { html!{ <span class="field-error visible" role="status" aria-live="polite">{msg}</span> } } else { html!{} } }
            </div>

            <div class="controls-group" role="group" aria-label="Canvas options">
                <label class="row items-center gap-2">
                    <input type="checkbox" checked={*props.checkerboard} onclick={on_toggle_checkerboard} data-testid="canvas-checkerboard" />
                    <span class="label">{"Checkerboard background"}</span>
                </label>
                <span class="hint">{"Canvas renders at the selected aspect; width and height are preserved."}</span>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_sorted() {
        assert!(PRESETS.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn resizes_landscape_from_long_edge() {
        let (w, h) = compute_from_long_edge(Orientation::Landscape, RATIO_16_9, 1920);
        assert_eq!((w, h), (1920, 1080));
    }

    #[test]
    fn resizes_portrait_golden_ratio() {
        let (w, h) = compute_from_long_edge(Orientation::Portrait, RATIO_GOLDEN_TALL, 1000);
        assert_eq!((w, h), (618, 1000));
    }

    #[test]
    fn resizes_square_preset() {
        let (w, h) = compute_from_long_edge(Orientation::Square, RATIO_SQUARE, 1024);
        assert_eq!((w, h), (1024, 1024));
    }

    #[test]
    fn preset_scaling_portrait_4_5_with_256_long_edge() {
        let (w, h) = compute_from_long_edge(Orientation::Portrait, RATIO_4_5, 256);
        assert_eq!((w, h), (205, 256));
    }

    #[test]
    fn preset_scaling_landscape_3_2_with_1024_long_edge() {
        let (w, h) = compute_from_long_edge(Orientation::Landscape, RATIO_3_2, 1024);
        assert_eq!((w, h), (1024, 683));
    }

    #[test]
    fn preset_scaling_landscape_16_9_with_128_long_edge() {
        let (w, h) = compute_from_long_edge(Orientation::Landscape, RATIO_16_9, 128);
        assert_eq!((w, h), (128, 72));
    }
}
