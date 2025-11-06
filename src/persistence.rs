//! Persistence helpers using web LocalStorage.
//! In tests (non-wasm), these functions are no-ops or return None.

const NS: &str = "pfse"; // pf-synth editor namespace

fn key(name: &str) -> String {
    format!("{NS}:{name}")
}

#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()
        .and_then(|w| w.local_storage().ok())
        .flatten()
}

#[cfg(not(target_arch = "wasm32"))]
fn storage() -> Option<()> { None }

#[cfg(target_arch = "wasm32")]
pub fn set_str(name: &str, value: &str) {
    if let Some(s) = storage() { let _ = s.set_item(&key(name), value); }
}

#[cfg(target_arch = "wasm32")]
pub fn get_str(name: &str) -> Option<String> {
    storage().and_then(|s| s.get_item(&key(name)).ok()).flatten()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn set_str(_name: &str, _value: &str) {}

#[cfg(not(target_arch = "wasm32"))]
pub fn get_str(_name: &str) -> Option<String> { None }

pub fn set_json<T: serde::Serialize>(name: &str, value: &T) {
    if let Ok(s) = serde_json::to_string(value) {
        set_str(name, &s);
    }
}

pub fn get_json<T: for<'de> serde::Deserialize<'de>>(name: &str) -> Option<T> {
    get_str(name).and_then(|s| serde_json::from_str::<T>(&s).ok())
}

// Common keys
pub mod keys {
    pub const VIEW_STATE: &str = "view"; // center/zoom
    pub const ACTIVATIONS_RES: &str = "acts:res";
    pub const ACTIVATIONS_VALUES: &str = "acts:vals";
    pub const ACTIVATIONS_MUTED: &str = "acts:muted";
    pub const ACTIVATIONS_EDIT: &str = "acts:edit";
}
