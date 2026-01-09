use yew::prelude::*;
use wasm_bindgen::JsCast; // for Event::dyn_ref::<KeyboardEvent>()

#[derive(Clone, PartialEq)]
pub struct NotificationApi {
    pub play_start: Callback<()>,
    pub play_complete: Callback<()>,
    pub play_error: Callback<()>,
    pub play_manual: Callback<()>,
}

#[derive(Properties, PartialEq)]
pub struct NotificationBoundaryProps {
    #[prop_or_default]
    pub children: Children,
}

#[function_component(NotificationBoundary)]
pub fn notification_boundary(props: &NotificationBoundaryProps) -> Html {
    let settings_ctx = use_context::<crate::settings::AppSettingsContext>();
    let settings_ctx = match settings_ctx {
        Some(c) => c,
        None => return html! { for props.children.iter() },
    };

    // Toast API context (if mounted) captured once; don't call hooks inside handlers.
    let toast_api = use_context::<crate::components::toast::ToastApi>();

    // Keep local previous snapshot to detect transitions
    let prev_in_flight = use_state(|| false);
    let last_error_count_seen = use_state(|| 0u64);
    let last_trigger_seen = use_state(|| None as Option<String>);
    let svc = crate::render_orchestrator::use_render_orchestrator();

    // Poll orchestrator metrics and trigger cues on transitions
    {
        let prev_in_flight = prev_in_flight.clone();
        let last_error_count_seen = last_error_count_seen.clone();
        let last_trigger_seen = last_trigger_seen.clone();
        let settings_ctx_clone = settings_ctx.clone();
        use_effect_with((), move |_| {
            let interval = gloo::timers::callback::Interval::new(300, move || {
                if let Some(s) = svc.as_ref() {
                    let m = s.snapshot().metrics;
                    let now_f = m.in_flight;
                    let was_f = *prev_in_flight;
                    if !was_f && now_f {
                        crate::audio_cues::play_cue(&settings_ctx_clone.settings, crate::audio_cues::Cue::Start);
                        prev_in_flight.set(true);
                    } else if was_f && !now_f {
                        // Completion path: play Complete unless a recent error was recorded for this cycle.
                        crate::audio_cues::play_cue(&settings_ctx_clone.settings, crate::audio_cues::Cue::Complete);
                        prev_in_flight.set(false);
                    }
                    // Error detection: play error cue on new error count
                    if m.last_error_count > *last_error_count_seen {
                        crate::audio_cues::play_cue(&settings_ctx_clone.settings, crate::audio_cues::Cue::Error);
                        last_error_count_seen.set(m.last_error_count);
                    }
                    // Manual trigger detection: if last_trigger_kind flips to ExplicitUserRequest while not in-flight, play manual cue.
                    if let Some(kind) = m.last_trigger_kind.clone() {
                        let prev_kind = (*last_trigger_seen).clone();
                        if prev_kind.as_deref() != Some(&kind) && kind.contains("ExplicitUserRequest") {
                            crate::audio_cues::play_cue(&settings_ctx_clone.settings, crate::audio_cues::Cue::Manual);
                        }
                        last_trigger_seen.set(Some(kind));
                    }
                }
            });
            move || drop(interval)
        });
    }

    // Global key bindings: Alt+A toggles audio cues; Alt+Shift+? speaks help (fallback toast)
    {
        let settings_ctx = settings_ctx.clone();
        let toast_api = toast_api.clone();
        use_effect_with((), move |_| {
            let Some(window) = web_sys::window() else {
                let cleanup: Box<dyn FnOnce()> = Box::new(|| {});
                return cleanup;
            };
            let handler = gloo::events::EventListener::new(&window, "keydown", move |e| {
                if let Some(ke) = e.dyn_ref::<web_sys::KeyboardEvent>() {
                    let alt = ke.alt_key();
                    let shift = ke.shift_key();
                    if alt && !shift && (ke.key().eq_ignore_ascii_case("a")) {
                        let next = !settings_ctx.settings.audio_cues_enabled;
                        settings_ctx.set_audio_cues_enabled.emit(next);
                        // Toast announce new state
                        if let Some(api) = toast_api.clone() {
                            let msg = if next { "Audio cues enabled" } else { "Audio cues disabled" };
                            api.add.emit(crate::components::toast::ToastRequest {
                                message: msg.into(),
                                action_label: None,
                                on_action: None,
                                kind: Some(crate::components::toast::ToastKind::Info),
                                duration_ms: None,
                            });
                        }
                    }
                    if alt && shift && (ke.key() == "?") {
                        let help_text = "Audio cues: Alt+A toggles; tones on start, complete, error, manual";
                        let spoken = crate::a11y_audio_help::speak(help_text);
                        if !spoken {
                            if let Some(api) = toast_api.clone() {
                                api.add.emit(crate::components::toast::ToastRequest {
                                    message: help_text.into(),
                                    action_label: None,
                                    on_action: None,
                                    kind: Some(crate::components::toast::ToastKind::Info),
                                    duration_ms: None,
                                });
                            }
                        }
                    }
                }
            });
            let cleanup: Box<dyn FnOnce()> = Box::new(move || drop(handler));
            cleanup
        });
    }

    let api = NotificationApi {
        play_start: {
            let s = settings_ctx.settings.clone();
            Callback::from(move |_: ()| crate::audio_cues::play_cue(&s, crate::audio_cues::Cue::Start))
        },
        play_complete: {
            let s = settings_ctx.settings.clone();
            Callback::from(move |_: ()| crate::audio_cues::play_cue(&s, crate::audio_cues::Cue::Complete))
        },
        play_error: {
            let s = settings_ctx.settings.clone();
            Callback::from(move |_: ()| crate::audio_cues::play_cue(&s, crate::audio_cues::Cue::Error))
        },
        play_manual: {
            let s = settings_ctx.settings.clone();
            Callback::from(move |_: ()| crate::audio_cues::play_cue(&s, crate::audio_cues::Cue::Manual))
        },
    };

    html! { <ContextProvider<NotificationApi> context={api}>{ for props.children.iter() }</ContextProvider<NotificationApi>> }
}
