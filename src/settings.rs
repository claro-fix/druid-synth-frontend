use yew::prelude::*;

// When the 'persist' feature is enabled, prefer flat pfse:* keys via the persistence module.
#[cfg(feature = "persist")]
use crate::persistence;

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize, Debug)]
pub struct AppSettings {
    pub show_recent_in_canvas: bool,
    pub history_k: usize,
    pub version: u8,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self { show_recent_in_canvas: true, history_k: 8, version: 1 }
    }
}

fn load_settings() -> AppSettings {
    // Prefer flat-key persistence when enabled; otherwise return defaults (no storage access).
    #[cfg(all(feature = "persist", target_arch = "wasm32"))]
    {
        let value = persistence::get_bool(persistence::keys::SHOW_RECENT_IN_CANVAS, AppSettings::default().show_recent_in_canvas);
        let hk = persistence::get_u32(persistence::keys::HISTORY_K, AppSettings::default().history_k as u32) as usize;
        let hk = hk.clamp(2, 64);
        return AppSettings { show_recent_in_canvas: value, history_k: hk, version: 1 };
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
        persistence::set_u32(persistence::keys::HISTORY_K, s.history_k as u32);
    }
}

#[derive(Clone, PartialEq)]
pub struct AppSettingsContext {
    pub settings: AppSettings,
    pub set_show_recent_in_canvas: Callback<bool>,
    pub set_history_k: Callback<usize>,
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
    let set_history_k = {
        let state = state.clone();
        Callback::from(move |k: usize| {
            let mut next = (*state).clone();
            next.history_k = k.clamp(2, 64);
            state.set(next);
        })
    };
    let ctx = AppSettingsContext { settings: (*state).clone(), set_show_recent_in_canvas: set_recent, set_history_k };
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
