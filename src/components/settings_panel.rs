use yew::prelude::*;

use crate::components::toast::{ToastApi, ToastRequest};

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
const DEFAULT_ZOOM_SNAPS: &[f32] = &[0.5, 1.0, 2.0, 3.0];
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

fn parse_zoom_snaps_str(input: &str) -> Vec<f32> {
    // Tolerant parser: split by comma/space, parse f32, drop non-finite, drop <=0, clamp [0.25, 6.0]
    let mut v: Vec<f32> = input
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter_map(|s| s.trim().parse::<f32>().ok())
        .map(|x| if x.is_finite() { x } else { 0.0 })
        .map(|x| x.max(0.0))
        .filter(|x| *x > 0.0)
        .map(|x| x.clamp(0.25, 6.0))
        .collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    if v.is_empty() {
        DEFAULT_ZOOM_SNAPS.to_vec()
    } else {
        v
    }
}

fn format_zoom_snaps(v: &[f32]) -> String {
    // Canonical formatting: 1 or 2 decimals as needed; join by ", "
    let mut out: Vec<String> = Vec::with_capacity(v.len());
    for &x in v {
        let x = x.clamp(0.25, 6.0);
        // If x has .0 or .5 we keep one decimal, otherwise 2 decimals.
        let s = if ((x * 2.0).round() - x * 2.0).abs() < 1e-6 {
            // multiples of 0.5
            format!("{:.1}", x)
        } else {
            format!("{:.2}", x)
        };
        out.push(s);
    }
    out.join(", ")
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
    // Toast API for notifications
    let toast_api = use_context::<ToastApi>();

    // General state/load
    let app_ctx = use_context::<crate::settings::AppSettingsContext>();

    // Theme
    let theme_current = crate::persistence::get_string(crate::persistence::keys::THEME, DEFAULT_THEME);
    let on_theme = Callback::from(move |e: Event| {
        let sel = e.target_dyn_into::<web_sys::HtmlSelectElement>().unwrap();
        let v = sel.value();
        crate::persistence::set_string(crate::persistence::keys::THEME, &v);
        // Apply instantly by toggling body class if wasm
        #[cfg(target_arch = "wasm32")]
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Some(body) = doc.body() {
                let _ = body.class_list().remove_1("theme-dark");
                let _ = body.class_list().remove_1("theme-light");
                let _ = body.class_list().add_1(if v == "Light" { "theme-light" } else { "theme-dark" });
            }
        }
    });

    // Render policy + debounce
    let policy_current = crate::persistence::get_render_trigger_policy();
    let on_policy = Callback::from(move |e: Event| {
        let sel = e.target_dyn_into::<web_sys::HtmlSelectElement>().unwrap();
        let code = sel.value();
        let p = crate::persistence::RenderTriggerPolicy::from_code(&code);
        crate::persistence::set_render_trigger_policy(&p);
        // Manual takes effect immediately by changing orchestrator gating via get_render_trigger_policy at request time.
    });
    let debounce_current = crate::persistence::get_u32(crate::persistence::keys::RENDER_DEBOUNCE_MS, DEFAULT_RENDER_DEBOUNCE_MS);
    let debounce_state = use_state(|| debounce_current);
    let on_debounce_input = {
        let debounce_state = debounce_state.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let v = inp.value().parse::<u32>().unwrap_or(0);
                debounce_state.set(v);
            }
        })
    };
    let on_debounce_blur = {
        let debounce_state = debounce_state.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_e: FocusEvent| {
            let v = clamp_debounce_ms(*debounce_state);
            if v != *debounce_state {
                if let Some(api) = toast_api.clone() {
                    api.add.emit(ToastRequest {
                        message: format!("Debounce clamped to {} ms", v),
                        action_label: None,
                        on_action: None,
                        kind: Some(crate::components::toast::ToastKind::Info),
                        duration_ms: None,
                    });
                }
            }
            crate::persistence::set_u32(crate::persistence::keys::RENDER_DEBOUNCE_MS, v);
            // Also update orchestrator core (if installed) immediately
            crate::render_orchestrator::set_global_debounce_ms(v);
            debounce_state.set(v);
        })
    };

    // Show recent toggle via context
    let show_recent = app_ctx.as_ref().map(|c| c.settings.show_recent_in_canvas).unwrap_or(DEFAULT_SHOW_RECENT_IN_CANVAS);
    let on_show_recent = {
        let app_ctx = app_ctx.clone();
        Callback::from(move |e: Event| {
            if let Some(cb) = app_ctx.as_ref().map(|c| c.set_show_recent_in_canvas.clone()) {
                let inp = e.target_dyn_into::<web_sys::HtmlInputElement>().unwrap();
                cb.emit(inp.checked());
            }
        })
    };

    // History K and Max History
    let history_k = app_ctx.as_ref().map(|c| c.settings.history_k as u32).unwrap_or(DEFAULT_HISTORY_K);
    let hist_state = use_state(|| history_k);
    let on_hist_blur = {
        let app_ctx = app_ctx.clone();
        let hist_state = hist_state.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_e: FocusEvent| {
            let v = clamp_ge_one(*hist_state).max(1).min(64);
            if v != *hist_state {
                if let Some(api) = toast_api.clone() {
                    api.add.emit(ToastRequest {
                        message: format!("History thumbnails clamped to {}", v),
                        action_label: None,
                        on_action: None,
                        kind: Some(crate::components::toast::ToastKind::Info),
                        duration_ms: None,
                    });
                }
            }
            if let Some(ctx) = app_ctx.as_ref() {
                ctx.set_history_k.emit(v as usize);
            }
            hist_state.set(v);
        })
    };
    let on_hist_input = {
        let hist_state = hist_state.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let v = inp.value().parse::<u32>().unwrap_or(0);
                hist_state.set(v);
            }
        })
    };
    let max_hist_ctx = app_ctx.as_ref().map(|c| c.settings.max_history as u32).unwrap_or(DEFAULT_MAX_HISTORY);
    let max_hist_state = use_state(|| max_hist_ctx);
    let on_max_hist_blur = {
        let max_hist_state = max_hist_state.clone();
        let app_ctx = app_ctx.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_e: FocusEvent| {
            let v = clamp_ge_one(*max_hist_state).min(256);
            if v != *max_hist_state {
                if let Some(api) = toast_api.clone() {
                    api.add.emit(ToastRequest {
                        message: format!("Max history clamped to {}", v),
                        action_label: None,
                        on_action: None,
                        kind: Some(crate::components::toast::ToastKind::Info),
                        duration_ms: None,
                    });
                }
            }
            if let Some(ctx) = app_ctx.as_ref() {
                ctx.set_max_history.emit(v as usize);
            }
            max_hist_state.set(v);
        })
    };
    let on_max_hist_input = {
        let max_hist_state = max_hist_state.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                let v = inp.value().parse::<u32>().unwrap_or(0);
                max_hist_state.set(v);
            }
        })
    };

    // Default render size
    let render_px = crate::persistence::get_u32(crate::persistence::keys::DEFAULT_RENDER_PX, DEFAULT_RENDER_PX);
    let on_render_px = Callback::from(move |e: Event| {
        let sel = e.target_dyn_into::<web_sys::HtmlSelectElement>().unwrap();
        let v = sel.value().parse::<u32>().unwrap_or(DEFAULT_RENDER_PX);
        crate::persistence::set_u32(crate::persistence::keys::DEFAULT_RENDER_PX, v);
    });

    // Theta mode + custom min/max
    let theta_mode = crate::persistence::get_string(crate::persistence::keys::DEFAULT_THETA_MODE, DEFAULT_THETA_MODE);
    let on_theta_mode = Callback::from(move |e: Event| {
        let sel = e.target_dyn_into::<web_sys::HtmlSelectElement>().unwrap();
        crate::persistence::set_string(crate::persistence::keys::DEFAULT_THETA_MODE, &sel.value());
    });
    let tmin = crate::persistence::get_f32(crate::persistence::keys::CUSTOM_THETA_MIN, DEFAULT_THETA_MIN);
    let tmax = crate::persistence::get_f32(crate::persistence::keys::CUSTOM_THETA_MAX, DEFAULT_THETA_MAX);
    let tmin_state = use_state(|| tmin);
    let tmax_state = use_state(|| tmax);
    let on_tmin_input = {
        let tmin_state = tmin_state.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                tmin_state.set(inp.value().parse::<f32>().unwrap_or(0.0));
            }
        })
    };
    let on_tmax_input = {
        let tmax_state = tmax_state.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                tmax_state.set(inp.value().parse::<f32>().unwrap_or(0.0));
            }
        })
    };
    let on_t_blur = {
        let tmin_state = tmin_state.clone();
        let tmax_state = tmax_state.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_e: FocusEvent| {
            let ((minv, maxv), swapped, clamped) = crate::theta::normalize_custom_bounds(*tmin_state, *tmax_state);
            if swapped || clamped {
                let msg = if swapped && clamped {
                    "Theta limits swapped and clamped"
                } else if swapped {
                    "Theta limits corrected (min ≤ max)"
                } else {
                    "Theta limits clamped to [-SD, SD]"
                };
                if let Some(api) = toast_api.clone() {
                    api.add.emit(ToastRequest {
                        message: msg.into(),
                        action_label: None,
                        on_action: None,
                        kind: Some(crate::components::toast::ToastKind::Info),
                        duration_ms: None,
                    });
                }
            }
            crate::persistence::set_f32(crate::persistence::keys::CUSTOM_THETA_MIN, minv);
            crate::persistence::set_f32(crate::persistence::keys::CUSTOM_THETA_MAX, maxv);
            tmin_state.set(minv);
            tmax_state.set(maxv);
        })
    };

    // Zoom snaps (comma list)
    let snaps_vec = crate::persistence::get_f32_array(crate::persistence::keys::ZOOM_SNAPS, DEFAULT_ZOOM_SNAPS);
    let snaps_text = use_state(|| format_zoom_snaps(&snaps_vec));
    let on_snaps_input = {
        let snaps_text = snaps_text.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                snaps_text.set(inp.value());
            }
        })
    };
    let on_snaps_blur = {
        let snaps_text = snaps_text.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_e: FocusEvent| {
            let norm = parse_zoom_snaps_str(&snaps_text);
            let s = format_zoom_snaps(&norm);
            if let Some(api) = toast_api.clone() {
                api.add.emit(ToastRequest {
                    message: format!("Zoom snaps normalized to [{}]", s),
                    action_label: None,
                    on_action: None,
                    kind: Some(crate::components::toast::ToastKind::Info),
                    duration_ms: None,
                });
            }
            crate::persistence::set_f32_array(crate::persistence::keys::ZOOM_SNAPS, &norm);
            snaps_text.set(s);
        })
    };

    // Shortcut hints
    let hints = crate::persistence::get_bool(crate::persistence::keys::ENABLE_SHORTCUT_HINTS, DEFAULT_SHORTCUT_HINTS);
    let on_hints = Callback::from(move |e: Event| {
        let inp = e.target_dyn_into::<web_sys::HtmlInputElement>().unwrap();
        crate::persistence::set_bool(crate::persistence::keys::ENABLE_SHORTCUT_HINTS, inp.checked());
    });

    // Export
    let include_label = crate::persistence::get_bool(crate::persistence::keys::EXPORT_INCLUDE_LABEL, DEFAULT_EXPORT_INCLUDE_LABEL);
    let on_include_label = Callback::from(move |e: Event| {
        let inp = e.target_dyn_into::<web_sys::HtmlInputElement>().unwrap();
        crate::persistence::set_bool(crate::persistence::keys::EXPORT_INCLUDE_LABEL, inp.checked());
    });
    let export_format = crate::persistence::get_string(crate::persistence::keys::EXPORT_FORMAT, DEFAULT_EXPORT_FORMAT);
    let on_export_format = Callback::from(move |e: Event| {
        let sel = e.target_dyn_into::<web_sys::HtmlSelectElement>().unwrap();
        crate::persistence::set_string(crate::persistence::keys::EXPORT_FORMAT, &sel.value());
    });
    let embed_meta = crate::persistence::get_bool(crate::persistence::keys::EXPORT_EMBED_METADATA, DEFAULT_EXPORT_EMBED_METADATA);
    let on_embed_meta = Callback::from(move |e: Event| {
        let inp = e.target_dyn_into::<web_sys::HtmlInputElement>().unwrap();
        crate::persistence::set_bool(crate::persistence::keys::EXPORT_EMBED_METADATA, inp.checked());
    });
    let export_dpi = crate::persistence::get_u32(crate::persistence::keys::EXPORT_DPI, 0);
    let on_export_dpi = Callback::from(move |e: Event| {
        let sel = e.target_dyn_into::<web_sys::HtmlSelectElement>().unwrap();
        let v = sel.value().parse::<u32>().unwrap_or(0);
        crate::persistence::set_u32(crate::persistence::keys::EXPORT_DPI, v);
    });
    let pattern_state = use_state(|| crate::persistence::get_string(crate::persistence::keys::EXPORT_FILENAME_PATTERN, DEFAULT_EXPORT_FILENAME_PATTERN));
    let on_pattern_input = {
        let pattern_state = pattern_state.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(inp) = e.target_dyn_into::<web_sys::HtmlInputElement>() {
                pattern_state.set(inp.value());
            }
        })
    };
    let on_pattern_blur = {
        let pattern_state = pattern_state.clone();
        Callback::from(move |_e: FocusEvent| {
            crate::persistence::set_string(crate::persistence::keys::EXPORT_FILENAME_PATTERN, &pattern_state);
        })
    };

    // Audio cues
    let audio_enabled = app_ctx.as_ref().map(|c| c.settings.audio_cues_enabled).unwrap_or(DEFAULT_AUDIO_CUES_ENABLED);
    let on_audio_enabled = {
        let app_ctx = app_ctx.clone();
        Callback::from(move |e: Event| {
            if let Some(ctx) = app_ctx.as_ref() {
                let inp = e.target_dyn_into::<web_sys::HtmlInputElement>().unwrap();
                ctx.set_audio_cues_enabled.clone().emit(inp.checked());
            }
        })
    };
    let decay = app_ctx.as_ref().map(|c| c.settings.notify_duration_decay).unwrap_or(5.0);
    let f0 = app_ctx.as_ref().map(|c| c.settings.notify_f0_norm).unwrap_or(0.5);
    let dynr = app_ctx.as_ref().map(|c| c.settings.notify_dyn_range).unwrap_or(0.6);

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
        let prev_theme = theme_current.clone();
        let prev_hints = hints;
        let prev_recent = show_recent;
        Callback::from(move |_| {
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
                    let prev_theme = prev_theme.clone();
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
        let prev_policy = policy_current.clone();
        let prev_debounce = *debounce_state;
        let prev_px = render_px;
        Callback::from(move |_| {
            crate::persistence::set_render_trigger_policy(&crate::persistence::RenderTriggerPolicy::from_code(DEFAULT_RENDER_POLICY));
            crate::persistence::set_u32(crate::persistence::keys::RENDER_DEBOUNCE_MS, DEFAULT_RENDER_DEBOUNCE_MS);
            crate::persistence::set_u32(crate::persistence::keys::DEFAULT_RENDER_PX, DEFAULT_RENDER_PX);
            if let Some(api) = toast_api.clone() {
                // Avoid moving captured prev_policy so outer closure stays Fn
                let prev_policy_rc = std::rc::Rc::new(prev_policy.clone());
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
        let snaps_text = snaps_text.clone();
        let prev_recent = show_recent;
        let prev_snaps_text = (*snaps_text).clone();
        Callback::from(move |_| {
            if let Some(ctx) = app_ctx.as_ref() {
                ctx.set_show_recent_in_canvas.emit(DEFAULT_SHOW_RECENT_IN_CANVAS);
            }
            crate::persistence::set_f32_array(crate::persistence::keys::ZOOM_SNAPS, DEFAULT_ZOOM_SNAPS);
            snaps_text.set(format_zoom_snaps(DEFAULT_ZOOM_SNAPS));
            if let Some(api) = toast_api.clone() {
                let undo = {
                    let app_ctx = app_ctx.clone();
                    let snaps_text = snaps_text.clone();
                    let prev_snaps_text = prev_snaps_text.clone();
                    Callback::from(move |_: ()| {
                        if let Some(ctx) = app_ctx.as_ref() {
                            ctx.set_show_recent_in_canvas.emit(prev_recent);
                        }
                        let parsed = parse_zoom_snaps_str(&prev_snaps_text);
                        crate::persistence::set_f32_array(crate::persistence::keys::ZOOM_SNAPS, &parsed);
                        snaps_text.set(format_zoom_snaps(&parsed));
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
        let prev_k = history_k;
        let prev_max = max_hist_ctx;
        Callback::from(move |_| {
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
        let prev_mode = theta_mode.clone();
        let prev_min = *tmin_state;
        let prev_max = *tmax_state;
        let tmin_state2 = tmin_state.clone();
        let tmax_state2 = tmax_state.clone();
        Callback::from(move |_| {
            crate::persistence::set_string(crate::persistence::keys::DEFAULT_THETA_MODE, DEFAULT_THETA_MODE);
            crate::persistence::set_f32(crate::persistence::keys::CUSTOM_THETA_MIN, DEFAULT_THETA_MIN);
            crate::persistence::set_f32(crate::persistence::keys::CUSTOM_THETA_MAX, DEFAULT_THETA_MAX);
            tmin_state2.set(DEFAULT_THETA_MIN);
            tmax_state2.set(DEFAULT_THETA_MAX);
            if let Some(api) = toast_api.clone() {
                let undo = {
                    let tmin_state2 = tmin_state2.clone();
                    let tmax_state2 = tmax_state2.clone();
                    let prev_mode = prev_mode.clone();
                    Callback::from(move |_: ()| {
                        crate::persistence::set_string(crate::persistence::keys::DEFAULT_THETA_MODE, &prev_mode);
                        crate::persistence::set_f32(crate::persistence::keys::CUSTOM_THETA_MIN, prev_min);
                        crate::persistence::set_f32(crate::persistence::keys::CUSTOM_THETA_MAX, prev_max);
                        tmin_state2.set(prev_min);
                        tmax_state2.set(prev_max);
                    })
                };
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
        let prev_inc = include_label;
        let prev_fmt = export_format.clone();
        let prev_pat = (*pattern_state).clone();
        let prev_meta = embed_meta;
        let prev_dpi = export_dpi;
        let pattern_state2 = pattern_state.clone();
        Callback::from(move |_| {
            crate::persistence::set_bool(crate::persistence::keys::EXPORT_INCLUDE_LABEL, DEFAULT_EXPORT_INCLUDE_LABEL);
            crate::persistence::set_string(crate::persistence::keys::EXPORT_FORMAT, DEFAULT_EXPORT_FORMAT);
            crate::persistence::set_string(crate::persistence::keys::EXPORT_FILENAME_PATTERN, DEFAULT_EXPORT_FILENAME_PATTERN);
            crate::persistence::set_bool(crate::persistence::keys::EXPORT_EMBED_METADATA, DEFAULT_EXPORT_EMBED_METADATA);
            crate::persistence::set_u32(crate::persistence::keys::EXPORT_DPI, 0);
            pattern_state2.set(DEFAULT_EXPORT_FILENAME_PATTERN.to_string());
            if let Some(api) = toast_api.clone() {
                // Avoid moving prev_fmt/prev_pat into inner closure; use clones
                let prev_fmt_val = prev_fmt.clone();
                let prev_pat_val = prev_pat.clone();
                let pattern_state2_cl = pattern_state2.clone();
                let undo = Callback::from(move |_: ()| {
                    crate::persistence::set_bool(crate::persistence::keys::EXPORT_INCLUDE_LABEL, prev_inc);
                    crate::persistence::set_string(crate::persistence::keys::EXPORT_FORMAT, &prev_fmt_val);
                    crate::persistence::set_string(crate::persistence::keys::EXPORT_FILENAME_PATTERN, &prev_pat_val);
                    crate::persistence::set_bool(crate::persistence::keys::EXPORT_EMBED_METADATA, prev_meta);
                    crate::persistence::set_u32(crate::persistence::keys::EXPORT_DPI, prev_dpi);
                    pattern_state2_cl.set(prev_pat_val.clone());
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
        let prev_enabled = audio_enabled;
        let prev_decay = decay;
        let prev_f0 = f0;
        let prev_dyn = dynr;
        Callback::from(move |_| {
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
    html! {
        <div class="panel" aria-label="Settings">
            <h3 style="display:flex; align-items:center; justify-content:space-between; margin-top:0;">{"Settings"}<span style="opacity:.7; font-weight:400; font-size: 12px;">{"App Config"}</span></h3>

            <section aria-labelledby="settings-general">
                <div style="display:flex; align-items:center; justify-content:space-between;">
                    <h4 id="settings-general" style="margin:.5rem 0;">{"General"}</h4>
                    <button class="btn btn--ghost" onclick={on_reset_general.clone()} aria-label="Reset General">{"Reset section"}</button>
                </div>
                <div class="field">
                    <label for="theme">{"Theme"}</label>
                    <select id="theme" onchange={on_theme}>
                        <option value="Dark" selected={theme_current == "Dark"}>{"Dark"}</option>
                        <option value="Light" selected={theme_current == "Light"}>{"Light"}</option>
                    </select>
                    <p class="hint">{"Switch between Dark and Light. Applies instantly."}</p>
                </div>
                <div class="field">
                    <label for="shortcut-hints">{"Enable shortcut hints"}</label>
                    <input id="shortcut-hints" type="checkbox" checked={hints} onchange={on_hints} />
                </div>
            </section>

            <section aria-labelledby="settings-rendering">
                <div style="display:flex; align-items:center; justify-content:space-between;">
                    <h4 id="settings-rendering" style="margin:.5rem 0;">{"Rendering"}</h4>
                    <button class="btn btn--ghost" onclick={on_reset_rendering} aria-label="Reset Rendering">{"Reset section"}</button>
                </div>
                <div class="field">
                    <label for="render-policy">{"Render policy"}</label>
                    <select id="render-policy" onchange={on_policy}>
                        <option value="auto" selected={matches!(policy_current, crate::persistence::RenderTriggerPolicy::AutoOnChange)}>{"Auto (on change)"}</option>
                        <option value="debounced" selected={matches!(policy_current, crate::persistence::RenderTriggerPolicy::AutoDebounced)}>{"Auto (debounced)"}</option>
                        <option value="manual" selected={matches!(policy_current, crate::persistence::RenderTriggerPolicy::Manual)}>{"Manual"}</option>
                        <option value="hybrid" selected={matches!(policy_current, crate::persistence::RenderTriggerPolicy::Hybrid)}>{"Hybrid (view auto)"}</option>
                    </select>
                    <p class="hint">{"When to render after changes. Manual never auto-renders."}</p>
                </div>
                <div class="field">
                    <label for="debounce-ms">{"Debounce (ms)"}</label>
                    <input id="debounce-ms" type="number" min="30" max="2000" aria-invalid={( *debounce_state < 30 || *debounce_state > 2000 ).to_string()} value={format!("{}", *debounce_state)} oninput={on_debounce_input} onblur={on_debounce_blur} />
                    <p class="hint">{"Wait before rendering during edits. 30–2000 ms."}</p>
                </div>
                <div class="field">
                    <label for="render-px">{"Default render size"}</label>
                    <select id="render-px" onchange={on_render_px}>
                        { for [512,1080,1400,2160,2800,5600].into_iter().map(|px| html!{ <option value={px.to_string()} selected={render_px==px}>{ format!("{} px", px) }</option> }) }
                    </select>
                </div>
            </section>

            <section aria-labelledby="settings-canvas">
                <div style="display:flex; align-items:center; justify-content:space-between;">
                    <h4 id="settings-canvas" style="margin:.5rem 0;">{"Canvas & Navigation"}</h4>
                    <button class="btn btn--ghost" onclick={on_reset_canvas} aria-label="Reset Canvas & Navigation">{"Reset section"}</button>
                </div>
                <div class="field">
                    <label for="show-recent">{"Show Recent in Canvas"}</label>
                    <input id="show-recent" type="checkbox" checked={show_recent} onchange={on_show_recent} />
                    <p class="hint">{"Display previous render side-by-side when space allows."}</p>
                </div>
                <div class="field">
                    <label for="zoom-snaps">{"Zoom snaps"}</label>
                    <input id="zoom-snaps" type="text" value={(*snaps_text).clone()} oninput={on_snaps_input} onblur={on_snaps_blur} />
                    <p class="hint">{"Comma-separated list. Normalized to [0.25, 6.0]."}</p>
                </div>
            </section>

            <section aria-labelledby="settings-history">
                <div style="display:flex; align-items:center; justify-content:space-between;">
                    <h4 id="settings-history" style="margin:.5rem 0;">{"History"}</h4>
                    <button class="btn btn--ghost" onclick={on_reset_history} aria-label="Reset History">{"Reset section"}</button>
                </div>
                <div class="field">
                    <label for="history-k">{"History thumbnails"}</label>
                    <input id="history-k" type="number" min="1" max="64" aria-invalid={( *hist_state < 1 || *hist_state > 64 ).to_string()} value={format!("{}", *hist_state)} oninput={on_hist_input} onblur={on_hist_blur} />
                    <p class="hint">{"Visible thumbnails (K). Min 1."}</p>
                </div>
                <div class="field">
                    <label for="max-history">{"Max history (memory cap)"}</label>
                    <input id="max-history" type="number" min="1" aria-invalid={( *max_hist_state < 1 ).to_string()} value={format!("{}", *max_hist_state)} oninput={on_max_hist_input} onblur={on_max_hist_blur} />
                </div>
            </section>

            <section aria-labelledby="settings-theta">
                <div style="display:flex; align-items:center; justify-content:space-between;">
                    <h4 id="settings-theta" style="margin:.5rem 0;">{"Theta & Domain"}</h4>
                    <button class="btn btn--ghost" onclick={on_reset_theta} aria-label="Reset Theta & Domain">{"Reset section"}</button>
                </div>
                <div class="field">
                    <label for="theta-mode">{"Default theta window"}</label>
                    <select id="theta-mode" onchange={on_theta_mode}>
                        { for ["HalfSdLeft","HalfSdFull","HalfSdRight","FullSdLeft","FullSdFull","FullSdRight","Custom"].into_iter().map(|m| html!{ <option value={m} selected={theta_mode==m}>{ m }</option> }) }
                    </select>
                    <p class="hint">{"Range for the angle domain. Set custom min/max below when using Custom."}</p>
                </div>
                <div class="field" aria-live="polite">
                    <label for="theta-min">{"Custom min"}</label>
                    <input id="theta-min" type="number" step="0.001" value={format!("{:.3}", *tmin_state)} oninput={on_tmin_input} onblur={on_t_blur.clone()} />
                    <label for="theta-max" style="margin-left:.75rem;">{"Custom max"}</label>
                    <input id="theta-max" type="number" step="0.001" value={format!("{:.3}", *tmax_state)} oninput={on_tmax_input} onblur={on_t_blur} />
                </div>
            </section>

            <section aria-labelledby="settings-export">
                <div style="display:flex; align-items:center; justify-content:space-between;">
                    <h4 id="settings-export" style="margin:.5rem 0;">{"Export"}</h4>
                    <button class="btn btn--ghost" onclick={on_reset_export} aria-label="Reset Export">{"Reset section"}</button>
                </div>
                <div class="field">
                    <label for="export-label">{"Include label in export"}</label>
                    <input id="export-label" type="checkbox" checked={include_label} onchange={on_include_label} />
                </div>
                <div class="field">
                    <label for="export-format">{"Default format"}</label>
                    <select id="export-format" onchange={on_export_format}>
                        <option value="PNG" selected={export_format=="PNG"}>{"PNG"}</option>
                    </select>
                </div>
                <div class="field">
                    <label for="export-embed-meta">{"Embed metadata (tEXt)"}</label>
                    <input id="export-embed-meta" type="checkbox" checked={embed_meta} onchange={on_embed_meta} />
                    <p class="hint">{"Adds preset, hash, size, and include_label to PNG as tEXt chunks when supported."}</p>
                </div>
                <div class="field">
                    <label for="export-dpi">{"DPI hint"}</label>
                    <select id="export-dpi" onchange={on_export_dpi}>
                        { for [0,72,96,150,300].into_iter().map(|d| html!{ <option value={d.to_string()} selected={export_dpi==d}>{ if d==0 { "Disabled".to_string() } else { format!("{} DPI", d) } }</option> }) }
                    </select>
                    <p class="hint">{"Viewer hint only; does not change pixels. Uses PNG pHYs (pixels-per-meter)."}</p>
                </div>
                <div class="field">
                    <label for="export-pattern">{"Export filename pattern"}</label>
                    <input id="export-pattern" type="text" value={(*pattern_state).clone()} oninput={on_pattern_input} onblur={on_pattern_blur} />
                    {
                        if (*pattern_state).contains("{date}") || (*pattern_state).contains("{time}") {
                            html!{<p class="hint" style="color:#F5A524;">{"Note: {date}/{time} introduce non-determinism."}</p>}
                        } else { html!{} }
                    }
                </div>
            </section>

            <section aria-labelledby="settings-audio">
                <div style="display:flex; align-items:center; justify-content:space-between;">
                    <h4 id="settings-audio" style="margin:.5rem 0;">{"Audio"}</h4>
                    <button class="btn btn--ghost" onclick={on_reset_audio} aria-label="Reset Audio">{"Reset section"}</button>
                </div>
                <div class="field">
                    <label for="audio-enabled">{"Enable audio cues"}</label>
                    <input id="audio-enabled" type="checkbox" checked={audio_enabled} onchange={on_audio_enabled} />
                </div>
                <div class="field" aria-readonly="true">
                    <p class="hint">{ format!("Decay {:.1}s • f0 {:.0}% • dyn {:.0}%", decay, f0*100.0, dynr*100.0) }</p>
                </div>
            </section>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
