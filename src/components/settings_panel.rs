use yew::prelude::*;

use crate::components::toast::{ToastApi, ToastRequest};

// Defaults from PLAN.md
const DEFAULT_THEME: &str = "Dark"; // Dark|Light
const DEFAULT_HISTORY_K: u32 = 8;
const DEFAULT_MAX_HISTORY: u32 = 64;
const DEFAULT_SHORTCUT_HINTS: bool = true;
const DEFAULT_EXPORT_INCLUDE_LABEL: bool = true;
const DEFAULT_EXPORT_FORMAT: &str = "PNG";
// Export section defaults (duplicated here for reset logic; original private constants live in export_section.rs)
const DEFAULT_EXPORT_FILENAME_PATTERN: &str = "{label}--{hash8}.png";
const DEFAULT_AUDIO_CUES_ENABLED: bool = true;

fn clamp_debounce_ms(v: u32) -> u32 {
    v.clamp(30, 2000)
}
fn clamp_ge_one(v: u32) -> u32 {
    v.max(1)
}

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
    // Deprecated UI surface: SplitLayout is creator-only and no longer renders SettingsPanel.
    // Keep this component for incremental cleanup of shortcuts/history/audio settings code paths.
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

    // (Legacy section_reset helper removed during feature cleanup.)

    let on_reset_general = {
        let app_ctx = app_ctx.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_| {
            let prev_theme = crate::persistence::get_string(crate::persistence::keys::THEME, DEFAULT_THEME);
            let prev_hints = crate::persistence::get_bool(crate::persistence::keys::ENABLE_SHORTCUT_HINTS, DEFAULT_SHORTCUT_HINTS);
            // Apply defaults
            crate::persistence::set_string(crate::persistence::keys::THEME, DEFAULT_THEME);
            crate::persistence::set_bool(crate::persistence::keys::ENABLE_SHORTCUT_HINTS, DEFAULT_SHORTCUT_HINTS);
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

    // History reset
    let on_reset_history = {
        let app_ctx = app_ctx.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_: web_sys::MouseEvent| {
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

    // Export reset
    let on_reset_export = {
        let toast_api = toast_api.clone();
        Callback::from(move |_| {
            // Read previous values at click time
            let prev_inc = crate::persistence::get_bool(crate::persistence::keys::EXPORT_INCLUDE_LABEL, DEFAULT_EXPORT_INCLUDE_LABEL);
            let prev_fmt = crate::persistence::get_string(crate::persistence::keys::EXPORT_FORMAT, DEFAULT_EXPORT_FORMAT);
            let prev_pat = crate::persistence::get_string(crate::persistence::keys::EXPORT_FILENAME_PATTERN, DEFAULT_EXPORT_FILENAME_PATTERN);

            // Apply defaults
            crate::persistence::set_bool(crate::persistence::keys::EXPORT_INCLUDE_LABEL, DEFAULT_EXPORT_INCLUDE_LABEL);
            crate::persistence::set_string(crate::persistence::keys::EXPORT_FORMAT, DEFAULT_EXPORT_FORMAT);
            crate::persistence::set_string(crate::persistence::keys::EXPORT_FILENAME_PATTERN, DEFAULT_EXPORT_FILENAME_PATTERN);

            if let Some(api) = toast_api.clone() {
                let undo = Callback::from(move |_: ()| {
                    crate::persistence::set_bool(crate::persistence::keys::EXPORT_INCLUDE_LABEL, prev_inc);
                    crate::persistence::set_string(crate::persistence::keys::EXPORT_FORMAT, &prev_fmt);
                    crate::persistence::set_string(crate::persistence::keys::EXPORT_FILENAME_PATTERN, &prev_pat);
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
                (ctx.settings.audio_cues_enabled, ctx.settings.notify_duration_decay, ctx.settings.notify_f0_norm, ctx.settings.notify_dyn_range)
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

    // layout
    return html! {
        <div class="rail-card rail-card--stack" aria-label="Settings" data-testid="settings-panel">
            <div class="rail-header">
                <div class="rail-title">{"Settings"}</div>
                <div class="rail-actions">
                    <button class="rail-btn" onclick={on_reset_general.clone()} aria-label="Reset General">{"Reset general"}</button>
                    <button class="rail-btn" onclick={on_reset_export} aria-label="Reset Export">{"Reset export"}</button>
                    <button class="rail-btn" onclick={on_reset_audio} aria-label="Reset Audio">{"Reset audio"}</button>
                </div>
            </div>

            <section aria-labelledby="settings-general" class="rail-section">
                <div class="row-between">
                    <h4 id="settings-general" class="my-2">{"General"}</h4>
                </div>
                <crate::components::settings::ThemeSection />
                <div class="field">
                    <label for="shortcut-hints">{"Enable shortcut hints"}</label>
                    <input id="shortcut-hints" type="checkbox" checked={hints} onchange={on_hints} />
                </div>
            </section>

            <section aria-labelledby="settings-shortcuts" class="rail-section">
                <div class="row-between">
                    <h4 id="settings-shortcuts" class="my-2">{"Keyboard shortcuts"}</h4>
                </div>
                <dl class="stack-2">
                    <dt><kbd>{"Ctrl/Cmd+Enter"}</kbd></dt>
                    <dd>{"Render now"}</dd>

                    <dt><kbd>{"Ctrl/Cmd+S"}</kbd></dt>
                    <dd>{"Save snapshot (Export tab)"}</dd>

                    <dt><kbd>{"Ctrl/Cmd+Esc"}</kbd></dt>
                    <dd>{"Discard changes and restore previous (Export tab)"}</dd>

                    <dt><kbd>{"Esc"}</kbd></dt>
                    <dd>{"Clear selection"}</dd>

                    <dt><kbd>{"Ctrl/Cmd+Shift+R"}</kbd></dt>
                    <dd>{"Toggle recent-in-canvas (currently disabled)"}</dd>

                    <dt><kbd>{"Alt+[ / Alt+]"}</kbd></dt>
                    <dd>{"Previous / next snapshot"}</dd>

                    <dt><kbd>{"Alt+1..4"}</kbd></dt>
                    <dd>{"Focus Navigation, Left Panels, Canvas Row, History Strip"}</dd>
                </dl>
                <p class="text-dim m-0">{"Shortcuts are ignored while typing in inputs or editors."}</p>
            </section>

            <section aria-labelledby="settings-history" class="rail-section">
                <div class="row-between">
                    <h4 id="settings-history" class="my-2">{"History"}</h4>
                    <button class="rail-btn" onclick={on_reset_history.clone()} aria-label="Reset History">{"Reset"}</button>
                </div>
                <crate::components::settings::HistoryControlsSection />
            </section>

            <section aria-labelledby="settings-export" class="rail-section">
                <div class="row-between">
                    <h4 id="settings-export" class="my-2">{"Export"}</h4>
                </div>
                <crate::components::settings::ExportSection />
            </section>

            <section aria-labelledby="settings-audio" class="rail-section">
                <div class="row-between">
                    <h4 id="settings-audio" class="my-2">{"Audio"}</h4>
                </div>
                <crate::components::settings::AudioCuesSection />
            </section>
        </div>
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_helpers_and_theta() {
        assert_eq!(super::clamp_debounce_ms(5), 30);
        assert_eq!(super::clamp_debounce_ms(2500), 2000);
        assert_eq!(super::clamp_ge_one(0), 1);
        assert_eq!(super::canonicalize_theta(2.0, 1.0), (1.0, 2.0));
        assert_eq!(super::canonicalize_theta(-1.0, -1.0), (-1.0, -1.0));
    }
}
