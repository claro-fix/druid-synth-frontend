use crate::style::Color;
use std::rc::Rc;
use wasm_bindgen::{Clamped, JsCast};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};
use yew::prelude::*;

use crate::color_utils::{
    color_to_hex_rgba, color_to_oklch, harmony_colors_oklch, max_in_gamut_chroma_at,
    oklch_to_color, parse_pasted_color_text, sample_gamut_boundary_across_lightness,
    wrap_hue_deg, HarmonyKind, OklchColor,
};
use crate::components::color_strip_store::{use_color_strip_store, COLOR_STRIP_CAPACITY};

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
    let initial_color =
        store.as_ref().and_then(|s| s.strip.last().copied()).map(|last| if last == props.color { last } else { props.color }).unwrap_or(props.color);

    let current_color = use_state(|| initial_color);
    let hue = use_state(|| color_to_oklch(initial_color).h_deg);
    let l_val = use_state(|| color_to_oklch(initial_color).l);
    let c_val = use_state(|| color_to_oklch(initial_color).c.min(0.4));
    let harmony_kind = use_state(|| HarmonyKind::Tonal);
    let harmony_spread = use_state(|| 0.08_f32);
    let harmony_count = use_state(|| 5_usize);
    let show_full_gamut = use_state(|| false);
    let oklch_inputs = use_state(|| oklch_strings(initial_color));
    let oklch_error = use_state(|| None::<String>);
    let plane_ref = use_node_ref();
    let plane_canvas_ref = use_node_ref();

    {
        let plane_canvas_ref = plane_canvas_ref.clone();
        use_effect_with((*hue, *show_full_gamut), move |(h, show_full)| {
            if let Some(canvas) = plane_canvas_ref.cast::<HtmlCanvasElement>() {
                draw_oklch_plane(&canvas, *h, *show_full);
            }
            || ()
        });
    }

    let set_from_color: Rc<dyn Fn(Color)> = {
        let hue = hue.clone();
        let l_val = l_val.clone();
        let c_val = c_val.clone();
        let oklch_inputs = oklch_inputs.clone();
        let oklch_error = oklch_error.clone();
        let current_color = current_color.clone();
        Rc::new(move |color: Color| {
            let ok = color_to_oklch(color);
            if ok.c > 1e-4 {
                hue.set(ok.h_deg);
            }
            l_val.set(ok.l);
            c_val.set(ok.c.min(0.4));
            oklch_inputs.set(oklch_strings(color));
            oklch_error.set(None);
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
        let set_from_color = set_from_color.clone();
        let on_change = props.on_change.clone();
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
        let l_val = l_val.clone();
        let c_val = c_val.clone();
        let update_from_oklch = update_from_oklch.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(v) = inp.value().parse::<f32>() {
                    let new_hue = wrap_hue_deg(v);
                    update_from_oklch.emit((*l_val, *c_val, new_hue));
                }
            }
        })
    };

    let update_from_plane = {
        let hue = hue.clone();
        let show_full_gamut = show_full_gamut.clone();
        let update_from_oklch = update_from_oklch.clone();
        let plane_ref = plane_ref.clone();
        Callback::from(move |e: MouseEvent| {
            if let Some(el) = plane_ref.cast::<web_sys::HtmlElement>() {
                let rect = el.get_bounding_client_rect();
                let width = rect.width().max(1.0);
                let height = rect.height().max(1.0);
                let x = (((e.client_x() as f64) - rect.left()) / width).clamp(0.0, 1.0) as f32;
                let y = (((e.client_y() as f64) - rect.top()) / height).clamp(0.0, 1.0) as f32;
                let l = clamp_l(1.0 - y);
                let raw_c = clamp_c(x * 0.4);
                let c = if *show_full_gamut {
                    raw_c
                } else {
                    raw_c.min(max_in_gamut_chroma_at(*hue, l))
                };
                update_from_oklch.emit((l, c, *hue));
            }
        })
    };

    let on_toggle_full_gamut = {
        let show_full_gamut = show_full_gamut.clone();
        Callback::from(move |_| show_full_gamut.set(!*show_full_gamut))
    };

    let on_plane_mousedown = {
        let update_from_plane = update_from_plane.clone();
        Callback::from(move |e: MouseEvent| {
            update_from_plane.emit(e);
        })
    };

    let on_plane_mousemove = {
        let update_from_plane = update_from_plane.clone();
        Callback::from(move |e: MouseEvent| {
            if e.buttons() > 0 {
                update_from_plane.emit(e);
            }
        })
    };

    let on_plane_keydown = {
        let hue = hue.clone();
        let l_val = l_val.clone();
        let c_val = c_val.clone();
        let update_from_oklch = update_from_oklch.clone();
        Callback::from(move |e: KeyboardEvent| {
            let mut l = *l_val;
            let mut c = *c_val;
            let step = if e.shift_key() { 0.04 } else { 0.02 };
            match e.key().as_str() {
                "ArrowUp" => l = clamp_l(l + step),
                "ArrowDown" => l = clamp_l(l - step),
                "ArrowRight" => c = clamp_c(c + step),
                "ArrowLeft" => c = clamp_c(c - step),
                _ => return,
            }
            e.prevent_default();
            update_from_oklch.emit((l, c, *hue));
        })
    };

    let on_oklch_input = {
        let oklch_inputs = oklch_inputs.clone();
        let oklch_error = oklch_error.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let mut vals = (*oklch_inputs).clone();
                match inp.name().as_str() {
                    "l" => vals[0] = inp.value(),
                    "c" => vals[1] = inp.value(),
                    "h" => vals[2] = inp.value(),
                    _ => {}
                }
                oklch_inputs.set(vals);
                oklch_error.set(None);
            }
        })
    };

    let on_oklch_blur = {
        let apply_color = apply_color.clone();
        let oklch_inputs = oklch_inputs.clone();
        let current_color = current_color.clone();
        let oklch_error = oklch_error.clone();
        Callback::from(move |_e: FocusEvent| {
            let vals = (*oklch_inputs).clone();
            let parsed = vals.iter().map(|s| s.parse::<f32>()).collect::<Vec<_>>();
            if parsed.len() == 3 && parsed.iter().all(|v| v.is_ok()) {
                let l_raw = *parsed[0].as_ref().expect("L parse checked");
                let c_raw = *parsed[1].as_ref().expect("C parse checked");
                let h_raw = *parsed[2].as_ref().expect("H parse checked");
                if !(0.0..=1.0).contains(&l_raw) || c_raw < 0.0 || !(0.0..=360.0).contains(&h_raw) {
                    oklch_error.set(Some("Enter L 0..1, C >= 0, H 0..360".to_string()));
                    return;
                }
                let ok = OklchColor { l: clamp_l(l_raw), c: clamp_c(c_raw), h_deg: wrap_hue_deg(h_raw), a: current_color.a };
                apply_color.emit(oklch_to_color(ok));
                oklch_error.set(None);
                return;
            }

            for raw in vals {
                if let Some(parsed_color) = parse_pasted_color_text(&raw) {
                    apply_color.emit(parsed_color);
                    oklch_error.set(None);
                    return;
                }
            }

            oklch_error.set(Some("Use numeric OKLCH values or paste HEX/RGB text".to_string()));
        })
    };

    let on_harmony_change = {
        let harmony_kind = harmony_kind.clone();
        Callback::from(move |e: Event| {
            if let Some(sel) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                harmony_kind.set(harmony_kind_from_value(sel.value().as_str()));
            }
        })
    };

    let on_spread_change = {
        let harmony_spread = harmony_spread.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(v) = inp.value().parse::<f32>() {
                    harmony_spread.set(v.clamp(0.01, 0.2));
                }
            }
        })
    };

    let on_count_change = {
        let harmony_count = harmony_count.clone();
        Callback::from(move |e: Event| {
            if let Some(sel) = e.target_dyn_into::<web_sys::HtmlSelectElement>() {
                if let Ok(v) = sel.value().parse::<usize>() {
                    harmony_count.set(v.clamp(3, 12));
                }
            }
        })
    };

    let on_store_current = {
        let store = store.clone();
        let current_color = current_color.clone();
        Callback::from(move |_| {
            if let Some(store) = &store {
                store.append.emit(*current_color);
            }
        })
    };

    let on_clear_swatches = {
        let store = store.clone();
        Callback::from(move |_| {
            if let Some(store) = &store {
                store.clear.emit(());
            }
        })
    };

    let on_reset = {
        let set_from_color = set_from_color.clone();
        let on_change = props.on_change.clone();
        let initial_color = props.color;
        Callback::from(move |_| {
            set_from_color(initial_color);
            on_change.emit(initial_color);
        })
    };

    let on_close = {
        let on_close = props.on_close.clone();
        Callback::from(move |_| on_close.emit(()))
    };

    let current_ok = color_to_oklch(*current_color);
    let harmony_swatches = harmony_colors_oklch(*current_color, *harmony_kind, *harmony_spread, *harmony_count);
    let strip_colors = store.as_ref().map(|s| (*s.strip).clone()).unwrap_or_default();

    html! {
        <div class="color-picker color-picker--oklch" data-testid="color-picker">
            <div class="picker-focus" data-testid="color-picker-focus-display">
                <div class="picker-focus__chip" style={format!("background-color:{};", color_to_hex_rgba(*current_color))}></div>
                <div class="picker-focus__text">
                    <div class="text-label">{color_to_hex_rgba(*current_color)}</div>
                    <div class="caption text-dim">{format!("OKLCH({:.3}, {:.3}, {:.1})", current_ok.l, current_ok.c, current_ok.h_deg)}</div>
                </div>
            </div>

            <div class="picker-main-grid">
                <div class="stack-3">
                    <div
                        class="picker-plane"
                        ref={plane_ref.clone()}
                        tabindex="0"
                        role="slider"
                        aria-label="Color field lightness and chroma"
                        aria-valuetext={format!("L {:.3}, C {:.3}, Hue {:.1}", *l_val, *c_val, *hue)}
                        data-testid="color-picker-plane"
                        onmousedown={on_plane_mousedown}
                        onmousemove={on_plane_mousemove}
                        onkeydown={on_plane_keydown}
                    >
                        <canvas class="picker-plane__canvas" ref={plane_canvas_ref.clone()} role="presentation"></canvas>

                        <div class="picker-thumb" style={thumb_style(*l_val, *c_val)}></div>
                    </div>

                    <label class="field">
                        <span class="caption">{"Hue"}</span>
                        <input
                            type="range"
                            min="0"
                            max="360"
                            step="1"
                            value={format!("{:.1}", *hue)}
                            class="slider"
                            aria-label="Hue slider"
                            data-testid="color-picker-hue-slider"
                            oninput={on_hue_change}
                        />
                    </label>

                    <div class="picker-gamut-toggle row gap-2 items-center">
                        <span class="caption text-dim">{"Gamut View"}</span>
                        <button
                            type="button"
                            class={classes!("btn", if *show_full_gamut { "btn-primary" } else { "btn-ghost" })}
                            aria-pressed={show_full_gamut.to_string()}
                            data-testid="color-picker-full-gamut-toggle"
                            onclick={on_toggle_full_gamut}
                        >
                            { if *show_full_gamut { "Full (Display Approx)" } else { "Visible Only" } }
                        </button>
                    </div>
                </div>

                <div class="stack-3">
                    <label class="field">
                        <span class="caption">{"Harmony Mode"}</span>
                        <select data-testid="color-harmony-mode-select" onchange={on_harmony_change} value={harmony_kind_to_value(*harmony_kind)}>
                            <option value="tonal">{"Tonal"}</option>
                            <option value="saturation">{"Saturation"}</option>
                            <option value="perceptual-ramp">{"Perceptual Ramp"}</option>
                            <option value="contrast-pair">{"Contrast Pair"}</option>
                            <option value="orbit">{"Orbit"}</option>
                            <option value="spiral">{"Spiral"}</option>
                            <option value="complementary">{"Complementary"}</option>
                            <option value="split">{"Split"}</option>
                            <option value="triadic">{"Triadic"}</option>
                            <option value="tetradic">{"Tetradic"}</option>
                            <option value="analogous">{"Analogous"}</option>
                            <option value="monochrome">{"Monochrome"}</option>
                        </select>
                    </label>

                    {
                        if harmony_kind.uses_spread() {
                            html! {
                                <div class="picker-harmony-params">
                                    <label class="field">
                                        <span class="caption">{"Spread"}</span>
                                        <input
                                            type="range"
                                            min="0.01"
                                            max="0.20"
                                            step="0.01"
                                            value={format!("{:.2}", *harmony_spread)}
                                            aria-label="Harmony spread"
                                            data-testid="color-harmony-spread"
                                            oninput={on_spread_change}
                                        />
                                    </label>
                                    {
                                        if harmony_kind.uses_count() {
                                            html! {
                                                <label class="field">
                                                    <span class="caption">{"Count"}</span>
                                                    <select value={harmony_count.to_string()} aria-label="Harmony swatch count" data-testid="color-harmony-count" onchange={on_count_change}>
                                                        { for (3..=12).map(|v| html!{<option value={v.to_string()}>{v}</option>}) }
                                                    </select>
                                                </label>
                                            }
                                        } else {
                                            html! {}
                                        }
                                    }
                                </div>
                            }
                        } else {
                            html! {}
                        }
                    }

                    <div class="harmony-strip" data-testid="color-harmony-preview-strip" role="group" aria-label="Harmony preview strip">
                        { for harmony_swatches.iter().enumerate().map(|(idx, c)| {
                            let apply_color = apply_color.clone();
                            let store = store.clone();
                            let color = *c;
                            html! {
                                <button
                                    type="button"
                                    class="harmony-strip__item"
                                    data-testid={format!("harmony-swatch-{}", idx)}
                                    aria-label={format!("Apply harmony swatch {}", idx + 1)}
                                    style={format!("background-color:{};", color_to_hex_rgba(color))}
                                    onclick={Callback::from(move |_| {
                                        apply_color.emit(color);
                                        if let Some(store) = &store {
                                            store.append.emit(color);
                                        }
                                    })}
                                ></button>
                            }
                        }) }
                    </div>

                    <div class="oklch-input-grid">
                        <label class="field">
                            <span class="caption">{"L"}</span>
                            <input
                                name="l"
                                value={oklch_inputs[0].clone()}
                                oninput={on_oklch_input.clone()}
                                onblur={on_oklch_blur.clone()}
                                aria-label="OKLCH lightness"
                                data-testid="color-picker-oklch-l-input"
                            />
                        </label>
                        <label class="field">
                            <span class="caption">{"C"}</span>
                            <input
                                name="c"
                                value={oklch_inputs[1].clone()}
                                oninput={on_oklch_input.clone()}
                                onblur={on_oklch_blur.clone()}
                                aria-label="OKLCH chroma"
                                data-testid="color-picker-oklch-c-input"
                            />
                        </label>
                        <label class="field">
                            <span class="caption">{"H"}</span>
                            <input
                                name="h"
                                value={oklch_inputs[2].clone()}
                                oninput={on_oklch_input}
                                onblur={on_oklch_blur}
                                aria-label="OKLCH hue"
                                data-testid="color-picker-oklch-h-input"
                            />
                        </label>
                    </div>

                    {
                        if let Some(err) = (*oklch_error).clone() {
                            html! { <div class="field-error" role="status" aria-live="polite">{err}</div> }
                        } else {
                            html! {}
                        }
                    }

                    <div class="picker-actions row gap-2 wrap">
                        <button class="btn" type="button" data-testid="color-swatch-store-button" onclick={on_store_current.clone()}>{"Store Current"}</button>
                        <button class="btn" type="button" data-testid="color-swatch-clear-button" onclick={on_clear_swatches}>{"Clear Swatches"}</button>
                        <div class="spacer"></div>
                        <button class="btn" type="button" data-testid="color-picker-reset" onclick={on_reset}>{"Reset"}</button>
                        <button class="btn btn-primary" type="button" data-testid="color-picker-close" onclick={on_close}>{"Close"}</button>
                    </div>
                </div>
            </div>

            <div class="swatch-memory" data-testid="color-swatch-memory-grid">
                <div class="row items-center justify-between">
                    <span class="text-label">{"Global Swatch Memory"}</span>
                    <span class="caption text-dim">{format!("{} / {}", strip_colors.len(), COLOR_STRIP_CAPACITY)}</span>
                </div>
                <div class="swatch-memory__grid" role="grid" aria-label="Global swatch memory">
                    { for (0..COLOR_STRIP_CAPACITY).map(|idx| {
                        if let Some(color) = strip_colors.get(idx).copied() {
                            let apply_color = apply_color.clone();
                            let remove = store.as_ref().map(|s| s.remove.clone());
                            html! {
                                <div class="swatch-memory__slot-wrap" role="gridcell">
                                    <button
                                        type="button"
                                        class="swatch-memory__slot"
                                        data-testid={format!("color-swatch-slot-{}", idx)}
                                        aria-label={format!("Apply stored swatch {}", idx + 1)}
                                        style={format!("background-color:{};", color_to_hex_rgba(color))}
                                        onclick={Callback::from(move |_| apply_color.emit(color))}
                                    ></button>
                                    <button
                                        type="button"
                                        class="swatch-memory__remove"
                                        aria-label={format!("Remove swatch {}", idx + 1)}
                                        onclick={Callback::from(move |_| {
                                            if let Some(remove) = &remove {
                                                remove.emit(idx);
                                            }
                                        })}
                                    >{"x"}</button>
                                </div>
                            }
                        } else {
                            html! {
                                <div class="swatch-memory__slot-wrap swatch-memory__slot-wrap--empty" role="gridcell">
                                    <div class="swatch-memory__slot swatch-memory__slot--empty" data-testid={format!("color-swatch-slot-{}", idx)}></div>
                                </div>
                            }
                        }
                    }) }
                </div>
            </div>
        </div>
    }
}

fn harmony_kind_to_value(kind: HarmonyKind) -> &'static str {
    match kind {
        HarmonyKind::Tonal => "tonal",
        HarmonyKind::Saturation => "saturation",
        HarmonyKind::PerceptualRamp => "perceptual-ramp",
        HarmonyKind::ContrastPair => "contrast-pair",
        HarmonyKind::Orbit => "orbit",
        HarmonyKind::Spiral => "spiral",
        HarmonyKind::Complementary => "complementary",
        HarmonyKind::Split => "split",
        HarmonyKind::Triadic => "triadic",
        HarmonyKind::Tetradic => "tetradic",
        HarmonyKind::Analogous => "analogous",
        HarmonyKind::Monochrome => "monochrome",
    }
}

fn harmony_kind_from_value(value: &str) -> HarmonyKind {
    match value {
        "tonal" => HarmonyKind::Tonal,
        "saturation" => HarmonyKind::Saturation,
        "perceptual-ramp" => HarmonyKind::PerceptualRamp,
        "contrast-pair" => HarmonyKind::ContrastPair,
        "orbit" => HarmonyKind::Orbit,
        "spiral" => HarmonyKind::Spiral,
        "complementary" => HarmonyKind::Complementary,
        "split" => HarmonyKind::Split,
        "triadic" => HarmonyKind::Triadic,
        "tetradic" => HarmonyKind::Tetradic,
        "analogous" => HarmonyKind::Analogous,
        _ => HarmonyKind::Monochrome,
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

fn linear_to_srgb_channel(c_lin: f32) -> f32 {
    if c_lin <= 0.0031308 {
        12.92 * c_lin
    } else {
        1.055 * c_lin.powf(1.0 / 2.4) - 0.055
    }
}

fn to_u8(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn draw_oklch_plane(canvas: &HtmlCanvasElement, h_deg: f32, show_full_gamut: bool) {
    let width = canvas.client_width().max(1) as u32;
    let height = canvas.client_height().max(1) as u32;
    if width == 0 || height == 0 {
        return;
    }

    if canvas.width() != width || canvas.height() != height {
        canvas.set_width(width);
        canvas.set_height(height);
    }

    let Some(ctx) = canvas
        .get_context("2d")
        .ok()
        .flatten()
        .and_then(|c| c.dyn_into::<CanvasRenderingContext2d>().ok())
    else {
        return;
    };

    let mut rgba = vec![0u8; (width as usize) * (height as usize) * 4];
    let w_denom = (width.saturating_sub(1)).max(1) as f32;
    let h_denom = (height.saturating_sub(1)).max(1) as f32;

    // Per-lightness gamut boundary creates a hue-dependent blob silhouette.
    let boundary = if show_full_gamut {
        Vec::new()
    } else {
        sample_gamut_boundary_across_lightness(h_deg, height as usize)
    };

    for y in 0..height {
        let l = 1.0 - (y as f32 / h_denom);
        let max_c = boundary.get(y as usize).map(|(_, c)| *c).unwrap_or(0.4);

        for x in 0..width {
            let c = (x as f32 / w_denom) * 0.4;
            let idx = ((y as usize) * (width as usize) + (x as usize)) * 4;

            if show_full_gamut || c <= max_c {
                let color = oklch_to_color(OklchColor { l, c, h_deg, a: 1.0 });
                rgba[idx] = to_u8(linear_to_srgb_channel(color.r));
                rgba[idx + 1] = to_u8(linear_to_srgb_channel(color.g));
                rgba[idx + 2] = to_u8(linear_to_srgb_channel(color.b));
                rgba[idx + 3] = 255;
            } else {
                // Out-of-gamut region is explicitly black for strong visual feedback.
                rgba[idx] = 0;
                rgba[idx + 1] = 0;
                rgba[idx + 2] = 0;
                rgba[idx + 3] = 255;
            }
        }
    }

    if let Ok(image) = ImageData::new_with_u8_clamped_array_and_sh(Clamped(rgba.as_slice()), width, height) {
        let _ = ctx.put_image_data(&image, 0.0, 0.0);
    }
}

fn oklch_strings(color: Color) -> [String; 3] {
    let ok = color_to_oklch(color);
    [format!("{:.3}", ok.l), format!("{:.3}", ok.c.min(0.4)), format!("{:.1}", ok.h_deg)]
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
    fn harmony_value_round_trip() {
        assert_eq!(harmony_kind_from_value(harmony_kind_to_value(HarmonyKind::Orbit)), HarmonyKind::Orbit);
    }
}
