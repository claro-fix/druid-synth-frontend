use yew::prelude::*;

use crate::components::toast::{ToastApi, ToastRequest};
use crate::components::settings::helpers::DEFAULT_ZOOM_SNAPS;

// Defaults from PLAN.md
const DEFAULT_THEME: &str = "Dark"; // Dark|Light
const DEFAULT_RENDER_POLICY: &str = "debounced"; // persistence code for AutoDebounced
const DEFAULT_RENDER_DEBOUNCE_MS: u32 = 300;
const DEFAULT_SHOW_RECENT_IN_CANVAS: bool = true;
const DEFAULT_HISTORY_K: u32 = 8;
const DEFAULT_MAX_HISTORY: u32 = 64;
const DEFAULT_RENDER_PX: u32 = 1400;
const DEFAULT_THETA_MODE: &str = "FullSdFull";
const DEFAULT_THETA_MIN: f32 = 0.0;
const DEFAULT_THETA_MAX: f32 = 0.0;
// moved to settings::helpers as DEFAULT_ZOOM_SNAPS
const DEFAULT_SHORTCUT_HINTS: bool = true;
const DEFAULT_EXPORT_INCLUDE_LABEL: bool = true;
const DEFAULT_EXPORT_FORMAT: &str = "PNG";
const DEFAULT_EXPORT_FILENAME_PATTERN: &str = "{label}--{hash8}.png";
const DEFAULT_EXPORT_EMBED_METADATA: bool = false;
const DEFAULT_EXPORT_DPI: u32 = 96; // Common default; 0 means disabled
const DEFAULT_AUDIO_CUES_ENABLED: bool = true;

fn clamp_debounce_ms(v: u32) -> u32 {
    v.clamp(30, 2000)
}
fn clamp_ge_one(v: u32) -> u32 {
    v.max(1)
}

// parse_zoom_snaps_str and format_zoom_snaps moved to settings::helpers

#[allow(dead_code)]
fn canonicalize_theta(minv: f32, maxv: f32) -> (f32, f32) {
    if minv > maxv {
        (maxv, minv)
    } else {
        (minv, maxv)
    }
}

#[function_component(SettingsPanel)]
pub fn settings_panel() -> Html {
    // Toast API for notifications
    let toast_api = use_context::<ToastApi>();

    // General state/load
    let app_ctx = use_context::<crate::settings::AppSettingsContext>();

    // Theme moved into ThemeSection component

    // Render policy + debounce moved into RenderPolicySection

    // Default render size handled by RenderPolicySection; other controls are in child sections.

    // Shortcut hints
    let hints = crate::persistence::get_bool(crate::persistence::keys::ENABLE_SHORTCUT_HINTS, DEFAULT_SHORTCUT_HINTS);
    let on_hints = Callback::from(move |e: Event| {
        let inp = e.target_dyn_into::<web_sys::HtmlInputElement>().unwrap();
        crate::persistence::set_bool(crate::persistence::keys::ENABLE_SHORTCUT_HINTS, inp.checked());
    });

    // Export moved to ExportSection

    // Audio cues moved to AudioCuesSection

    // Reset helpers per section
    let section_reset = |section: &'static str, apply_defaults: Callback<()>, prev_snapshot: String| {
        if let Some(api) = toast_api.clone() {
            let undo_cb = {
                let prev = prev_snapshot.clone();
                Callback::from(move |_: ()| {
                    // naive JSON snapshot per section encoded as string; section-specific code parses
                    match section {
                        "general" => {
                            crate::persistence::set_string(crate::persistence::keys::THEME, DEFAULT_THEME);
                            crate::persistence::set_bool(crate::persistence::keys::ENABLE_SHORTCUT_HINTS, DEFAULT_SHORTCUT_HINTS);
                        }
                        _ => {}
                    }
                })
            };
            api.add.emit(ToastRequest {
                message: format!("{} reset.", section),
                action_label: Some("Undo"),
                on_action: Some(undo_cb),
                kind: Some(crate::components::toast::ToastKind::Info),
                duration_ms: None,
            });
        }
        apply_defaults.emit(());
    };

    let on_reset_general = {
        let app_ctx = app_ctx.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_| {
            let prev_theme = crate::persistence::get_string(crate::persistence::keys::THEME, DEFAULT_THEME);
            let prev_hints = crate::persistence::get_bool(crate::persistence::keys::ENABLE_SHORTCUT_HINTS, DEFAULT_SHORTCUT_HINTS);
            let prev_recent = app_ctx.as_ref().map(|c| c.settings.show_recent_in_canvas).unwrap_or(DEFAULT_SHOW_RECENT_IN_CANVAS);
            // Apply defaults
            crate::persistence::set_string(crate::persistence::keys::THEME, DEFAULT_THEME);
            crate::persistence::set_bool(crate::persistence::keys::ENABLE_SHORTCUT_HINTS, DEFAULT_SHORTCUT_HINTS);
            if let Some(ctx) = app_ctx.as_ref() {
                ctx.set_show_recent_in_canvas.emit(DEFAULT_SHOW_RECENT_IN_CANVAS);
            }
            #[cfg(target_arch = "wasm32")]
            if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                if let Some(body) = doc.body() {
                    let _ = body.class_list().remove_1("theme-light");
                    let _ = body.class_list().add_1("theme-dark");
                }
            }
            // Toast with Undo
            if let Some(api) = toast_api.clone() {
                let undo = {
                    let app_ctx = app_ctx.clone();
                    Callback::from(move |_: ()| {
                        crate::persistence::set_string(crate::persistence::keys::THEME, &prev_theme);
                        crate::persistence::set_bool(crate::persistence::keys::ENABLE_SHORTCUT_HINTS, prev_hints);
                        if let Some(ctx) = app_ctx.as_ref() {
                            ctx.set_show_recent_in_canvas.emit(prev_recent);
                        }
                        #[cfg(target_arch = "wasm32")]
                        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                            if let Some(body) = doc.body() {
                                let _ = body.class_list().remove_1("theme-dark");
                                let _ = body.class_list().remove_1("theme-light");
                                let _ = body.class_list().add_1(if prev_theme == "Light" { "theme-light" } else { "theme-dark" });
                            }
                        }
                    })
                };
                api.add.emit(ToastRequest {
                    message: "General reset".into(),
                    action_label: Some("Undo"),
                    on_action: Some(undo),
                    kind: Some(crate::components::toast::ToastKind::Info),
                    duration_ms: None,
                });
            }
        })
    };

    // Rendering reset
    let on_reset_rendering = {
        let toast_api = toast_api.clone();
        Callback::from(move |_| {
            // Capture current values at click time so Undo returns to the real previous state.
            let prev_policy = crate::persistence::get_render_trigger_policy();
            let prev_debounce = crate::persistence::get_u32(crate::persistence::keys::RENDER_DEBOUNCE_MS, DEFAULT_RENDER_DEBOUNCE_MS);
            let prev_px = crate::persistence::get_u32(crate::persistence::keys::DEFAULT_RENDER_PX, DEFAULT_RENDER_PX);

            // Apply defaults
            crate::persistence::set_render_trigger_policy(&crate::persistence::RenderTriggerPolicy::from_code(DEFAULT_RENDER_POLICY));
            crate::persistence::set_u32(crate::persistence::keys::RENDER_DEBOUNCE_MS, DEFAULT_RENDER_DEBOUNCE_MS);
            crate::persistence::set_u32(crate::persistence::keys::DEFAULT_RENDER_PX, DEFAULT_RENDER_PX);

            if let Some(api) = toast_api.clone() {
                let prev_policy_rc = std::rc::Rc::new(prev_policy);
                let undo = {
                    let prev_policy_rc = prev_policy_rc.clone();
                    Callback::from(move |_: ()| {
                        crate::persistence::set_render_trigger_policy(&*prev_policy_rc);
                        crate::persistence::set_u32(crate::persistence::keys::RENDER_DEBOUNCE_MS, prev_debounce);
                        crate::persistence::set_u32(crate::persistence::keys::DEFAULT_RENDER_PX, prev_px);
                    })
                };
                api.add.emit(ToastRequest {
                    message: "Rendering reset".into(),
                    action_label: Some("Undo"),
                    on_action: Some(undo),
                    kind: Some(crate::components::toast::ToastKind::Info),
                    duration_ms: None,
                });
            }
        })
    };

    // Canvas & Navigation reset
    let on_reset_canvas = {
        let app_ctx = app_ctx.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_| {
            let prev_recent = app_ctx.as_ref().map(|c| c.settings.show_recent_in_canvas).unwrap_or(DEFAULT_SHOW_RECENT_IN_CANVAS);
            let prev_snaps = crate::persistence::get_f32_array(crate::persistence::keys::ZOOM_SNAPS, DEFAULT_ZOOM_SNAPS);
            if let Some(ctx) = app_ctx.as_ref() {
                ctx.set_show_recent_in_canvas.emit(DEFAULT_SHOW_RECENT_IN_CANVAS);
            }
            crate::persistence::set_f32_array(crate::persistence::keys::ZOOM_SNAPS, DEFAULT_ZOOM_SNAPS);
            if let Some(api) = toast_api.clone() {
                let undo = {
                    let app_ctx = app_ctx.clone();
                    Callback::from(move |_: ()| {
                        crate::persistence::set_f32_array(crate::persistence::keys::ZOOM_SNAPS, &prev_snaps);
                        if let Some(ctx) = app_ctx.as_ref() {
                            ctx.set_show_recent_in_canvas.emit(prev_recent);
                        }
                    })
                };
                api.add.emit(ToastRequest {
                    message: "Canvas & Navigation reset".into(),
                    action_label: Some("Undo"),
                    on_action: Some(undo),
                    kind: Some(crate::components::toast::ToastKind::Info),
                    duration_ms: None,
                });
            }
        })
    };

    // History reset
    let on_reset_history = {
        let app_ctx = app_ctx.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_| {
            let (prev_k, prev_max) = if let Some(ctx) = app_ctx.as_ref() {
                (ctx.settings.history_k as u32, ctx.settings.max_history as u32)
            } else {
                (DEFAULT_HISTORY_K, DEFAULT_MAX_HISTORY)
            };
            if let Some(ctx) = app_ctx.as_ref() {
                ctx.set_history_k.emit(DEFAULT_HISTORY_K as usize);
                ctx.set_max_history.emit(DEFAULT_MAX_HISTORY as usize);
            }
            if let Some(api) = toast_api.clone() {
                let undo = {
                    let app_ctx = app_ctx.clone();
                    Callback::from(move |_: ()| {
                        if let Some(ctx) = app_ctx.as_ref() {
                            ctx.set_history_k.emit(prev_k as usize);
                            ctx.set_max_history.emit(prev_max as usize);
                        }
                    })
                };
                api.add.emit(ToastRequest {
                    message: "History reset".into(),
                    action_label: Some("Undo"),
                    on_action: Some(undo),
                    kind: Some(crate::components::toast::ToastKind::Info),
                    duration_ms: None,
                });
            }
        })
    };

    // Theta reset
    let on_reset_theta = {
        let toast_api = toast_api.clone();
        Callback::from(move |_| {
            let prev_mode = crate::persistence::get_string(crate::persistence::keys::DEFAULT_THETA_MODE, DEFAULT_THETA_MODE);
            let prev_min = crate::persistence::get_f32(crate::persistence::keys::CUSTOM_THETA_MIN, DEFAULT_THETA_MIN);
            let prev_max = crate::persistence::get_f32(crate::persistence::keys::CUSTOM_THETA_MAX, DEFAULT_THETA_MAX);
            crate::persistence::set_string(crate::persistence::keys::DEFAULT_THETA_MODE, DEFAULT_THETA_MODE);
            crate::persistence::set_f32(crate::persistence::keys::CUSTOM_THETA_MIN, DEFAULT_THETA_MIN);
            crate::persistence::set_f32(crate::persistence::keys::CUSTOM_THETA_MAX, DEFAULT_THETA_MAX);
            if let Some(api) = toast_api.clone() {
                let undo = Callback::from(move |_: ()| {
                    crate::persistence::set_string(crate::persistence::keys::DEFAULT_THETA_MODE, &prev_mode);
                    crate::persistence::set_f32(crate::persistence::keys::CUSTOM_THETA_MIN, prev_min);
                    crate::persistence::set_f32(crate::persistence::keys::CUSTOM_THETA_MAX, prev_max);
                });
                api.add.emit(ToastRequest {
                    message: "Theta & Domain reset".into(),
                    action_label: Some("Undo"),
                    on_action: Some(undo),
                    kind: Some(crate::components::toast::ToastKind::Info),
                    duration_ms: None,
                });
            }
        })
    };

    // Export reset
    let on_reset_export = {
        let toast_api = toast_api.clone();
        Callback::from(move |_| {
            // Read previous values at click time
            let prev_inc = crate::persistence::get_bool(crate::persistence::keys::EXPORT_INCLUDE_LABEL, DEFAULT_EXPORT_INCLUDE_LABEL);
            let prev_fmt = crate::persistence::get_string(crate::persistence::keys::EXPORT_FORMAT, DEFAULT_EXPORT_FORMAT);
            let prev_pat = crate::persistence::get_string(crate::persistence::keys::EXPORT_FILENAME_PATTERN, DEFAULT_EXPORT_FILENAME_PATTERN);
            let prev_meta = crate::persistence::get_bool(crate::persistence::keys::EXPORT_EMBED_METADATA, DEFAULT_EXPORT_EMBED_METADATA);
            let prev_dpi = crate::persistence::get_u32(crate::persistence::keys::EXPORT_DPI, 0);

            // Apply defaults
            crate::persistence::set_bool(crate::persistence::keys::EXPORT_INCLUDE_LABEL, DEFAULT_EXPORT_INCLUDE_LABEL);
            crate::persistence::set_string(crate::persistence::keys::EXPORT_FORMAT, DEFAULT_EXPORT_FORMAT);
            crate::persistence::set_string(crate::persistence::keys::EXPORT_FILENAME_PATTERN, DEFAULT_EXPORT_FILENAME_PATTERN);
            crate::persistence::set_bool(crate::persistence::keys::EXPORT_EMBED_METADATA, DEFAULT_EXPORT_EMBED_METADATA);
            crate::persistence::set_u32(crate::persistence::keys::EXPORT_DPI, 0);

            if let Some(api) = toast_api.clone() {
                let undo = Callback::from(move |_: ()| {
                    crate::persistence::set_bool(crate::persistence::keys::EXPORT_INCLUDE_LABEL, prev_inc);
                    crate::persistence::set_string(crate::persistence::keys::EXPORT_FORMAT, &prev_fmt);
                    crate::persistence::set_string(crate::persistence::keys::EXPORT_FILENAME_PATTERN, &prev_pat);
                    crate::persistence::set_bool(crate::persistence::keys::EXPORT_EMBED_METADATA, prev_meta);
                    crate::persistence::set_u32(crate::persistence::keys::EXPORT_DPI, prev_dpi);
                });
                api.add.emit(ToastRequest {
                    message: "Export reset".into(),
                    action_label: Some("Undo"),
                    on_action: Some(undo),
                    kind: Some(crate::components::toast::ToastKind::Info),
                    duration_ms: None,
                });
            }
        })
    };

    // Audio reset
    let on_reset_audio = {
        let app_ctx = app_ctx.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_| {
            // Capture previous context values at click time
            let (prev_enabled, prev_decay, prev_f0, prev_dyn) = if let Some(ctx) = app_ctx.as_ref() {
                (
                    ctx.settings.audio_cues_enabled,
                    ctx.settings.notify_duration_decay,
                    ctx.settings.notify_f0_norm,
                    ctx.settings.notify_dyn_range,
                )
            } else {
                (DEFAULT_AUDIO_CUES_ENABLED, 5.0, 0.5, 0.6)
            };

            if let Some(ctx) = app_ctx.as_ref() {
                ctx.set_audio_cues_enabled.emit(DEFAULT_AUDIO_CUES_ENABLED);
                ctx.set_notify_duration_decay.emit(5.0);
                ctx.set_notify_f0_norm.emit(0.5);
                ctx.set_notify_dyn_range.emit(0.6);
            }
            if let Some(api) = toast_api.clone() {
                let undo = {
                    let app_ctx = app_ctx.clone();
                    Callback::from(move |_: ()| {
                        if let Some(ctx) = app_ctx.as_ref() {
                            ctx.set_audio_cues_enabled.emit(prev_enabled);
                            ctx.set_notify_duration_decay.emit(prev_decay);
                            ctx.set_notify_f0_norm.emit(prev_f0);
                            ctx.set_notify_dyn_range.emit(prev_dyn);
                        }
                    })
                };
                api.add.emit(ToastRequest {
                    message: "Audio reset".into(),
                    action_label: Some("Undo"),
                    on_action: Some(undo),
                    kind: Some(crate::components::toast::ToastKind::Info),
                    duration_ms: None,
                });
            }
        })
    };

    // Orchestrator (manual render trigger) acquired before html! macro to avoid parser confusion
    let orchestrator = crate::render_orchestrator::use_render_orchestrator();
    let toast_api_manual = toast_api.clone();
    let on_manual_render = {
        let orchestrator_local = orchestrator.clone();
        Callback::from(move |_: web_sys::MouseEvent| {
            if let Some(svc) = orchestrator_local.as_ref() {
                svc.request(crate::render_orchestrator::RenderTrigger::ExplicitUserRequest);
                if let Some(api) = toast_api_manual.clone() {
                    api.add.emit(crate::components::toast::ToastRequest {
                        message: "Render requested".into(),
                        action_label: None,
                        on_action: None,
                        kind: Some(crate::components::toast::ToastKind::Info),
                        duration_ms: Some(1800),
                    });
                }
            }
        })
    };

    // layout
    return html! {
        <div class="panel" aria-label="Settings">
            <h3 class="row-between mt-0">{"Settings"}<span class="label-sm dim">{"App Config"}</span></h3>

            <section aria-labelledby="settings-general">
                <div class="row-between">
                    <h4 id="settings-general" class="my-2">{"General"}</h4>
                    <button class="btn btn--ghost" onclick={on_reset_general.clone()} aria-label="Reset General">{"Reset section"}</button>
                </div>
                <crate::components::settings::ThemeSection />
                <div class="field">
                    <label for="shortcut-hints">{"Enable shortcut hints"}</label>
                    <input id="shortcut-hints" type="checkbox" checked={hints} onchange={on_hints} />
                </div>
            </section>

            <section aria-labelledby="settings-rendering">
                <div class="row-between">
                    <h4 id="settings-rendering" class="my-2">{"Rendering"}</h4>
                    <button class="btn btn--ghost" onclick={on_reset_rendering} aria-label="Reset Rendering">{"Reset section"}</button>
                </div>
                <crate::components::settings::RenderPolicySection />
                <div class="mt-3 render-now-wrap">
                    <span id="render-now-hint" class="sr-only">{"Immediately triggers a render regardless of debounce or automatic policy."}</span>
                    <button
                        class="btn btn-render-now"
                        data-testid="render-now-btn"
                        onclick={on_manual_render.clone()}
                        aria-label="Render Now"
                        aria-describedby="render-now-hint"
                    >{"Render Now"}</button>
                </div>
            </section>

            <section aria-labelledby="settings-canvas">
                <div class="row-between">
                    <h4 id="settings-canvas" class="my-2">{"Canvas & Navigation"}</h4>
                    <button class="btn btn--ghost" onclick={on_reset_canvas} aria-label="Reset Canvas & Navigation">{"Reset section"}</button>
                </div>
                <crate::components::settings::RecentToggleSection />
                <crate::components::settings::ZoomSnapsSection />
            </section>

            <section aria-labelledby="settings-history">
                <div class="row-between">
                    <h4 id="settings-history" class="my-2">{"History"}</h4>
                    <button class="btn btn--ghost" onclick={on_reset_history} aria-label="Reset History">{"Reset section"}</button>
                </div>
                <crate::components::settings::HistoryControlsSection />
            </section>

            <section aria-labelledby="settings-theta">
                <div class="row-between">
                    <h4 id="settings-theta" class="my-2">{"Theta Defaults"}</h4>
                    <button class="btn btn--ghost" onclick={on_reset_theta} aria-label="Reset Theta Defaults">{"Reset defaults"}</button>
                </div>
                <p class="dim text-sm" data-testid="theta-migrated-hint">{"Theta window editing has moved to the PF Synth Controls panel. Use Reset to restore persisted defaults."}</p>
            </section>

            <section aria-labelledby="settings-export">
                <div class="row-between">
                    <h4 id="settings-export" class="my-2">{"Export"}</h4>
                    <button class="btn btn--ghost" onclick={on_reset_export} aria-label="Reset Export">{"Reset section"}</button>
                </div>
                <crate::components::settings::ExportSection />
            </section>

            <section aria-labelledby="settings-audio">
                <div class="row-between">
                    <h4 id="settings-audio" class="my-2">{"Audio"}</h4>
                    <button class="btn btn--ghost" onclick={on_reset_audio} aria-label="Reset Audio">{"Reset section"}</button>
                </div>
                <crate::components::settings::AudioCuesSection />
            </section>
        </div>
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::settings::{format_zoom_snaps, parse_zoom_snaps_str};

    #[test]
    fn snaps_parse_and_format() {
        let v = parse_zoom_snaps_str("1, 1.00, 0.10, 0, -3, NaN, 2, 3, 6.5");
        assert_eq!(v, vec![0.25, 1.0, 2.0, 3.0, 6.0]);
        let s = format_zoom_snaps(&v);
        assert_eq!(s, "0.25, 1.0, 2.0, 3.0, 6.0");
        // Correct canonical formatting sample: ensure includes .0 for integers and .5 with one decimal
        let s2 = format_zoom_snaps(&[0.5, 1.0, 2.0, 3.0]);
        assert_eq!(s2, "0.5, 1.0, 2.0, 3.0");
    }

    #[test]
    fn clamp_helpers_and_theta() {
        assert_eq!(super::clamp_debounce_ms(5), 30);
        assert_eq!(super::clamp_debounce_ms(2500), 2000);
        assert_eq!(super::clamp_ge_one(0), 1);
        assert_eq!(super::canonicalize_theta(2.0, 1.0), (1.0, 2.0));
        assert_eq!(super::canonicalize_theta(-1.0, -1.0), (-1.0, -1.0));
    }
}
