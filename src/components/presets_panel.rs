use std::future::Future;
use gloo::timers::future::TimeoutFuture;
/// Retry a backend call once after 1s if it returns ClientError::Internal (500-class).
/// On persistent failure, emits a toast error if api is provided.
async fn retry_once_on_500<F, Fut, T>(
    fut_factory: F,
    toast_api: Option<&crate::components::toast::ToastApi>,
    fail_message: &str,
) -> Result<T, crate::api2::presets_client::ClientError>
where
    F: Fn() -> Fut,
    Fut: Future<Output = Result<T, crate::api2::presets_client::ClientError>>,
{
    match fut_factory().await {
        Ok(val) => Ok(val),
        Err(crate::api2::presets_client::ClientError::Internal(_)) => {
            TimeoutFuture::new(1000).await;
            match fut_factory().await {
                Ok(val) => Ok(val),
                Err(crate::api2::presets_client::ClientError::Internal(msg)) => {
                    if let Some(api) = toast_api {
                        api.add.emit(crate::components::toast::ToastRequest {
                            message: fail_message.to_string(),
                            action_label: None,
                            on_action: None,
                            kind: Some(crate::components::toast::ToastKind::Error),
                            duration_ms: None,
                        });
                    }
                    Err(crate::api2::presets_client::ClientError::Internal(msg))
                }
                Err(e) => Err(e),
            }
        }
        Err(e) => Err(e),
    }
}
use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct PresetsPanelProps {
    pub preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
}

#[function_component(PresetsPanel)]
pub fn presets_panel(props: &PresetsPanelProps) -> Html {
    let entries = use_state(|| Vec::<crate::api2::presets_client::NamedHash>::new());
    let loading = use_state(|| false);
    let selected = use_state(|| None::<String>); // hash
    let strict = use_state(|| false); // fail_on_conflict
    let toast_api = use_context::<crate::components::toast::ToastApi>();

    let refresh = {
        let entries = entries.clone();
        let loading = loading.clone();
        let selected = selected.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |_e: web_sys::MouseEvent| {
            loading.set(true);
            let entries = entries.clone();
            let loading = loading.clone();
            let selected = selected.clone();
            let toast_api = toast_api.clone();
            wasm_bindgen_futures::spawn_local(async move {
                #[cfg(target_arch = "wasm32")]
                {
                    match retry_once_on_500(|| crate::api2::presets_client::wasm::list(), toast_api.as_ref(), "Server unavailable. Please try again later.")
                        .await
                    {
                        Ok(mut list) => {
                            list.entries.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
                            // Clear selection if missing
                            if let Some(sel) = (*selected).as_ref() {
                                if !list.entries.iter().any(|e| &e.hash == sel) {
                                    selected.set(None);
                                }
                            }
                            entries.set(list.entries);
                        }
                        Err(_e) => {
                            // Silent; surfaced via button-triggered refresh if needed
                        }
                    }
                    loading.set(false);
                }
            });
        })
    };

    // Initial load
    {
        let toast_api = toast_api.clone();
        use_effect_with((), move |_| {
            // initial load (no mouse event)
            let toast_api = toast_api.clone();
            wasm_bindgen_futures::spawn_local(async move {
                #[cfg(target_arch = "wasm32")]
                {
                    let _ = retry_once_on_500(|| crate::api2::presets_client::wasm::list(), toast_api.as_ref(), "Server unavailable. Please try again later.")
                        .await;
                }
            });
            || ()
        });
    }

    let on_save = {
        let preset = props.preset.clone();
        let toast_api = toast_api.clone();
        let strict = strict.clone();
        let refresh = refresh.clone();
        let selected = selected.clone();
        Callback::from(move |_e: web_sys::MouseEvent| {
            let name_default = (*preset).label.clone().unwrap_or_else(|| "Untitled".into());
            let name = web_sys::window().and_then(|w| w.prompt_with_message_and_default("Preset name:", &name_default).ok().flatten());
            if let Some(name) = name {
                let p = (*preset).clone();
                let fail_on_conflict = *strict;
                let toast_api = toast_api.clone();
                let refresh = refresh.clone();
                let selected = selected.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    #[cfg(target_arch = "wasm32")]
                    {
                        match retry_once_on_500(
                            || crate::api2::presets_client::wasm::save(&name, &p, fail_on_conflict),
                            toast_api.as_ref(),
                            "Server unavailable. Please try again later.",
                        )
                        .await
                        {
                            Ok(resp) => {
                                if let Some(api) = toast_api.as_ref() {
                                    api.add.emit(crate::components::toast::ToastRequest {
                                        message: format!("Saved '{}' (#{})", resp.name, &resp.hash[..8]),
                                        action_label: None,
                                        on_action: None,
                                        kind: Some(crate::components::toast::ToastKind::Success),
                                        duration_ms: None,
                                    });
                                }
                                selected.set(Some(resp.hash));
                                // Synthesize a MouseEvent for the callback type
                                let evt = web_sys::MouseEvent::new("click").ok();
                                if let Some(e) = evt {
                                    refresh.emit(e);
                                }
                            }
                            Err(err) => {
                                if let Some(api) = toast_api.as_ref() {
                                    api.add.emit(crate::components::toast::ToastRequest {
                                        message: format!("Save failed: {}", err),
                                        action_label: None,
                                        on_action: None,
                                        kind: Some(crate::components::toast::ToastKind::Error),
                                        duration_ms: None,
                                    });
                                }
                            }
                        }
                    }
                });
            }
        })
    };

    let on_delete = {
        let selected = selected.clone();
        let toast_api = toast_api.clone();
        let refresh = refresh.clone();
        Callback::from(move |_e: web_sys::MouseEvent| {
            let Some(hash) = (*selected).as_ref().cloned() else {
                return;
            };
            let ok = web_sys::window()
                .map(|w| w.confirm_with_message(&format!("Delete preset #{}? This cannot be undone.", &hash[..8])).ok().unwrap_or(false))
                .unwrap_or(false);
            if !ok {
                return;
            }
            let toast_api = toast_api.clone();
            let refresh = refresh.clone();
            let selected = selected.clone();
            wasm_bindgen_futures::spawn_local(async move {
                #[cfg(target_arch = "wasm32")]
                {
                    match retry_once_on_500(
                        || crate::api2::presets_client::wasm::delete(&hash),
                        toast_api.as_ref(),
                        "Server unavailable. Please try again later.",
                    )
                    .await
                    {
                        Ok(()) => {
                            if let Some(api) = toast_api.as_ref() {
                                api.add.emit(crate::components::toast::ToastRequest {
                                    message: format!("Deleted #{}", &hash[..8]),
                                    action_label: None,
                                    on_action: None,
                                    kind: Some(crate::components::toast::ToastKind::Success),
                                    duration_ms: None,
                                });
                            }
                            selected.set(None);
                            let evt = web_sys::MouseEvent::new("click").ok();
                            if let Some(e) = evt {
                                refresh.emit(e);
                            }
                        }
                        Err(err) => {
                            if let Some(api) = toast_api.as_ref() {
                                api.add.emit(crate::components::toast::ToastRequest {
                                    message: format!("Delete failed: {}", err),
                                    action_label: None,
                                    on_action: None,
                                    kind: Some(crate::components::toast::ToastKind::Error),
                                    duration_ms: None,
                                });
                            }
                        }
                    }
                }
            });
        })
    };

    let on_select_entry = {
        let selected = selected.clone();
        let preset = props.preset.clone();
        let toast_api = toast_api.clone();
        Callback::from(move |hash: String| {
            selected.set(Some(hash.clone()));
            // Clone handles for use inside async block to avoid moving them out of the outer closure
            let preset2 = preset.clone();
            let toast_api2 = toast_api.clone();
            wasm_bindgen_futures::spawn_local(async move {
                #[cfg(target_arch = "wasm32")]
                {
                    match retry_once_on_500(
                        || crate::api2::presets_client::wasm::get(&hash),
                        toast_api2.as_ref(),
                        "Server unavailable. Please try again later.",
                    )
                    .await
                    {
                        Ok(p) => {
                            preset2.set(p);
                        }
                        Err(err) => {
                            if let Some(api) = toast_api2.as_ref() {
                                api.add.emit(crate::components::toast::ToastRequest {
                                    message: format!("Load failed: {}", err),
                                    action_label: None,
                                    on_action: None,
                                    kind: Some(crate::components::toast::ToastKind::Error),
                                    duration_ms: None,
                                });
                            }
                        }
                    }
                }
            });
        })
    };

    html! {
        <div class="rail-card rail-card--stack" aria-label="Presets" data-testid="presets-panel">
            <div class="rail-header">
                <div class="rail-title">{"Presets"}</div>
                <div class="rail-actions">
                    <label class="rail-chip" aria-label="Strict (fail on conflict)">
                        <input type="checkbox" checked={*strict} oninput={{
                            let strict = strict.clone();
                            Callback::from(move |e: InputEvent| {
                                let target = e.target_dyn_into::<web_sys::HtmlInputElement>();
                                if let Some(inp) = target { strict.set(inp.checked()); }
                            })
                        }} />
                        <span>{"Strict"}</span>
                    </label>
                    <button class="rail-btn" onclick={refresh.clone()} aria-busy={(*loading).to_string()} disabled={*loading}>
                        { if *loading {"Refreshing…"} else {"Refresh"} }
                    </button>
                    <button class="rail-btn rail-btn--primary" onclick={on_save} aria-label="Save current as preset">{"Save"}</button>
                    <button class="rail-btn" onclick={on_delete} aria-label="Delete selected preset" disabled={(*selected).is_none()}> {"Delete"} </button>
                </div>
            </div>
            <div class="rail-meta">{format!("{} preset{}", entries.len(), if entries.len() == 1 { "" } else { "s" })}</div>
            <div role="listbox" aria-label="Preset list" class="rail-list">
                { for entries.iter().map(|e| {
                    let is_sel = (*selected).as_ref().map(|h| h==&e.hash).unwrap_or(false);
                    let cb = {
                        let on_select_entry = on_select_entry.clone();
                        let hash = e.hash.clone();
                        Callback::from(move |_| on_select_entry.emit(hash.clone()))
                    };
                    html!{
                        <button class={classes!("rail-list-item", if is_sel {"selected"} else {""})} role="option" aria-selected={is_sel.to_string()} onclick={cb} title={format!("{} — #{}", e.name, &e.hash[..8])}>
                            <span class="rail-item-name">{format!("{}", e.name)}</span>
                            <span class="rail-pill">{format!("#{}", &e.hash[..8])}</span>
                        </button>
                    }
                }) }
            </div>
        </div>
    }
}
