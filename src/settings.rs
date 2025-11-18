use yew::prelude::*;

// When the 'persist' feature is enabled, prefer flat pfse:* keys via the persistence module.
#[cfg(feature = "persist")]
use crate::persistence;

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize, Debug)]
pub struct AppSettings {
    pub show_recent_in_canvas: bool,
    pub history_k: usize,
    pub max_history: usize,
    pub version: u8,
    pub audio_cues_enabled: bool,
    pub notify_duration_decay: f32,
    pub notify_f0_norm: f32,
    pub notify_dyn_range: f32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            show_recent_in_canvas: true,
            history_k: 8,
            max_history: 32,
            version: 1,
            audio_cues_enabled: true,
            notify_duration_decay: 5.0,
            notify_f0_norm: 0.5,
            notify_dyn_range: 0.6,
        }
    }
}

fn load_settings() -> AppSettings {
    // Prefer flat-key persistence when enabled; otherwise return defaults (no storage access).
    #[cfg(all(feature = "persist", target_arch = "wasm32"))]
    {
        let value = persistence::get_bool(persistence::keys::SHOW_RECENT_IN_CANVAS, AppSettings::default().show_recent_in_canvas);
        let hk = persistence::get_u32(persistence::keys::HISTORY_K, AppSettings::default().history_k as u32) as usize;
        let hk = hk.clamp(2, 64);
        let mh = persistence::get_u32(persistence::keys::MAX_HISTORY, AppSettings::default().max_history as u32) as usize;
        let mh = mh.clamp(hk.max(2), 256);
        let audio_on = persistence::get_bool(persistence::keys::AUDIO_CUES_ENABLED, AppSettings::default().audio_cues_enabled);
        let decay = persistence::get_f32(persistence::keys::NOTIFY_DURATION_DECAY, AppSettings::default().notify_duration_decay).clamp(2.0, 10.0);
        let f0 = persistence::get_f32(persistence::keys::NOTIFY_F0_NORM, AppSettings::default().notify_f0_norm).clamp(0.0, 1.0);
        let dynr = persistence::get_f32(persistence::keys::NOTIFY_DYN_RANGE, AppSettings::default().notify_dyn_range).clamp(0.0, 1.0);
        return AppSettings {
            show_recent_in_canvas: value,
            history_k: hk,
            max_history: mh,
            version: 1,
            audio_cues_enabled: audio_on,
            notify_duration_decay: decay,
            notify_f0_norm: f0,
            notify_dyn_range: dynr,
        };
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
        let s = _s; // use cfg-local binding to satisfy lints when feature enabled
        persistence::set_bool(persistence::keys::SHOW_RECENT_IN_CANVAS, s.show_recent_in_canvas);
        persistence::set_u32(persistence::keys::HISTORY_K, s.history_k as u32);
        persistence::set_u32(persistence::keys::MAX_HISTORY, s.max_history as u32);
        persistence::set_bool(persistence::keys::AUDIO_CUES_ENABLED, s.audio_cues_enabled);
        persistence::set_f32(persistence::keys::NOTIFY_DURATION_DECAY, s.notify_duration_decay.clamp(2.0, 10.0));
        persistence::set_f32(persistence::keys::NOTIFY_F0_NORM, s.notify_f0_norm.clamp(0.0, 1.0));
        persistence::set_f32(persistence::keys::NOTIFY_DYN_RANGE, s.notify_dyn_range.clamp(0.0, 1.0));
    }
}

#[derive(Clone, PartialEq)]
pub struct AppSettingsContext {
    pub settings: AppSettings,
    pub set_show_recent_in_canvas: Callback<bool>,
    pub set_history_k: Callback<usize>,
    pub set_max_history: Callback<usize>,
    pub set_audio_cues_enabled: Callback<bool>,
    pub set_notify_duration_decay: Callback<f32>,
    pub set_notify_f0_norm: Callback<f32>,
    pub set_notify_dyn_range: Callback<f32>,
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
            // Ensure max_history >= history_k
            if next.max_history < next.history_k {
                next.max_history = next.history_k;
            }
            state.set(next);
        })
    };
    let set_max_history = {
        let state = state.clone();
        Callback::from(move |cap: usize| {
            let mut next = (*state).clone();
            let cap = cap.clamp(2, 256);
            next.max_history = cap.max(next.history_k);
            state.set(next);
        })
    };
    let set_audio = {
        let state = state.clone();
        Callback::from(move |v: bool| {
            let mut next = (*state).clone();
            next.audio_cues_enabled = v;
            state.set(next);
        })
    };
    let set_decay = {
        let state = state.clone();
        Callback::from(move |x: f32| {
            let mut next = (*state).clone();
            next.notify_duration_decay = x.clamp(2.0, 10.0);
            state.set(next);
        })
    };
    let set_f0 = {
        let state = state.clone();
        Callback::from(move |v: f32| {
            let mut next = (*state).clone();
            next.notify_f0_norm = v.clamp(0.0, 1.0);
            state.set(next);
        })
    };
    let set_dyn = {
        let state = state.clone();
        Callback::from(move |v: f32| {
            let mut next = (*state).clone();
            next.notify_dyn_range = v.clamp(0.0, 1.0);
            state.set(next);
        })
    };
    let ctx = AppSettingsContext {
        settings: (*state).clone(),
        set_show_recent_in_canvas: set_recent,
        set_history_k,
        set_max_history,
        set_audio_cues_enabled: set_audio,
        set_notify_duration_decay: set_decay,
        set_notify_f0_norm: set_f0,
        set_notify_dyn_range: set_dyn,
    };
    html! { <ContextProvider<AppSettingsContext> context={ctx}>{ for props.children.iter() }</ContextProvider<AppSettingsContext>> }
}

// Helper (inlineable) no longer used: call `use_context::<AppSettingsContext>()` directly where needed.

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
