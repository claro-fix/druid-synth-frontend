//! Event adapters: convert DOM events to small typed payloads.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WheelPayload {
    pub delta_y: f64,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MousePayload {
    pub x: f64,
    pub y: f64,
    pub button: i16,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyPayload {
    pub key: char, // simplified for arrows/space we’ll map separately
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

#[cfg(target_arch = "wasm32")]
pub mod web {
    use super::*;
    use web_sys::{KeyboardEvent, MouseEvent, WheelEvent};

    pub fn wheel_payload(e: &WheelEvent) -> WheelPayload {
        WheelPayload {
            delta_y: e.delta_y(),
            ctrl: e.ctrl_key(),
            shift: e.shift_key(),
            alt: e.alt_key(),
        }
    }

    pub fn mouse_payload(e: &MouseEvent) -> MousePayload {
        MousePayload {
            x: e.client_x() as f64,
            y: e.client_y() as f64,
            button: e.button(),
            ctrl: e.ctrl_key(),
            shift: e.shift_key(),
            alt: e.alt_key(),
        }
    }

    pub fn key_payload(e: &KeyboardEvent) -> KeyPayload {
        let mut ch = '\0';
        // Map common keys by code; for now, use key().chars().next()
        if let Some(c) = e.key().chars().next() {
            ch = c;
        }
        KeyPayload {
            key: ch,
            ctrl: e.ctrl_key(),
            shift: e.shift_key(),
            alt: e.alt_key(),
        }
    }
}
