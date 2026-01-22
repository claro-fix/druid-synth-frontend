use south_north::color::harmony::{assess_readability, Oklch as SnOklch, Readability};
use south_north::style::Color;
use std::rc::Rc;
use yew::prelude::*;

use crate::color_utils::{
    color_to_hex_rgba, color_to_hsl, color_to_oklch, harmony_colors, hsl_to_color, oklch_to_color, parse_hex_to_color, wrap_hue_deg, HarmonyKind, HslColor,
    OklchColor,
};
use crate::components::color_strip::ColorStrip;
use crate::components::color_strip_store::{harmony_seed_from_color, use_color_strip_store};

#[derive(Clone, Default, PartialEq)]
struct FieldErrors {
    hex: Option<String>,
    rgb: Option<String>,
    hsl: Option<String>,
    oklch: Option<String>,
}
#[derive(Clone, Copy, PartialEq)]
enum PickerMode {
    Picker,
    Swatch,
}

#[derive(Properties, PartialEq)]
pub struct ColorPickerProps {
    pub color: Color,
    pub on_change: Callback<Color>,
    #[prop_or_default]
    pub on_close: Callback<()>,
}

#[function_component(ColorPicker)]
pub fn color_picker(props: &ColorPickerProps) -> Html {
    let store = use_color_strip_store();
    // Seed picker with the chip color when it differs from the strip seed; otherwise use the latest strip entry.
    let initial_color =
        store.as_ref().and_then(|s| s.strip.last().copied()).map(|last| if last == props.color { last } else { props.color }).unwrap_or(props.color);

    let current_color = use_state(|| initial_color);
    let hue = use_state(|| color_to_oklch(initial_color).h_deg);
    let l_val = use_state(|| color_to_oklch(initial_color).l);
    let c_val = use_state(|| color_to_oklch(initial_color).c.min(0.4));
    let mode = use_state(|| PickerMode::Picker);
    let harmony_kind = use_state(|| HarmonyKind::Monochrome);

    let hex_input = use_state(|| color_to_hex_rgba(initial_color));
    let rgb_inputs = use_state(|| rgb_strings(initial_color));
    let hsl_inputs = use_state(|| hsl_strings(initial_color));
    let oklch_inputs = use_state(|| oklch_strings(initial_color));
    let field_errors = use_state(FieldErrors::default);

    let set_from_color: Rc<dyn Fn(Color)> = {
        let hue = hue.clone();
        let l_val = l_val.clone();
        let c_val = c_val.clone();
        let hex_input = hex_input.clone();
        let rgb_inputs = rgb_inputs.clone();
        let hsl_inputs = hsl_inputs.clone();
        let oklch_inputs = oklch_inputs.clone();
        let current_color = current_color.clone();
        Rc::new(move |color: Color| {
            let ok = color_to_oklch(color);
            // Preserve existing hue when chroma is effectively zero to avoid collapsing hue to 0 for neutrals.
            if ok.c > 1e-4 {
                hue.set(ok.h_deg);
            }
            l_val.set(ok.l);
            c_val.set(ok.c.min(0.4));
            hex_input.set(color_to_hex_rgba(color));
            rgb_inputs.set(rgb_strings(color));
            hsl_inputs.set(hsl_strings(color));
            oklch_inputs.set(oklch_strings(color));
            current_color.set(color);
        })
    };

    {
        let set_from_color = set_from_color.clone();
        let first_sync = use_mut_ref(|| true);
        use_effect_with(props.color, move |color| {
            if *first_sync.borrow() {
                *first_sync.borrow_mut() = false;
            } else {
                set_from_color(*color);
            }
            || ()
        });
    }

    let apply_color = {
        let on_change = props.on_change.clone();
        let set_from_color = set_from_color.clone();
        Callback::from(move |new_color: Color| {
            set_from_color(new_color);
            on_change.emit(new_color);
        })
    };

    let update_from_oklch = {
        let hue = hue.clone();
        let l_val = l_val.clone();
        let c_val = c_val.clone();
        let apply_color = apply_color.clone();
        Callback::from(move |(l, c, h_deg): (f32, f32, f32)| {
            let ok = OklchColor { l: clamp_l(l), c: clamp_c(c), h_deg: wrap_hue_deg(h_deg), a: 1.0 };
            hue.set(ok.h_deg);
            l_val.set(ok.l);
            c_val.set(ok.c);
            apply_color.emit(oklch_to_color(ok));
        })
    };

    let on_hue_change = {
        let update_from_oklch = update_from_oklch.clone();
        let l_val = l_val.clone();
        let c_val = c_val.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(v) = inp.value().parse::<f32>() {
                    update_from_oklch.emit((*l_val, *c_val, wrap_hue_deg(v)));
                }
            }
        })
    };

    let on_l_slider = {
        let update_from_oklch = update_from_oklch.clone();
        let c_val = c_val.clone();
        let hue = hue.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(v) = inp.value().parse::<f32>() {
                    update_from_oklch.emit((clamp_l(v), *c_val, *hue));
                }
            }
        })
    };

    let on_c_slider = {
        let update_from_oklch = update_from_oklch.clone();
        let l_val = l_val.clone();
        let hue = hue.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(v) = inp.value().parse::<f32>() {
                    update_from_oklch.emit((*l_val, clamp_c(v), *hue));
                }
            }
        })
    };

    let on_hex_blur = {
        let apply_color = apply_color.clone();
        let hex_input = hex_input.clone();
        let field_errors = field_errors.clone();
        Callback::from(move |e: FocusEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let val = inp.value();
                if let Some(c) = parse_hex_to_color(&val) {
                    apply_color.emit(c);
                    let mut next = (*field_errors).clone();
                    next.hex = None;
                    field_errors.set(next);
                } else {
                    let mut next = (*field_errors).clone();
                    next.hex = Some("Invalid hex".to_string());
                    field_errors.set(next);
                    hex_input.set(val);
                }
            }
        })
    };

    let on_hex_input = {
        let hex_input = hex_input.clone();
        let field_errors = field_errors.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                hex_input.set(inp.value());
                let mut next = (*field_errors).clone();
                next.hex = None;
                field_errors.set(next);
            }
        })
    };

    let on_rgb_blur = {
        let apply_color = apply_color.clone();
        let rgb_inputs = rgb_inputs.clone();
        let current_color = current_color.clone();
        let field_errors = field_errors.clone();
        Callback::from(move |_e: FocusEvent| {
            let vals = rgb_inputs.iter().map(|s| s.parse::<u8>()).collect::<Vec<_>>();
            if vals.len() == 3 && vals.iter().all(|v| v.is_ok()) {
                let r = vals[0].as_ref().unwrap().clone();
                let g = vals[1].as_ref().unwrap().clone();
                let b = vals[2].as_ref().unwrap().clone();
                apply_color.emit(Color::from_srgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, current_color.a));
                let mut next = (*field_errors).clone();
                next.rgb = None;
                field_errors.set(next);
            } else {
                let mut next = (*field_errors).clone();
                next.rgb = Some("RGB must be 0-255".to_string());
                field_errors.set(next);
            }
            // no reset to allow inline correction; use on_focusout to re-sync after change
        })
    };

    let on_rgb_input = {
        let rgb_inputs = rgb_inputs.clone();
        let field_errors = field_errors.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let name = inp.name();
                let mut vals = (*rgb_inputs).clone();
                match name.as_str() {
                    "r" => vals[0] = inp.value(),
                    "g" => vals[1] = inp.value(),
                    "b" => vals[2] = inp.value(),
                    _ => {}
                }
                rgb_inputs.set(vals);
                let mut next = (*field_errors).clone();
                next.rgb = None;
                field_errors.set(next);
            }
        })
    };

    let on_hsl_blur = {
        let apply_color = apply_color.clone();
        let hsl_inputs = hsl_inputs.clone();
        let current_color = current_color.clone();
        let field_errors = field_errors.clone();
        Callback::from(move |_e: FocusEvent| {
            let vals = hsl_inputs.iter().map(|s| s.parse::<f32>()).collect::<Vec<_>>();
            if vals.len() == 3 && vals.iter().all(|v| v.is_ok()) {
                let h_raw = vals[0].as_ref().unwrap().clone();
                let s_raw = vals[1].as_ref().unwrap().clone();
                let l_raw = vals[2].as_ref().unwrap().clone();
                let in_range = (0.0..=360.0).contains(&h_raw) && (0.0..=100.0).contains(&s_raw) && (0.0..=100.0).contains(&l_raw);
                if !in_range {
                    let mut next = (*field_errors).clone();
                    next.hsl = Some("HSL must be H 0-360, S/L 0-100".to_string());
                    field_errors.set(next);
                    return;
                }
                let h = wrap_hue_deg(h_raw);
                let s = clamp01(s_raw / 100.0);
                let l = clamp01(l_raw / 100.0);
                apply_color.emit(hsl_to_color(HslColor { h_deg: h, s, l, a: current_color.a }));
                let mut next = (*field_errors).clone();
                next.hsl = None;
                field_errors.set(next);
            } else {
                let mut next = (*field_errors).clone();
                next.hsl = Some("HSL must be H 0-360, S/L 0-100".to_string());
                field_errors.set(next);
            }
        })
    };

    let on_hsl_input = {
        let hsl_inputs = hsl_inputs.clone();
        let field_errors = field_errors.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let name = inp.name();
                let mut vals = (*hsl_inputs).clone();
                match name.as_str() {
                    "h" => vals[0] = inp.value(),
                    "s" => vals[1] = inp.value(),
                    "l" => vals[2] = inp.value(),
                    _ => {}
                }
                hsl_inputs.set(vals);
                let mut next = (*field_errors).clone();
                next.hsl = None;
                field_errors.set(next);
            }
        })
    };

    let on_oklch_blur = {
        let apply_color = apply_color.clone();
        let oklch_inputs = oklch_inputs.clone();
        let current_color = current_color.clone();
        let field_errors = field_errors.clone();
        Callback::from(move |_e: FocusEvent| {
            let vals = oklch_inputs.iter().map(|s| s.parse::<f32>()).collect::<Vec<_>>();
            if vals.len() == 3 && vals.iter().all(|v| v.is_ok()) {
                let l_raw = vals[0].as_ref().unwrap().clone();
                let c_raw = vals[1].as_ref().unwrap().clone();
                let h_raw = vals[2].as_ref().unwrap().clone();
                let in_range = (0.0..=1.0).contains(&l_raw) && (0.0..=0.4).contains(&c_raw) && (0.0..=360.0).contains(&h_raw);
                if !in_range {
                    let mut next = (*field_errors).clone();
                    next.oklch = Some("OKLCH must be L 0-1, C 0-0.4, h 0-360".to_string());
                    field_errors.set(next);
                    return;
                }
                let l = clamp_l(l_raw);
                let c = clamp_c(c_raw);
                let h = wrap_hue_deg(h_raw);
                apply_color.emit(oklch_to_color(OklchColor { l, c, h_deg: h, a: current_color.a }));
                let mut next = (*field_errors).clone();
                next.oklch = None;
                field_errors.set(next);
            } else {
                let mut next = (*field_errors).clone();
                next.oklch = Some("OKLCH must be L 0-1, C 0-0.4, h 0-360".to_string());
                field_errors.set(next);
            }
        })
    };

    let on_oklch_input = {
        let oklch_inputs = oklch_inputs.clone();
        let field_errors = field_errors.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let name = inp.name();
                let mut vals = (*oklch_inputs).clone();
                match name.as_str() {
                    "l" => vals[0] = inp.value(),
                    "c" => vals[1] = inp.value(),
                    "h" => vals[2] = inp.value(),
                    _ => {}
                }
                oklch_inputs.set(vals);
                let mut next = (*field_errors).clone();
                next.oklch = None;
                field_errors.set(next);
            }
        })
    };

    let append_to_strip = {
        let store = store.clone();
        Callback::from(move |color: Color| {
            if let Some(store) = &store {
                store.append.emit(color);
            }
        })
    };

    let on_apply = {
        let append = append_to_strip.clone();
        let on_change = props.on_change.clone();
        let current_color = current_color.clone();
        Callback::from(move |_| {
            let color = *current_color;
            append.emit(color);
            on_change.emit(color);
        })
    };

    let on_close = {
        let append = append_to_strip.clone();
        let on_close = props.on_close.clone();
        let on_change = props.on_change.clone();
        let current_color = current_color.clone();
        Callback::from(move |_| {
            let color = *current_color;
            append.emit(color);
            on_change.emit(color);
            on_close.emit(());
        })
    };

    let on_copy_hex = {
        let append = append_to_strip.clone();
        let hex_input = hex_input.clone();
        let current_color = current_color.clone();
        Callback::from(move |_| {
            let color = *current_color;
            let hex = color_to_hex_rgba(color);
            hex_input.set(hex.clone());
            append.emit(color);
            #[cfg(target_arch = "wasm32")]
            if let Some(win) = web_sys::window() {
                let clipboard = win.navigator().clipboard();
                // Best-effort clipboard copy; ignore errors to avoid blocking UI.
                let _ = clipboard.write_text(&hex);
            }
        })
    };

    let on_reset = {
        let set_from_color = set_from_color.clone();
        let on_change = props.on_change.clone();
        let seed = initial_color;
        Callback::from(move |_| {
            set_from_color(seed);
            on_change.emit(seed);
        })
    };

    let to_picker = {
        let mode = mode.clone();
        Rc::new(move || mode.set(PickerMode::Picker))
    };

    let open_swatch_view = {
        let mode = mode.clone();
        Callback::from(move |_| mode.set(PickerMode::Swatch))
    };

    let back_to_picker = {
        let to_picker = to_picker.clone();
        Callback::from(move |_| to_picker())
    };

    let on_pick_strip = {
        let apply_color = apply_color.clone();
        Callback::from(move |color: Color| apply_color.emit(color))
    };

    let on_harmony_change = {
        let harmony_kind = harmony_kind.clone();
        Callback::from(move |e: Event| {
            if let Some(sel) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                match sel.value().as_str() {
                    "complementary" => harmony_kind.set(HarmonyKind::Complementary),
                    "split" => harmony_kind.set(HarmonyKind::Split),
                    "triadic" => harmony_kind.set(HarmonyKind::Triadic),
                    "tetradic" => harmony_kind.set(HarmonyKind::Tetradic),
                    "analogous" => harmony_kind.set(HarmonyKind::Analogous),
                    "monochrome" => harmony_kind.set(HarmonyKind::Monochrome),
                    _ => {}
                }
            }
        })
    };

    // Keep swatch harmonies centered on the currently selected color (no extra seed offset).
    let harmony_seed_deg = 0.0;
    let harmony_swatches = harmony_colors(*current_color, *harmony_kind, harmony_seed_deg, 30.0);

    let current_ok = color_to_oklch(*current_color);
    let clamped = current_ok.c >= 0.399;
    let (readability, tone_label) = readability_for_color(*current_color);

    let aria_value_text = format!("L {:.3}, C {:.3}, Hue {:.1}", *l_val, *c_val, *hue);

    let hex_err = field_errors.hex.clone();
    let rgb_err = field_errors.rgb.clone();
    let hsl_err = field_errors.hsl.clone();
    let oklch_err = field_errors.oklch.clone();

    let hex_err_id = hex_err.as_ref().map(|_| "hex-error".to_string());
    let rgb_err_id = rgb_err.as_ref().map(|_| "rgb-error".to_string());
    let hsl_err_id = hsl_err.as_ref().map(|_| "hsl-error".to_string());
    let oklch_err_id = oklch_err.as_ref().map(|_| "oklch-error".to_string());

    let hex_invalid = hex_err.is_some();
    let rgb_invalid = rgb_err.is_some();
    let hsl_invalid = hsl_err.is_some();
    let oklch_invalid = oklch_err.is_some();

    html! {
        <div class="color-picker" data-testid="color-picker">
            if *mode == PickerMode::Picker {
                <div class="stack-3">
                    <div class="row items-center justify-between">
                        <span class="text-label">{"Lightness / Chroma (OKLCH)"}</span>
                        <span class="caption text-dim">{"L 0–1 · C 0–0.4"}</span>
                    </div>
                    <label class="field" aria-label="Lightness slider">
                        <span class="caption">{"Lightness (L)"}</span>
                        <input
                            type="range"
                            min="0"
                            max="1"
                            step="0.01"
                            value={format!("{:.3}", *l_val)}
                            oninput={on_l_slider}
                            aria-label="Lightness"
                            data-testid="oklch-l-slider"
                        />
                        <span class="caption text-dim">{format!("{:.3}", *l_val)}</span>
                    </label>
                    <label class="field" aria-label="Chroma slider">
                        <span class="caption">{"Chroma (C)"}</span>
                        <input
                            type="range"
                            min="0"
                            max="0.4"
                            step="0.01"
                            value={format!("{:.3}", *c_val)}
                            oninput={on_c_slider}
                            aria-label="Chroma"
                            data-testid="oklch-c-slider"
                        />
                        <span class="caption text-dim">{format!("{:.3}", *c_val)}</span>
                    </label>
                    <span class="caption text-dim">{"Use sliders to set L and C; Hue below."}</span>
                </div>
                <div class="picker-hue">
                    <div class="picker-hue__track">
                        <input
                            type="range"
                            min="0"
                            max="360"
                            step="1"
                            value={format!("{:.1}", *hue)}
                            class="slider"
                            role="slider"
                            aria-label="Hue"
                            data-testid="hue-slider"
                            oninput={on_hue_change}
                        />
                        <div class="picker-hue__thumb" style={format!("left:{:.2}%;", (*hue / 360.0) * 100.0)}></div>
                    </div>
                </div>
                <div class="picker-fields grid">
                    <label class="field">
                        <span class="caption">{"HEX"}</span>
                        <input
                            data-testid="hex-input"
                            aria-label="Hex color"
                            aria-invalid={hex_invalid.to_string()}
                            aria-describedby={hex_err_id.clone()}
                            value={(*hex_input).clone()}
                            oninput={on_hex_input}
                            onblur={on_hex_blur}
                        />
                        {
                            if let Some(msg) = hex_err {
                                html! { <span class="field-error" id="hex-error" role="status" aria-live="polite" data-testid="hex-error">{msg}</span> }
                            } else {
                                html! {}
                            }
                        }
                    </label>
                    <label class="field">
                        <span class="caption">{"RGB"}</span>
                        <div class="row gap-1">
                            <input
                                name="r"
                                data-testid="rgb-r"
                                aria-label="Red"
                                aria-invalid={rgb_invalid.to_string()}
                                aria-describedby={rgb_err_id.clone()}
                                value={rgb_inputs[0].clone()}
                                oninput={on_rgb_input.clone()}
                                onblur={on_rgb_blur.clone()}
                            />
                            <input
                                name="g"
                                data-testid="rgb-g"
                                aria-label="Green"
                                aria-invalid={rgb_invalid.to_string()}
                                aria-describedby={rgb_err_id.clone()}
                                value={rgb_inputs[1].clone()}
                                oninput={on_rgb_input.clone()}
                                onblur={on_rgb_blur.clone()}
                            />
                            <input
                                name="b"
                                data-testid="rgb-b"
                                aria-label="Blue"
                                aria-invalid={rgb_invalid.to_string()}
                                aria-describedby={rgb_err_id.clone()}
                                value={rgb_inputs[2].clone()}
                                oninput={on_rgb_input}
                                onblur={on_rgb_blur}
                            />
                        </div>
                        {
                            if let Some(msg) = rgb_err {
                                html! { <span class="field-error" id="rgb-error" role="status" aria-live="polite" data-testid="rgb-error">{msg}</span> }
                            } else {
                                html! {}
                            }
                        }
                    </label>
                    <label class="field">
                        <span class="caption">{"HSL"}</span>
                        <div class="row gap-1">
                            <input
                                name="h"
                                data-testid="hsl-h"
                                aria-label="Hue"
                                aria-invalid={hsl_invalid.to_string()}
                                aria-describedby={hsl_err_id.clone()}
                                value={hsl_inputs[0].clone()}
                                oninput={on_hsl_input.clone()}
                                onblur={on_hsl_blur.clone()}
                            />
                            <input
                                name="s"
                                data-testid="hsl-s"
                                aria-label="Saturation"
                                aria-invalid={hsl_invalid.to_string()}
                                aria-describedby={hsl_err_id.clone()}
                                value={hsl_inputs[1].clone()}
                                oninput={on_hsl_input.clone()}
                                onblur={on_hsl_blur.clone()}
                            />
                            <input
                                name="l"
                                data-testid="hsl-l"
                                aria-label="Lightness"
                                aria-invalid={hsl_invalid.to_string()}
                                aria-describedby={hsl_err_id.clone()}
                                value={hsl_inputs[2].clone()}
                                oninput={on_hsl_input}
                                onblur={on_hsl_blur}
                            />
                        </div>
                        {
                            if let Some(msg) = hsl_err {
                                html! { <span class="field-error" id="hsl-error" role="status" aria-live="polite" data-testid="hsl-error">{msg}</span> }
                            } else {
                                html! {}
                            }
                        }
                    </label>
                    <label class="field">
                        <span class="caption">{"OKLCH"}</span>
                        <div class="row gap-1">
                            <input
                                name="l"
                                data-testid="oklch-l"
                                aria-label="OKLCH L"
                                aria-invalid={oklch_invalid.to_string()}
                                aria-describedby={oklch_err_id.clone()}
                                value={oklch_inputs[0].clone()}
                                oninput={on_oklch_input.clone()}
                                onblur={on_oklch_blur.clone()}
                            />
                            <input
                                name="c"
                                data-testid="oklch-c"
                                aria-label="OKLCH C"
                                aria-invalid={oklch_invalid.to_string()}
                                aria-describedby={oklch_err_id.clone()}
                                value={oklch_inputs[1].clone()}
                                oninput={on_oklch_input.clone()}
                                onblur={on_oklch_blur.clone()}
                            />
                            <input
                                name="h"
                                data-testid="oklch-h"
                                aria-label="OKLCH h"
                                aria-invalid={oklch_invalid.to_string()}
                                aria-describedby={oklch_err_id.clone()}
                                value={oklch_inputs[2].clone()}
                                oninput={on_oklch_input}
                                onblur={on_oklch_blur}
                            />
                        </div>
                        {
                            if let Some(msg) = oklch_err {
                                html! { <span class="field-error" id="oklch-error" role="status" aria-live="polite" data-testid="oklch-error">{msg}</span> }
                            } else {
                                html! {}
                            }
                        }
                    </label>
                </div>
                <div class="picker-meta row gap-2 wrap" data-testid="picker-meta">
                    <span class={classes!("badge", if clamped { "badge-warn" } else { "badge-muted" })}>
                        { if clamped { "Clamped" } else { "In gamut" } }
                    </span>
                    <span class={classes!("badge", if readability.passes_any() { "badge-ok" } else { "badge-warn" })}>
                        {format!("Contrast {:.2}:1 · {}", readability.contrast, tone_label)}
                    </span>
                </div>
                <div class="picker-actions row gap-2 wrap" data-testid="picker-actions">
                    <button class="btn" type="button" data-testid="picker-copy-hex" onclick={on_copy_hex}>{"Copy HEX"}</button>
                    <button class="btn" type="button" data-testid="picker-reset" onclick={on_reset}>{"Reset"}</button>
                    <div class="spacer"></div>
                    <button class="btn" type="button" data-testid="picker-swatch-view" onclick={open_swatch_view.clone()}>{"Swatches"}</button>
                    <button class="btn" type="button" data-testid="picker-close" onclick={on_close}>{"Close"}</button>
                    <button class="btn btn-primary" type="button" data-testid="picker-apply" onclick={on_apply}>{"Apply"}</button>
                </div>
            } else {
                <div class="swatch-view" data-testid="swatch-view">
                    <div class="swatch-view__header row items-center gap-3 wrap">
                        <div class="swatch-view__ref">
                            <span class="caption text-dim">{"Reference"}</span>
                            <div class="swatch-view__ref-chip" style={format!("background-color:{};", color_to_hex_rgba(*current_color))}></div>
                        </div>
                        <label class="field swatch-view__select">
                            <span class="caption text-dim">{"Harmony"}</span>
                            <select data-testid="harmony-select" value={harmony_kind_to_value(*harmony_kind)} onchange={on_harmony_change}>
                                <option value="complementary">{"Complementary"}</option>
                                <option value="split">{"Split"}</option>
                                <option value="triadic">{"Triadic"}</option>
                                <option value="tetradic">{"Tetradic"}</option>
                                <option value="analogous">{"Analogous"}</option>
                                <option value="monochrome">{"Monochrome"}</option>
                            </select>
                        </label>
                        <div class="spacer"></div>
                        <button class="btn" type="button" data-testid="back-to-picker" onclick={back_to_picker.clone()}>{"Back to picker"}</button>
                    </div>
                    <div class="swatch-view__grid">
                        { for harmony_swatches.iter().enumerate().map(|(idx, c)| {
                            let hex = color_to_hex_rgba(*c);
                            let on_apply = {
                                let apply_color = apply_color.clone();
                                let append = append_to_strip.clone();
                                let to_picker = to_picker.clone();
                                let color = *c;
                                Callback::from(move |_| {
                                    apply_color.emit(color);
                                    append.emit(color);
                                    to_picker();
                                })
                            };
                            html! {
                                <button
                                    type="button"
                                    class="swatch-view__item"
                                    style={format!("background-color:{};", hex)}
                                    aria-label={format!("Apply harmony swatch {}", idx + 1)}
                                    data-testid={format!("swatch-color-{}", idx)}
                                    onclick={on_apply}
                                >
                                    <span class="caption">{hex}</span>
                                </button>
                            }
                        }) }
                    </div>
                </div>
            }
            <ColorStrip
                class={Some("picker-strip".to_string())}
                aria_label={Some("Recent colors".to_string())}
                show_caption={true}
                show_remove={true}
                on_pick={Some(on_pick_strip)}
                testid_prefix={Some("colorstrip".to_string())}
            />
        </div>
    }
}

fn harmony_kind_to_value(kind: HarmonyKind) -> String {
    match kind {
        HarmonyKind::Complementary => "complementary".to_string(),
        HarmonyKind::Split => "split".to_string(),
        HarmonyKind::Triadic => "triadic".to_string(),
        HarmonyKind::Tetradic => "tetradic".to_string(),
        HarmonyKind::Analogous => "analogous".to_string(),
        HarmonyKind::Monochrome => "monochrome".to_string(),
    }
}

fn thumb_style(l: f32, c: f32) -> String {
    let x = (c / 0.4).clamp(0.0, 1.0) * 100.0;
    let y = (1.0 - l.clamp(0.0, 1.0)) * 100.0;
    format!("left:{:.1}%; top:{:.1}%;", x, y)
}

fn clamp_l(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

fn clamp_c(v: f32) -> f32 {
    v.clamp(0.0, 0.4)
}

fn clamp01(v: f32) -> f32 {
    if v.is_nan() {
        0.0
    } else {
        v.clamp(0.0, 1.0)
    }
}

fn rgb_strings(color: Color) -> [String; 3] {
    [format!("{}", (color.r * 255.0).round() as u8), format!("{}", (color.g * 255.0).round() as u8), format!("{}", (color.b * 255.0).round() as u8)]
}

fn hsl_strings(color: Color) -> [String; 3] {
    let hsl = color_to_hsl(color);
    [format!("{:.1}", hsl.h_deg), format!("{:.1}", hsl.s * 100.0), format!("{:.1}", hsl.l * 100.0)]
}

fn oklch_strings(color: Color) -> [String; 3] {
    let ok = color_to_oklch(color);
    [format!("{:.3}", ok.l), format!("{:.3}", ok.c.min(0.4)), format!("{:.1}", ok.h_deg)]
}

fn readability_for_color(color: Color) -> (Readability, &'static str) {
    let ok = color_to_oklch(color);
    let bg = SnOklch { l: ok.l, c: ok.c, h: ok.h_deg, a: ok.a };
    let white = SnOklch { l: 1.0, c: 0.0, h: 0.0, a: 1.0 };
    let black = SnOklch { l: 0.0, c: 0.0, h: 0.0, a: 1.0 };
    let read_light = assess_readability(white, bg);
    let read_dark = assess_readability(black, bg);
    if read_light.contrast >= read_dark.contrast {
        (read_light, "Light text")
    } else {
        (read_dark, "Dark text")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumb_position_maps_bounds() {
        let s = thumb_style(1.0, 0.0);
        assert!(s.contains("left:0.0%"));
        let s = thumb_style(0.0, 0.4);
        assert!(s.contains("left:100.0%"));
    }

    #[test]
    fn oklch_formatting() {
        let c = Color::from_srgb(0.2, 0.4, 0.6, 1.0);
        let ok = oklch_strings(c);
        assert_eq!(ok.len(), 3);
    }
}
