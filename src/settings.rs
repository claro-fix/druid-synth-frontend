use yew::prelude::*;

// When the 'persist' feature is enabled, prefer flat pfse:* keys via the persistence module (Task 05).
#[cfg(feature = "persist")]
use crate::persistence;

// Legacy blob key (pre-Task 05); read-only for migration when 'persist' is enabled on wasm.
const LEGACY_SETTINGS_BLOB: &str = "pfse:settings:ui";

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize, Debug)]
pub struct AppSettings {
    pub show_recent_in_canvas: bool,
    pub version: u8,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self { show_recent_in_canvas: true, version: 1 }
    }
}

fn load_settings() -> AppSettings {
    // Prefer flat-key persistence when enabled; otherwise return defaults (no storage access).
    #[cfg(all(feature = "persist", target_arch = "wasm32"))]
    {
        // 1) Try authoritative flat key first.
        let mut value = persistence::get_bool(persistence::keys::SHOW_RECENT_IN_CANVAS, AppSettings::default().show_recent_in_canvas);

        // 2) One-time migration shim: if flat key missing but legacy blob exists, hydrate flat key from blob.
        let ls = web_sys::window().and_then(|w| w.local_storage().ok()).flatten();
        if let Some(ls) = ls {
            let flat_present = persistence::get_str(persistence::keys::SHOW_RECENT_IN_CANVAS).is_some();
            if !flat_present {
                if let Ok(Some(raw)) = ls.get_item(LEGACY_SETTINGS_BLOB) {
                    if let Ok(parsed) = serde_json::from_str::<AppSettings>(&raw) {
                        value = parsed.show_recent_in_canvas;
                        persistence::set_bool(persistence::keys::SHOW_RECENT_IN_CANVAS, value);
                    }
                }
            }
        }
        return AppSettings { show_recent_in_canvas: value, version: 1 };
    }

    // Fallback (no persistence feature): do not touch storage; keep deterministic defaults.
    #[cfg(not(all(feature = "persist", target_arch = "wasm32")))]
    {
        AppSettings::default()
    }
}

fn save_settings(_s: &AppSettings) {
    // Only persist when the feature is enabled; write the authoritative flat key.
    #[cfg(all(feature = "persist", target_arch = "wasm32"))]
    {
        persistence::set_bool(persistence::keys::SHOW_RECENT_IN_CANVAS, s.show_recent_in_canvas);
    }
}

#[derive(Clone, PartialEq)]
pub struct AppSettingsContext {
    pub settings: AppSettings,
    pub set_show_recent_in_canvas: Callback<bool>,
}

#[derive(Properties, PartialEq)]
pub struct SettingsProviderProps {
    #[prop_or_default]
    pub children: Children,
}

#[function_component(SettingsProvider)]
pub fn settings_provider(props: &SettingsProviderProps) -> Html {
    let state = use_state(load_settings);
    // Effect: persist on change
    {
        let state = state.clone();
        use_effect(move || {
            save_settings(&state);
            || {}
        });
    }
    let set_recent = {
        let state = state.clone();
        Callback::from(move |v: bool| {
            let mut next = (*state).clone();
            next.show_recent_in_canvas = v;
            state.set(next);
        })
    };
    let ctx = AppSettingsContext { settings: (*state).clone(), set_show_recent_in_canvas: set_recent };
    html! { <ContextProvider<AppSettingsContext> context={ctx}>{ for props.children.iter() }</ContextProvider<AppSettingsContext>> }
}

// Helper (inlineable) removed: directly call `use_context::<AppSettingsContext>()` where needed.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_roundtrip_serialization() {
        let d = AppSettings::default();
        let raw = serde_json::to_string(&d).unwrap();
        let back: AppSettings = serde_json::from_str(&raw).unwrap();
        assert_eq!(d, back);
    }
}
