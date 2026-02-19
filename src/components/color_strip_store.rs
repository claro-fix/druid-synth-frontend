use std::rc::Rc;
use yew::prelude::*;

use crate::color_utils::{color_to_oklch, wrap_hue_deg, OklchColor};
use south_north::style::Color;

pub const COLOR_STRIP_CAPACITY: usize = 12;

#[derive(Clone)]
pub struct ColorStripStore {
    pub strip: UseStateHandle<Vec<Color>>, // global, session-only color history
    pub append: Callback<Color>,
    pub remove: Callback<usize>,
    pub clear: Callback<()>,
}

#[derive(Clone)]
pub struct ColorStripContext(Rc<ColorStripStore>);
impl ColorStripContext {
    pub fn new(store: ColorStripStore) -> Self {
        Self(Rc::new(store))
    }
    pub fn store(&self) -> Rc<ColorStripStore> {
        self.0.clone()
    }
}
impl PartialEq for ColorStripContext {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

#[derive(Properties, PartialEq)]
pub struct ColorStripProviderProps {
    #[prop_or_default]
    pub children: Children,
}

/// Global, in-session color strip provider. Seeds with black; clamps to COLOR_STRIP_CAPACITY.
#[function_component(ColorStripProvider)]
pub fn color_strip_provider(props: &ColorStripProviderProps) -> Html {
    let strip = use_state(load_initial_strip);

    #[cfg(all(feature = "persist", target_arch = "wasm32"))]
    {
        let colors = (*strip).clone();
        use_effect_with(colors, move |colors: &Vec<Color>| {
            persist_strip(colors);
            || {}
        });
    }

    let append = {
        let strip = strip.clone();
        Callback::from(move |color: Color| {
            strip.set(append_color(&strip, color));
        })
    };

    let remove = {
        let strip = strip.clone();
        Callback::from(move |idx: usize| {
            strip.set(remove_color_at(&strip, idx));
        })
    };

    let clear = {
        let strip = strip.clone();
        Callback::from(move |_| strip.set(default_strip()))
    };

    let store = ColorStripStore { strip, append, remove, clear };
    let ctx = ColorStripContext::new(store);

    html! {
        <ContextProvider<ColorStripContext> context={ctx}>
            { for props.children.iter() }
        </ContextProvider<ColorStripContext>>
    }
}

#[hook]
pub fn use_color_strip_store() -> Option<Rc<ColorStripStore>> {
    use_context::<ColorStripContext>().map(|c| c.store())
}

pub fn default_strip() -> Vec<Color> {
    vec![Color::new(0.0, 0.0, 0.0, 1.0)]
}

fn load_initial_strip() -> Vec<Color> {
    #[cfg(all(feature = "persist", target_arch = "wasm32"))]
    {
        if let Some(saved) = load_persisted_strip() {
            return saved;
        }
    }
    default_strip()
}

/// Append color and clamp to capacity; returns new Vec.
pub fn append_color(current: &Vec<Color>, color: Color) -> Vec<Color> {
    let mut out = current.clone();
    out.push(color);
    clamp_to_capacity(&mut out);
    out
}

/// Remove by index; returns new Vec.
pub fn remove_color_at(current: &Vec<Color>, index: usize) -> Vec<Color> {
    let mut out = current.clone();
    if index < out.len() {
        out.remove(index);
    }
    if out.is_empty() {
        return default_strip();
    }
    out
}

fn clamp_to_capacity(values: &mut Vec<Color>) {
    while values.len() > COLOR_STRIP_CAPACITY {
        values.remove(0);
    }
    if values.is_empty() {
        values.push(Color::new(0.0, 0.0, 0.0, 1.0));
    }
}

fn clamp01(v: f32) -> f32 {
    if v.is_nan() {
        0.0
    } else if v < 0.0 {
        0.0
    } else if v > 1.0 {
        1.0
    } else {
        v
    }
}

/// Deterministic seed derived from OKLCH (quantized) for harmony generation.
pub fn harmony_seed_from_color(color: Color) -> u64 {
    let OklchColor { l, c, h_deg, a } = color_to_oklch(color);
    let l_q = (clamp01(l) * 1023.0).round() as u64; // 10 bits
    let c_q = ((c.max(0.0).min(0.4) / 0.4) * 1023.0).round() as u64; // 10 bits
    let h_q = ((wrap_hue_deg(h_deg) / 360.0) * 4095.0).round() as u64; // 12 bits
    let a_q = (clamp01(a) * 255.0).round() as u64; // 8 bits
    ((l_q & 0x3FF) << 30) | ((c_q & 0x3FF) << 20) | ((h_q & 0xFFF) << 8) | (a_q & 0xFF)
}

#[cfg(all(feature = "persist", target_arch = "wasm32"))]
fn load_persisted_strip() -> Option<Vec<Color>> {
    let raw: Option<Vec<String>> = crate::persistence::get_json(crate::persistence::keys::COLOR_STRIP);
    let mut colors: Vec<Color> = raw?.into_iter().filter_map(|hex| crate::color_utils::parse_hex_to_color(&hex)).collect();
    if colors.is_empty() {
        return None;
    }
    clamp_to_capacity(&mut colors);
    Some(colors)
}

#[cfg(all(feature = "persist", target_arch = "wasm32"))]
fn persist_strip(colors: &[Color]) {
    let hexes: Vec<String> = colors.iter().map(|c| crate::color_utils::color_to_hex_rgba(*c)).collect();
    crate::persistence::set_json(crate::persistence::keys::COLOR_STRIP, &hexes);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_clamps_and_keeps_order() {
        let mut strip = default_strip();
        for i in 0..20 {
            let c = Color::from_srgb((i as f32) * 0.05, 0.0, 0.0, 1.0);
            strip = append_color(&strip, c);
        }
        assert_eq!(strip.len(), COLOR_STRIP_CAPACITY);
        // Oldest entries should be the last ones we added (capacity most recent)
        let reds: Vec<u8> = strip.iter().map(|c| (clamp01(c.r) * 255.0).round() as u8).collect();
        // Expected values are in linear space because Color::from_srgb converts to linear.
        let expected_srgb = [
            0.4, 0.45, 0.5, 0.55, 0.6, 0.65, 0.7, 0.75, 0.8, 0.85, 0.9, 0.95,
        ];
        let expected_linear_u8: Vec<u8> = expected_srgb.iter().map(|v| (srgb_to_linear(*v) * 255.0).round() as u8).collect();
        assert_eq!(reds, expected_linear_u8);
    }

    #[test]
    fn remove_handles_bounds_and_keeps_default() {
        // Out-of-range remove is a no-op.
        let strip = default_strip();
        let strip = remove_color_at(&strip, 5);
        assert_eq!(strip.len(), 1);
        assert!(strip[0].r <= 1e-6 && strip[0].g <= 1e-6 && strip[0].b <= 1e-6);

        // Removing the only element restores the default seed (black).
        let strip = default_strip();
        let strip = remove_color_at(&strip, 0);
        assert_eq!(strip.len(), 1);
        assert!(strip[0].r <= 1e-6 && strip[0].g <= 1e-6 && strip[0].b <= 1e-6);

        // Removing one of two entries keeps the remaining color (no automatic reset).
        let mut strip = append_color(&default_strip(), Color::from_srgb(1.0, 0.0, 0.0, 1.0)); // [black, red]
        strip = remove_color_at(&strip, 0); // remove black, keep red
        assert_eq!(strip.len(), 1);
        assert!(strip[0].r > 0.9 && strip[0].g < 1e-3 && strip[0].b < 1e-3);
    }

    #[test]
    fn harmony_seed_is_stable_and_distinguishes() {
        let c1 = Color::from_srgb(0.2, 0.4, 0.6, 1.0);
        let c2 = Color::from_srgb(0.6, 0.4, 0.2, 1.0);
        let seed1 = harmony_seed_from_color(c1);
        let seed1_repeat = harmony_seed_from_color(c1);
        let seed2 = harmony_seed_from_color(c2);
        assert_eq!(seed1, seed1_repeat);
        assert_ne!(seed1, seed2);
    }

    fn srgb_to_linear(v: f32) -> f32 {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    }
}
