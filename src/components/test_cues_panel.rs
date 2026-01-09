use yew::prelude::*;

use crate::components::notification_boundary::NotificationApi;

#[function_component(TestCuesPanel)]
pub fn test_cues_panel() -> Html {
    let notif = use_context::<NotificationApi>();
    let settings_ctx = use_context::<crate::settings::AppSettingsContext>();

    let enabled = settings_ctx.as_ref().map(|s| s.settings.audio_cues_enabled).unwrap_or(false);

    let on_start = {
        let notif = notif.clone();
        Callback::from(move |_| {
            if let Some(api) = &notif {
                api.play_start.emit(())
            }
        })
    };
    let on_complete = {
        let notif = notif.clone();
        Callback::from(move |_| {
            if let Some(api) = &notif {
                api.play_complete.emit(())
            }
        })
    };
    let on_error = {
        let notif = notif.clone();
        Callback::from(move |_| {
            if let Some(api) = &notif {
                api.play_error.emit(())
            }
        })
    };
    let on_manual = {
        let notif = notif.clone();
        Callback::from(move |_| {
            if let Some(api) = &notif {
                api.play_manual.emit(())
            }
        })
    };

    html! {
        <div style="position:fixed; right: 12px; bottom: 12px; z-index: 2147483646; background: rgba(24,24,24,0.72); color: #fff; border-radius: 8px; padding: 8px; box-shadow: 0 2px 8px rgba(0,0,0,0.35); font-family: ui-sans-serif, system-ui, -apple-system, Segoe UI, Roboto, Arial;">
            <div style="font-size: 12px; opacity: 0.85; margin-bottom: 6px;">{"Test Cues"} <span style="opacity:0.7">{ if enabled { "(enabled)" } else { "(disabled)" } }</span></div>
            <div style="display:flex; gap: 6px; flex-wrap: wrap;">
                <button onclick={on_start} disabled={!enabled} style="font-size:12px; padding:4px 8px; border-radius:6px; border: 1px solid rgba(255,255,255,0.2); background: rgba(255,255,255,0.08); color:#fff; cursor:pointer;">{"Start"}</button>
                <button onclick={on_complete} disabled={!enabled} style="font-size:12px; padding:4px 8px; border-radius:6px; border: 1px solid rgba(255,255,255,0.2); background: rgba(255,255,255,0.08); color:#fff; cursor:pointer;">{"Complete"}</button>
                <button onclick={on_error} disabled={!enabled} style="font-size:12px; padding:4px 8px; border-radius:6px; border: 1px solid rgba(255,255,255,0.2); background: rgba(255,255,255,0.08); color:#fff; cursor:pointer;">{"Error"}</button>
                <button onclick={on_manual} disabled={!enabled} style="font-size:12px; padding:4px 8px; border-radius:6px; border: 1px solid rgba(255,255,255,0.2); background: rgba(255,255,255,0.08); color:#fff; cursor:pointer;">{"Manual"}</button>
            </div>
            <div style="margin-top:6px; font-size: 11px; opacity:0.75;">{"Tip: Alt+A toggles cues"}</div>
        </div>
    }
}
