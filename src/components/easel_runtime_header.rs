use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct EaselRuntimeHeaderProps {
    pub preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
    pub render_trigger: Callback<crate::render_orchestrator::RenderTrigger>,
    #[prop_or_default]
    pub on_snapshot: Callback<()>, // Trigger snapshot creation (Task 20)
    #[prop_or_default]
    pub on_download: Callback<()>, // Trigger PNG download of latest render
    #[prop_or_default]
    pub on_zoom_in: Callback<()>,
    #[prop_or_default]
    pub on_zoom_out: Callback<()>,
    #[prop_or_default]
    pub on_zoom_reset_100: Callback<()>,
    #[prop_or_default]
    pub on_zoom_fit_toggle: Callback<()>,
}

#[function_component(EaselRuntimeHeader)]
pub fn easel_runtime_header(props: &EaselRuntimeHeaderProps) -> Html {
    // Metrics polling (every ~300ms)
    let metrics = use_state(crate::render_orchestrator::OrchestratorMetrics::default);
    {
        let metrics = metrics.clone();
        use_effect_with((), move |_| {
            let interval = gloo::timers::callback::Interval::new(300, move || {
                if let Some(m) = crate::render_orchestrator::global_metrics_snapshot() {
                    metrics.set(m);
                }
            });
            move || drop(interval)
        });
    }

    let on_render_now = {
        let cb = props.render_trigger.clone();
        Callback::from(move |_| cb.emit(crate::render_orchestrator::RenderTrigger::ExplicitUserRequest))
    };

    let on_save_snapshot = {
        let snap_cb = props.on_snapshot.clone();
        Callback::from(move |_| snap_cb.emit(()))
    };

    let on_download = {
        let dl_cb = props.on_download.clone();
        Callback::from(move |_| dl_cb.emit(()))
    };

    let on_zoom_in = {
        let cb = props.on_zoom_in.clone();
        Callback::from(move |_| cb.emit(()))
    };
    let on_zoom_out = {
        let cb = props.on_zoom_out.clone();
        Callback::from(move |_| cb.emit(()))
    };
    let on_zoom_reset = {
        let cb = props.on_zoom_reset_100.clone();
        Callback::from(move |_| cb.emit(()))
    };
    let on_zoom_fit = {
        let cb = props.on_zoom_fit_toggle.clone();
        Callback::from(move |_| cb.emit(()))
    };

    let policy = crate::persistence::get_render_trigger_policy();
    let render_disabled = matches!(policy, crate::persistence::RenderTriggerPolicy::AutoOnChange | crate::persistence::RenderTriggerPolicy::AutoDebounced);

    html! {
        <div class="toolbar easel-header-bar" role="toolbar" aria-label="Easel header">
            <crate::components::easel_header::EaselHeader preset={props.preset.clone()} render_trigger={props.render_trigger.clone()} />
            <span style="flex:1"></span>
            <crate::components::render_policy_control::RenderPolicyControl />
            <div class="zoom-controls" role="group" aria-label="Zoom controls" style="display:inline-flex; gap:6px; margin:0 8px;">
                <button class="btn" onclick={on_zoom_out} aria-label="Zoom out">{"-"}</button>
                <button class="btn" onclick={on_zoom_reset} aria-label="Reset zoom to 100%">{"100%"}</button>
                <button class="btn" onclick={on_zoom_fit} aria-label="Toggle fit">{"Fit"}</button>
                <button class="btn" onclick={on_zoom_in} aria-label="Zoom in">{"+"}</button>
            </div>
            <button class="btn" onclick={on_download.clone()} aria-label="Download PNG">{"Download"}</button>
            <button class="btn" onclick={on_save_snapshot.clone()} aria-label="Save snapshot">{"Save"}</button>
            <button class="btn" onclick={on_render_now} disabled={render_disabled} aria-label="Render now">{ if metrics.in_flight { "Rendering…" } else { "Render" } }</button>
            <div class="metrics" role="status" aria-live="polite" title="orchestrator metrics">
                { format!("req={}, exec={}, stale={}, skip={}", metrics.total_requests, metrics.executed, metrics.dropped_stale, metrics.skipped_hash_match) }
                { if let Some(lat) = metrics.last_latency_ms { format!(" • {} ms", lat) } else { String::new() } }
            </div>
        </div>
    }
}
