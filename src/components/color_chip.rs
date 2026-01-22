use yew::prelude::*;

use crate::components::color_strip_store::use_color_strip_store;
use south_north::style::Color;

#[derive(Properties, PartialEq)]
pub struct ColorChipProps {
    pub color: Color,
    pub on_open_picker: Callback<()>,
}

#[function_component(ColorChip)]
pub fn color_chip(props: &ColorChipProps) -> Html {
    let modal_open = use_state(|| false);
    let store = use_color_strip_store();

    let bg = color_to_hex(props.color);

    let on_open_picker = {
        let cb = props.on_open_picker.clone();
        Callback::from(move |_| cb.emit(()))
    };

    let on_copy = {
        let store = store.clone();
        let color = props.color;
        Callback::from(move |_| {
            if let Some(store) = &store {
                store.append.emit(color);
            }
        })
    };

    let on_receive = {
        let modal_open = modal_open.clone();
        Callback::from(move |_| modal_open.set(true))
    };

    let on_close_modal = {
        let modal_open = modal_open.clone();
        Callback::from(move |_| modal_open.set(false))
    };

    html! {
        <div class="color-chip" data-testid="color-chip" style={format!("background-color:{}", bg)}>
            <div class="color-chip__actions" role="group" aria-label="Color actions">
                <button class="btn btn-icon" aria-label="Edit color" data-testid="chip-pencil" onclick={on_open_picker} type="button">{"✏"}</button>
                <button class="btn btn-icon" aria-label="Copy to strip" data-testid="chip-copy" onclick={on_copy} type="button">{"⧉"}</button>
                <button class="btn btn-icon" aria-label="Receive from strip" data-testid="chip-receive" onclick={on_receive} type="button">{"⇩"}</button>
            </div>
            if *modal_open {
                <div class="modal-backdrop" role="presentation"></div>
                <div class="modal" role="dialog" aria-modal="true" data-testid="receive-modal">
                    <div class="modal__header">
                        <span>{"Receive color (stub)"}</span>
                        <button class="btn btn-icon" aria-label="Close receive modal" data-testid="receive-close" onclick={on_close_modal.clone()} type="button">{"×"}</button>
                    </div>
                    <div class="modal__body">
                        <p class="text-muted">{"Selection UI will list strip entries in a later step."}</p>
                        if let Some(store) = &store {
                            <div class="row gap-2 wrap" aria-label="Current strip preview" data-testid="receive-strip-preview">
                                { for store.strip.iter().enumerate().map(|(idx, c)| {
                                    let swatch = color_to_hex(*c);
                                    html! {
                                        <div class="swatch" style={format!("background-color:{}", swatch)} aria-label={format!("Strip color {}", idx)}></div>
                                    }
                                }) }
                            </div>
                        }
                    </div>
                </div>
            }
        </div>
    }
}

fn color_to_hex(color: Color) -> String {
    let (r, g, b, a) = linear_to_srgb(color);
    format!("#{:02X}{:02X}{:02X}{:02X}", to_u8(r), to_u8(g), to_u8(b), to_u8(a))
}

fn linear_to_srgb(c: Color) -> (f32, f32, f32, f32) {
    (to_srgb(c.r), to_srgb(c.g), to_srgb(c.b), c.a.clamp(0.0, 1.0))
}

fn to_srgb(v: f32) -> f32 {
    let c = v.clamp(0.0, 1.0);
    if c <= 0.003_130_8 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

fn to_u8(v: f32) -> u8 {
    (v * 255.0).round().clamp(0.0, 255.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_to_hex_converts_linear_to_hex() {
        let c = Color::from_srgb(0.2, 0.4, 0.6, 0.8); // stores linear internally
        let hex = color_to_hex(c);
        assert_eq!(hex, "#336699CC");
    }
}
