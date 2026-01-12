use yew::prelude::*;

use crate::color_utils::{harmony_colors, HarmonyKind};
use south_north::style::Color;

#[function_component(ColorHarmonyPanel)]
pub fn color_harmony_panel() -> Html {
    let base_color = use_state(|| Color::new(1.0, 1.0, 1.0, 1.0));
    let seed = use_state(|| 0.0f32);
    let step = use_state(|| 30.0f32);
    let active_kind = use_state(|| HarmonyKind::Complementary);

    let palette = {
        let base = *base_color;
        let seed = *seed;
        let step = *step;
        let kind = *active_kind;
        harmony_colors(base, kind, seed, step)
    };

    let set_base_hex = {
        let base_color = base_color.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let val = inp.value();
                if let Some(c) = parse_hex_to_color(&val) {
                    base_color.set(c);
                }
            }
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

    let select_kind = |kind: HarmonyKind| {
        let active_kind = active_kind.clone();
        Callback::from(move |_| active_kind.set(kind))
    };

    html! {
        <div class="rail-card rail-card--stack" aria-label="Color harmony" data-testid="color-harmony-panel">
            <div class="rail-header">
                <div class="rail-title">{"Color harmony"}</div>
            </div>
            <div class="stack-4">
                <div class="row gap-3 items-center">
                    <span class="caption text-dim">{"Base"}</span>
                    <input type="color" value={to_hex_rgb(*base_color)} oninput={set_base_hex} aria-label="Harmony base color" />
                    <span class="caption text-dim">{to_hex_rgba(*base_color)}</span>
                </div>
                <div class="swatch-row" aria-label="Base quick swatches">
                    {swatch_button("White", Color::new(1.0, 1.0, 1.0, 1.0), base_color.clone())}
                    {swatch_button("Black", Color::new(0.0, 0.0, 0.0, 1.0), base_color.clone())}
                    {swatch_button("Cyan", Color::from_srgb(0.0, 1.0, 1.0, 1.0), base_color.clone())}
                    {swatch_button("Magenta", Color::from_srgb(1.0, 0.0, 1.0, 1.0), base_color.clone())}
                    {swatch_button("Yellow", Color::from_srgb(1.0, 1.0, 0.0, 1.0), base_color.clone())}
                </div>
                <div class="row gap-3 wrap" aria-label="Harmony parameters">
                    <label class="column" aria-label="Seed hue">
                        <span class="caption text-dim">{"Seed hue"}</span>
                        <input type="number" step="1" value={format!("{:.1}", *seed)} oninput={set_seed} class="input input--numeric" />
                    </label>
                    <label class="column" aria-label="Step/Spread">
                        <span class="caption text-dim">{"Step/Spread"}</span>
                        <input type="number" step="1" value={format!("{:.1}", *step)} oninput={set_step} class="input input--numeric" />
                    </label>
                </div>
                <div class="row gap-2 wrap" role="group" aria-label="Harmony kind">
                    {harmony_toggle("Complementary", HarmonyKind::Complementary, *active_kind, select_kind(HarmonyKind::Complementary))}
                    {harmony_toggle("Split", HarmonyKind::Split, *active_kind, select_kind(HarmonyKind::Split))}
                    {harmony_toggle("Triadic", HarmonyKind::Triadic, *active_kind, select_kind(HarmonyKind::Triadic))}
                    {harmony_toggle("Tetradic", HarmonyKind::Tetradic, *active_kind, select_kind(HarmonyKind::Tetradic))}
                    {harmony_toggle("Analogous", HarmonyKind::Analogous, *active_kind, select_kind(HarmonyKind::Analogous))}
                    {harmony_toggle("Monochrome", HarmonyKind::Monochrome, *active_kind, select_kind(HarmonyKind::Monochrome))}
                </div>
                <div class="row gap-2 wrap" aria-label="Harmony palette">
                    { for palette.into_iter().map(|c| {
                        let hex = to_hex_rgba(c);
                        html! {
                            <div class="column" aria-label={format!("{} swatch", hex)}>
                                <button class="btn btn-swatch" style={format!("background-color: {}", hex)} aria-label={format!("Apply {}", hex)} type="button"></button>
                                <span class="caption text-dim">{hex}</span>
                            </div>
                        }
                    }) }
                </div>
            </div>
        </div>
    }
}

fn harmony_toggle(label: &str, kind: HarmonyKind, active_kind: HarmonyKind, onclick: Callback<MouseEvent>) -> Html {
    let pressed = active_kind == kind;
    html! {
        <button class={classes!("btn", if pressed { "btn-primary" } else { "btn-ghost" })} aria-pressed={pressed.to_string()} onclick={onclick}>{label}</button>
    }
}

fn swatch_button(label: &str, color: Color, state: UseStateHandle<Color>) -> Html {
    let hex = to_hex_rgba(color);
    let onclick = {
        let state = state.clone();
        Callback::from(move |_| state.set(color))
    };
    html! {
        <button class="btn btn-swatch" style={format!("background-color: {}", hex)} aria-label={format!("Set base color {}", label)} onclick={onclick} type="button">
            <span class="sr-only">{label}</span>
        </button>
    }
}

fn parse_hex_to_color(input: &str) -> Option<Color> {
    let val = input.trim();
    if !val.starts_with('#') {
        return None;
    }
    let hex = &val[1..];
    if hex.len() == 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).ok()? as f32 / 255.0;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()? as f32 / 255.0;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()? as f32 / 255.0;
        return Some(Color::from_srgb(r, g, b, 1.0));
    }
    None
}

fn to_hex_rgba(color: Color) -> String {
    let (r, g, b, a) = linear_to_srgb(color);
    format!("#{:02X}{:02X}{:02X}{:02X}", (r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8, (a * 255.0) as u8)
}

fn to_hex_rgb(color: Color) -> String {
    let (r, g, b, _a) = linear_to_srgb(color);
    format!("#{:02X}{:02X}{:02X}", (r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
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
