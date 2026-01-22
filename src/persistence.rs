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

// When persistence or wasm target not active, storage access is disabled; callers branch on cfg.

#[cfg(all(feature = "persist", target_arch = "wasm32"))]
pub fn set_str(name: &str, value: &str) {
    if let Some(s) = storage() {
        let _ = s.set_item(&key(name), value);
    }
}

#[cfg(all(feature = "persist", target_arch = "wasm32"))]
fn corrupt_key(name: &str) -> String {
    format!("{NS}:corrupt:{name}")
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
    if let Some(raw) = get_str(name) {
        match serde_json::from_str::<T>(&raw) {
            Ok(v) => Some(v),
            Err(_) => {
                // Quarantine corrupt value for inspection
                #[cfg(all(feature = "persist", target_arch = "wasm32"))]
                {
                    if let Some(store) = storage() {
                        let _ = store.set_item(&corrupt_key(name), &raw);
                    }
                }
                None
            }
        }
    } else {
        None
    }
}

// --- Render trigger policy ---------------------------------------------------------
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderTriggerPolicy {
    AutoOnChange,
    AutoDebounced,
    AutoImmediate,
    Manual,
}

impl RenderTriggerPolicy {
    pub fn code(&self) -> &'static str {
        match self {
            Self::AutoOnChange => "auto",
            Self::AutoDebounced => "debounced",
            Self::AutoImmediate => "auto_immediate",
            Self::Manual => "manual",
        }
    }
    pub fn from_code(s: &str) -> Self {
        match s {
            "auto" => Self::AutoOnChange,
            "debounced" => Self::AutoDebounced,
            "auto_immediate" => Self::AutoImmediate,
            "manual" => Self::Manual,
            _ => {
                #[cfg(target_arch = "wasm32")]
                {
                    web_sys::console::warn_1(&wasm_bindgen::JsValue::from_str(&format!("unknown render policy code '{}' , defaulting to 'debounced'", s)));
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    eprintln!("[pfse] unknown render policy code '{}' , defaulting to 'debounced'", s);
                }
                Self::AutoDebounced
            }
        }
    }
}

pub fn get_render_trigger_policy() -> RenderTriggerPolicy {
    if let Some(s) = get_str("render_trigger_policy") {
        RenderTriggerPolicy::from_code(&s)
    } else {
        RenderTriggerPolicy::AutoDebounced
    }
}

pub fn set_render_trigger_policy(p: &RenderTriggerPolicy) {
    set_str("render_trigger_policy", p.code());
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
    pub const COLOR_STRIP: &str = "color_strip"; // array<hex string>
    pub const ACTIVATIONS_EDIT: &str = "acts:edit";
    // App settings (flat keys)
    pub const THEME: &str = "theme"; // "Dark" | "Light"
    pub const RENDER_TRIGGER_POLICY: &str = "render_trigger_policy"; // "OnDemand"|"Debounced"|"OnRelease"
    pub const RENDER_DEBOUNCE_MS: &str = "render_debounce_ms"; // number
    pub const DEFAULT_RENDER_DEBOUNCE_MS: u32 = 400; // default debounce time
    pub const HISTORY_K: &str = "history_k"; // number
    pub const MAX_HISTORY: &str = "max_history"; // number
    pub const DEFAULT_RENDER_PX: &str = "default_render_px"; // number (512..5600)
    pub const DEFAULT_THETA_MODE: &str = "default_theta_mode"; // enum string
    pub const CUSTOM_THETA_MIN: &str = "custom_theta_min"; // float
    pub const CUSTOM_THETA_MAX: &str = "custom_theta_max"; // float
    pub const ZOOM_SNAPS: &str = "zoom_snaps"; // array<float>
    pub const GRANULARITY_UNITS: &str = "granularity_units"; // number (N) or encoded custom json
    pub const ENABLE_SHORTCUT_HINTS: &str = "enable_shortcut_hints"; // bool
    pub const EXPORT_INCLUDE_LABEL: &str = "export_include_label"; // bool
    pub const EXPORT_FORMAT: &str = "export_format"; // "PNG"
    pub const EXPORT_FILENAME_PATTERN: &str = "export_filename_pattern"; // string
    pub const EXPORT_EMBED_METADATA: &str = "export_embed_metadata"; // bool
    pub const EXPORT_DPI: &str = "export_dpi"; // number
    pub const AUDIO_CUES_ENABLED: &str = "audio_cues_enabled"; // bool
    pub const NOTIFY_DURATION_DECAY: &str = "notify_duration_decay"; // f32
    pub const NOTIFY_F0_NORM: &str = "notify_f0_norm"; // f32 in [0,1]
    pub const NOTIFY_DYN_RANGE: &str = "notify_dyn_range"; // f32 in [0,1]
                                                           // Baseline (feature: persist) — PF Synth Params panel
    pub const PRESET_SCALE_PX: &str = "preset_scale_px"; // number (12..5600)
    pub const PRESET_EVOL_ALPHA: &str = "preset_evolution_alpha"; // f32 in [0,1]
    pub const PRESET_EVOL_BETA: &str = "preset_evolution_beta"; // f32 in [0,1]
    pub const PRESET_YARN_ALPHA: &str = "preset_yarn_alpha"; // f32 in [0,1]
    pub const PRESET_YARN_BETA: &str = "preset_yarn_beta"; // f32 in [0,1]
                                                           // Consolidated parameter keys
    pub const PARAM_C: &str = "param_c"; // u32 in [1,12]
    pub const BASELINE_SNAPSHOT: &str = "baseline_snapshot"; // JSON blob
}

// Note: Historical migration/backup logic is intentionally not present per policy. No purge is required.

#[cfg(not(feature = "persist"))]
pub mod keys {
    // Empty placeholders so code compiles; persistence disabled.
    pub const VIEW_STATE: &str = "";
    pub const ACTIVATIONS_RES: &str = "";
    pub const ACTIVATIONS_VALUES: &str = "";
    pub const ACTIVATIONS_MUTED: &str = "";
    pub const COLOR_STRIP: &str = "";
    pub const ACTIVATIONS_EDIT: &str = "";
    // Settings: placeholders (persistence disabled)
    pub const THEME: &str = "";
    pub const RENDER_TRIGGER_POLICY: &str = "";
    pub const RENDER_DEBOUNCE_MS: &str = "";
    pub const DEFAULT_RENDER_DEBOUNCE_MS: u32 = 400; // default debounce fallback when persistence is disabled
    pub const HISTORY_K: &str = "";
    pub const MAX_HISTORY: &str = "";
    pub const DEFAULT_RENDER_PX: &str = "";
    pub const DEFAULT_THETA_MODE: &str = "";
    pub const CUSTOM_THETA_MIN: &str = "";
    pub const CUSTOM_THETA_MAX: &str = "";
    pub const ZOOM_SNAPS: &str = "";
    pub const GRANULARITY_UNITS: &str = "";
    pub const ENABLE_SHORTCUT_HINTS: &str = "";
    pub const EXPORT_INCLUDE_LABEL: &str = "";
    pub const EXPORT_FORMAT: &str = "";
    pub const EXPORT_FILENAME_PATTERN: &str = "";
    pub const EXPORT_EMBED_METADATA: &str = "";
    pub const EXPORT_DPI: &str = "";
    pub const AUDIO_CUES_ENABLED: &str = "";
    pub const PRESET_SCALE_PX: &str = "";
    pub const PRESET_EVOL_ALPHA: &str = "";
    pub const PRESET_EVOL_BETA: &str = "";
    pub const PRESET_YARN_ALPHA: &str = "";
    pub const PRESET_YARN_BETA: &str = "";
    pub const PARAM_C: &str = "";
    pub const BASELINE_SNAPSHOT: &str = "";
}

// Typed helpers (JSON scalars/arrays where natural). When persistence is disabled, get_* return defaults and set_* are no-ops.

#[cfg(feature = "persist")]
pub fn set_bool(name: &str, value: bool) {
    set_json(name, &value);
}
#[cfg(not(feature = "persist"))]
pub fn set_bool(_name: &str, _value: bool) {}

#[cfg(feature = "persist")]
pub fn get_bool(name: &str, default: bool) -> bool {
    get_json::<bool>(name).unwrap_or(default)
}
#[cfg(not(feature = "persist"))]
pub fn get_bool(_name: &str, default: bool) -> bool {
    default
}

#[cfg(feature = "persist")]
pub fn set_u32(name: &str, value: u32) {
    set_json(name, &value);
}
#[cfg(not(feature = "persist"))]
pub fn set_u32(_name: &str, _value: u32) {}

#[cfg(feature = "persist")]
pub fn get_u32(name: &str, default: u32) -> u32 {
    get_json::<u32>(name).unwrap_or(default)
}
#[cfg(not(feature = "persist"))]
pub fn get_u32(_name: &str, default: u32) -> u32 {
    default
}

#[cfg(feature = "persist")]
pub fn set_f32(name: &str, value: f32) {
    set_json(name, &value);
}
#[cfg(not(feature = "persist"))]
pub fn set_f32(_name: &str, _value: f32) {}

#[cfg(feature = "persist")]
pub fn get_f32(name: &str, default: f32) -> f32 {
    get_json::<f32>(name).unwrap_or(default)
}
#[cfg(not(feature = "persist"))]
pub fn get_f32(_name: &str, default: f32) -> f32 {
    default
}

#[cfg(feature = "persist")]
pub fn set_string(name: &str, value: &str) {
    set_str(name, value);
}
#[cfg(not(feature = "persist"))]
pub fn set_string(_name: &str, _value: &str) {}

#[cfg(feature = "persist")]
pub fn get_string(name: &str, default: &str) -> String {
    get_str(name).unwrap_or_else(|| default.to_string())
}
#[cfg(not(feature = "persist"))]
pub fn get_string(_name: &str, default: &str) -> String {
    default.to_string()
}

#[cfg(feature = "persist")]
pub fn set_f32_array(name: &str, values: &[f32]) {
    set_json(name, &values);
}
#[cfg(not(feature = "persist"))]
pub fn set_f32_array(_name: &str, _values: &[f32]) {}

#[cfg(feature = "persist")]
pub fn get_f32_array(name: &str, default: &[f32]) -> Vec<f32> {
    get_json::<Vec<f32>>(name).unwrap_or_else(|| default.to_vec())
}
#[cfg(not(feature = "persist"))]
pub fn get_f32_array(_name: &str, default: &[f32]) -> Vec<f32> {
    default.to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_policy_code_roundtrip() {
        let policies = [RenderTriggerPolicy::AutoOnChange, RenderTriggerPolicy::AutoDebounced, RenderTriggerPolicy::AutoImmediate, RenderTriggerPolicy::Manual];
        for p in policies.iter() {
            let code = p.code();
            let back = RenderTriggerPolicy::from_code(code);
            assert_eq!(&back, p);
        }
    }

    #[test]
    fn unknown_policy_defaults_to_debounced() {
        let back = RenderTriggerPolicy::from_code("unknown-policy-code");
        assert_eq!(back, RenderTriggerPolicy::AutoDebounced);
    }

    // These tests validate default-returning behavior when persistence is disabled.
    // They compile and run in native test builds where the `persist` feature is not set.
    #[cfg(not(feature = "persist"))]
    mod no_persist_defaults {
        use super::*;

        #[test]
        fn get_bool_returns_default_without_persist() {
            assert_eq!(get_bool("any", true), true);
            assert_eq!(get_bool("any", false), false);
        }

        #[test]
        fn get_u32_returns_default_without_persist() {
            assert_eq!(get_u32("x", 42), 42);
        }

        #[test]
        fn get_f32_returns_default_without_persist() {
            assert!((get_f32("y", 3.14) - 3.14).abs() < 1e-6);
        }

        #[test]
        fn get_string_returns_default_without_persist() {
            assert_eq!(get_string("z", "abc"), "abc".to_string());
        }

        #[test]
        fn get_f32_array_returns_default_without_persist() {
            let d = [0.5, 1.0, 2.0, 3.0];
            assert_eq!(get_f32_array("snaps", &d), d);
        }
    }
}
