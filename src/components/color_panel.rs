use yew::prelude::*;

use crate::color_utils::{color_to_hsl, color_to_oklch, harmony_colors, hsl_to_color, hue_rotate, oklch_to_color, wrap_hue_deg, HarmonyKind, HslColor, OklchColor};
use south_north::style::Color;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ColorModel {
    Hsl,
    Oklch,
}

#[derive(Properties, PartialEq)]
pub struct ColorPanelProps {
    pub label: String,
    pub color: Color,
    pub on_change: Callback<Color>,
    #[prop_or_default]
    pub data_testid: Option<String>,
}

#[function_component(ColorPanel)]
pub fn color_panel(props: &ColorPanelProps) -> Html {
    let hsl = color_to_hsl(props.color);
    let oklch = color_to_oklch(props.color);
    let seed = use_state(|| 0.0f32);
    let step = use_state(|| 30.0f32);
    let hue_spin = use_state(|| 0.0f32);
    let model = use_state(|| ColorModel::Hsl);
    let base_color = props.color;

    let on_hsl_change = {
        let on_change = props.on_change.clone();
        move |field: &'static str| {
            let on_change = on_change.clone();
            Callback::from(move |e: InputEvent| {
                if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                    if let Ok(v) = inp.value().parse::<f32>() {
                        let mut next = HslColor { h_deg: hsl.h_deg, s: hsl.s, l: hsl.l, a: hsl.a };
                        match field {
                            "h" => next.h_deg = wrap_hue_deg(v),
                            "s" => next.s = v,
                            "l" => next.l = v,
                            "a" => next.a = v,
                            _ => {}
                        }
                        on_change.emit(hsl_to_color(next));
                    }
                }
            })
        }
    };

    let on_oklch_change = {
        let on_change = props.on_change.clone();
        move |field: &'static str| {
            let on_change = on_change.clone();
            Callback::from(move |e: InputEvent| {
                if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                    if let Ok(v) = inp.value().parse::<f32>() {
                        let mut next = OklchColor { l: oklch.l, c: oklch.c, h_deg: oklch.h_deg, a: oklch.a };
                        match field {
                            "l" => next.l = v,
                            "c" => next.c = v,
                            "h" => next.h_deg = wrap_hue_deg(v),
                            "a" => next.a = v,
                            _ => {}
                        }
                        on_change.emit(oklch_to_color(next));
                    }
                }
            })
        }
    };

    let on_hue_spin = {
        let hue_spin = hue_spin.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(v) = inp.value().parse::<f32>() {
                    hue_spin.set(v);
                }
            }
        })
    };

    let apply_hue_spin = {
        let on_change = props.on_change.clone();
        let hue_spin = hue_spin.clone();
        Callback::from(move |_| {
            on_change.emit(hue_rotate(base_color, *hue_spin));
        })
    };

    let set_seed = {
        let seed = seed.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(v) = inp.value().parse::<f32>() {
                    seed.set(v);
                }
            }
        })
    };
    let set_step = {
        let step = step.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                if let Ok(v) = inp.value().parse::<f32>() {
                    step.set(v);
                }
            }
        })
    };

    let on_harmony = |kind: HarmonyKind| {
        let on_change = props.on_change.clone();
        let seed = seed.clone();
        let step = step.clone();
        Callback::from(move |_| {
            let colors = harmony_colors(base_color, kind, *seed, *step);
            let next = colors.into_iter().skip(1).next().unwrap_or(base_color);
            on_change.emit(next);
        })
    };

    let set_model = {
        let model = model.clone();
        Callback::from(move |next: ColorModel| {
            model.set(next);
        })
    };

    let hex = to_hex(props.color);
    let testid = props.data_testid.clone().unwrap_or_default();
    let hex_testid = if testid.is_empty() { None } else { Some(format!("{}-hex", testid)) };

    html! {
        <div class="stack-6 card" data-testid={if testid.is_empty() { None } else { Some(testid.clone()) }}>
            <div class="row gap-6 items-center">
                <span class="text-label">{ props.label.clone() }</span>
                <span class="swatch" style={format!("background-color: {}", hex)} aria-label="color preview" />
                <span class="caption text-dim" data-testid={hex_testid}>{hex}</span>
            </div>
            <div class="row gap-4 wrap" aria-label="quick swatches" data-testid="color-quick-swatches">
                {quick_swatch("White", Color::new(1.0, 1.0, 1.0, 1.0), props.on_change.clone())}
                {quick_swatch("Black", Color::new(0.0, 0.0, 0.0, 1.0), props.on_change.clone())}
                {quick_swatch("Cyan", Color::from_srgb(0.0, 1.0, 1.0, 1.0), props.on_change.clone())}
                {quick_swatch("Magenta", Color::from_srgb(1.0, 0.0, 1.0, 1.0), props.on_change.clone())}
                {quick_swatch("Yellow", Color::from_srgb(1.0, 1.0, 0.0, 1.0), props.on_change.clone())}
            </div>
            <div class="row gap-4 items-center" aria-label="color model switch" data-testid="color-model-switch">
                <span class="caption text-dim">{"Color model"}</span>
                <button
                    class={classes!("btn", if *model == ColorModel::Hsl { "btn-primary" } else { "btn-ghost" })}
                    aria-pressed={(*model == ColorModel::Hsl).to_string()}
                    onclick={{
                        let set_model = set_model.clone();
                        Callback::from(move |_| set_model.emit(ColorModel::Hsl))
                    }}
                >
                    {"HSL"}
                </button>
                <button
                    class={classes!("btn", if *model == ColorModel::Oklch { "btn-primary" } else { "btn-ghost" })}
                    aria-pressed={(*model == ColorModel::Oklch).to_string()}
                    onclick={{
                        let set_model = set_model.clone();
                        Callback::from(move |_| set_model.emit(ColorModel::Oklch))
                    }}
                >
                    {"OKLCH"}
                </button>
                <span class="caption text-dim">{"Only the active model is shown; edits apply to the same color."}</span>
            </div>
            {
                if *model == ColorModel::Hsl {
                    html! {
                        <div class="stack-4">
                            <div class="row gap-6 items-center">
                                <span class="text-label">{"HSL (sRGB)"}</span>
                                <span class="caption text-dim">{"Hue, Saturation, Lightness, Alpha"}</span>
                            </div>
                            <div class="row gap-8 wrap" data-testid="color-hsl-controls">
                                <label class="column" aria-label="Hue">
                                    <span class="caption text-dim">{"Hue (°)"}</span>
                                    <input type="number" step="1" value={format!("{:.1}", hsl.h_deg)} oninput={on_hsl_change("h")} class="input" />
                                </label>
                                <label class="column" aria-label="Saturation">
                                    <span class="caption text-dim">{"Saturation"}</span>
                                    <input type="number" step="0.01" value={format!("{:.2}", hsl.s)} oninput={on_hsl_change("s")} class="input" />
                                </label>
                                <label class="column" aria-label="Lightness">
                                    <span class="caption text-dim">{"Lightness"}</span>
                                    <input type="number" step="0.01" value={format!("{:.2}", hsl.l)} oninput={on_hsl_change("l")} class="input" />
                                </label>
                                <label class="column" aria-label="Alpha">
                                    <span class="caption text-dim">{"Alpha"}</span>
                                    <input type="number" step="0.01" value={format!("{:.2}", hsl.a)} oninput={on_hsl_change("a")} class="input" />
                                </label>
                            </div>
                        </div>
                    }
                } else {
                    html! {
                        <div class="stack-4">
                            <div class="row gap-6 items-center">
                                <span class="text-label">{"OKLCH"}</span>
                                <span class="caption text-dim">{"Lightness, Chroma, Hue, Alpha"}</span>
                            </div>
                            <div class="row gap-8 wrap" data-testid="color-oklch-controls">
                                <label class="column" aria-label="OKLCH Lightness">
                                    <span class="caption text-dim">{"Lightness (L)"}</span>
                                    <input type="number" step="0.01" value={format!("{:.3}", oklch.l)} oninput={on_oklch_change("l")} class="input" />
                                </label>
                                <label class="column" aria-label="OKLCH Chroma">
                                    <span class="caption text-dim">{"Chroma (C)"}</span>
                                    <input type="number" step="0.01" value={format!("{:.3}", oklch.c)} oninput={on_oklch_change("c")} class="input" />
                                </label>
                                <label class="column" aria-label="OKLCH Hue">
                                    <span class="caption text-dim">{"Hue (°)"}</span>
                                    <input type="number" step="1" value={format!("{:.1}", oklch.h_deg)} oninput={on_oklch_change("h")} class="input" />
                                </label>
                                <label class="column" aria-label="OKLCH Alpha">
                                    <span class="caption text-dim">{"Alpha"}</span>
                                    <input type="number" step="0.01" value={format!("{:.2}", oklch.a)} oninput={on_oklch_change("a")} class="input" />
                                </label>
                            </div>
                        </div>
                    }
                }
            }
            <div class="row gap-4 items-center" data-testid="hue-rotate">
                <label class="column grow" aria-label="Hue rotate">
                    <span class="caption text-dim">{"Hue rotate"}</span>
                    <input type="range" min="-180" max="180" step="1" value={format!("{:.0}", *hue_spin)} oninput={on_hue_spin.clone()} />
                </label>
                <button class="btn" onclick={apply_hue_spin} data-testid="apply-hue-rotate">{"Apply"}</button>
            </div>
            <div class="row gap-6 wrap" data-testid="harmony-controls">
                <label class="column" aria-label="Seed">
                    <span class="caption text-dim">{"Seed hue"}</span>
                    <input type="number" step="1" value={format!("{:.1}", *seed)} oninput={set_seed} class="input" />
                </label>
                <label class="column" aria-label="Step">
                    <span class="caption text-dim">{"Step/Spread"}</span>
                    <input type="number" step="1" value={format!("{:.1}", *step)} oninput={set_step} class="input" />
                </label>
                { harmony_button("Complementary", on_harmony(HarmonyKind::Complementary)) }
                { harmony_button("Split", on_harmony(HarmonyKind::Split)) }
                { harmony_button("Triadic", on_harmony(HarmonyKind::Triadic)) }
                { harmony_button("Tetradic", on_harmony(HarmonyKind::Tetradic)) }
                { harmony_button("Analogous", on_harmony(HarmonyKind::Analogous)) }
                { harmony_button("Monochrome", on_harmony(HarmonyKind::Monochrome)) }
            </div>
        </div>
    }
}

fn harmony_button(label: &str, onclick: Callback<MouseEvent>) -> Html {
    html! { <button class="btn btn-ghost" onclick={onclick}>{ label }</button> }
}

fn quick_swatch(label: &str, color: Color, on_change: Callback<Color>) -> Html {
    let apply = {
        let on_change = on_change.clone();
        Callback::from(move |_| on_change.emit(color))
    };
    html! {
        <button class="btn btn-ghost row gap-2 items-center" onclick={apply} data-testid={format!("quick-swatch-{}", label.to_lowercase())}>
            <span class="swatch" style={format!("background-color: {}", to_hex(color))} aria-label={format!("{} swatch", label)} />
            <span class="caption">{label}</span>
        </button>
    }
}

fn to_hex(color: Color) -> String {
    let (r, g, b, a) = linear_to_srgb(color);
    format!("#{:02X}{:02X}{:02X}{:02X}", (r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8, (a * 255.0) as u8)
}

fn linear_to_srgb(c: Color) -> (f32, f32, f32, f32) {
    (to_srgb(c.r), to_srgb(c.g), to_srgb(c.b), c.a.clamp(0.0, 1.0))
}

fn to_srgb(c_lin: f32) -> f32 {
    let c = c_lin.clamp(0.0, 1.0);
    if c <= 0.003_130_8 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}
