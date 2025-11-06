//! Persistence helpers using web LocalStorage. Feature-gated.
//! Enable with `--features persist` (recommended only for wasm builds).

#[cfg(feature = "persist")]
const NS: &str = "pfse"; // pf-synth editor namespace

#[cfg(feature = "persist")]
fn key(name: &str) -> String {
    format!("{NS}:{name}")
}

#[cfg(all(feature = "persist", target_arch = "wasm32"))]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window().and_then(|w| w.local_storage().ok()).flatten()
}

#[cfg(not(all(feature = "persist", target_arch = "wasm32")))]
fn storage() -> Option<()> {
    None
}

#[cfg(all(feature = "persist", target_arch = "wasm32"))]
pub fn set_str(name: &str, value: &str) {
    if let Some(s) = storage() {
        let _ = s.set_item(&key(name), value);
    }
}

#[cfg(all(feature = "persist", target_arch = "wasm32"))]
pub fn get_str(name: &str) -> Option<String> {
    storage().and_then(|s| s.get_item(&key(name)).ok()).flatten()
}

#[cfg(not(all(feature = "persist", target_arch = "wasm32")))]
pub fn set_str(_name: &str, _value: &str) {}

#[cfg(not(all(feature = "persist", target_arch = "wasm32")))]
pub fn get_str(_name: &str) -> Option<String> {
    None
}

#[cfg(feature = "persist")]
pub fn set_json<T: serde::Serialize>(name: &str, value: &T) {
    if let Ok(s) = serde_json::to_string(value) {
        set_str(name, &s);
    }
}

#[cfg(feature = "persist")]
pub fn get_json<T: for<'de> serde::Deserialize<'de>>(name: &str) -> Option<T> {
    get_str(name).and_then(|s| serde_json::from_str::<T>(&s).ok())
}

#[cfg(not(feature = "persist"))]
pub fn set_json<T: serde::Serialize>(_name: &str, _value: &T) {}

#[cfg(not(feature = "persist"))]
pub fn get_json<T: for<'de> serde::Deserialize<'de>>(_name: &str) -> Option<T> {
    None
}

// Common keys only when persistence active
#[cfg(feature = "persist")]
pub mod keys {
    pub const VIEW_STATE: &str = "view"; // center/zoom
    pub const ACTIVATIONS_RES: &str = "acts:res";
    pub const ACTIVATIONS_VALUES: &str = "acts:vals";
    pub const ACTIVATIONS_MUTED: &str = "acts:muted";
    pub const ACTIVATIONS_EDIT: &str = "acts:edit";
}

#[cfg(not(feature = "persist"))]
pub mod keys {
    // Empty placeholders so code compiles; persistence disabled.
    pub const VIEW_STATE: &str = "";
    pub const ACTIVATIONS_RES: &str = "";
    pub const ACTIVATIONS_VALUES: &str = "";
    pub const ACTIVATIONS_MUTED: &str = "";
    pub const ACTIVATIONS_EDIT: &str = "";
}
