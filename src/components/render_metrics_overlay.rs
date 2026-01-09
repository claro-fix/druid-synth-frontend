use yew::prelude::*;
use wasm_bindgen::JsCast;

#[derive(Properties, PartialEq, Clone)]
pub struct RenderMetricsOverlayProps {
    #[prop_or_default]
    pub initially_visible: bool,
}

#[function_component(RenderMetricsOverlay)]
pub fn render_metrics_overlay(props: &RenderMetricsOverlayProps) -> Html {
    let visible = use_state(|| props.initially_visible);
    // Keyboard toggle: press 'M' to toggle overlay
    {
        let visible = visible.clone();
        use_effect_with((), move |_| {
            let Some(window) = web_sys::window() else {
                // Return a no-op cleanup with the same inferred type by boxing
                let cleanup: Box<dyn FnOnce()> = Box::new(|| {});
                return cleanup;
            };
            let handler = gloo::events::EventListener::new(&window, "keydown", move |e| {
                if let Some(ke) = e.dyn_ref::<web_sys::KeyboardEvent>() {
                    if ke.key().eq_ignore_ascii_case("m") {
                        let next = !*visible;
                        visible.set(next);
                    }
                }
            });
            // Return cleanup closure
            let cleanup: Box<dyn FnOnce()> = Box::new(move || drop(handler));
            cleanup
        });
    }

    // Poll metrics regularly via orchestrator service snapshot
    let metrics = use_state(crate::render_orchestrator::OrchestratorMetrics::default);
    let svc = crate::render_orchestrator::use_render_orchestrator();
    {
        let metrics = metrics.clone();
        let svc = svc.clone();
        use_effect_with((), move |_| {
            let interval = gloo::timers::callback::Interval::new(300, move || {
                if let Some(s) = svc.as_ref() {
                    let snap = s.snapshot();
                    metrics.set(snap.metrics);
                }
            });
            move || drop(interval)
        });
    }

    if !*visible {
        return html! {};
    }

    let avg_lat = crate::render_orchestrator::average_latency(&metrics);
    let policy = crate::persistence::get_render_trigger_policy();
    let policy_name = format!("{:?}", policy);

    html! {
        <div class="metrics-overlay" role="region" aria-label="Render metrics overlay">
            <div class="row"><strong>{"Requests:"}</strong>{format!(" {}", metrics.total_requests)}</div>
            <div class="row"><strong>{"Executed:"}</strong>{format!(" {}", metrics.executed)}</div>
            <div class="row"><strong>{"Stale dropped:"}</strong>{format!(" {}", metrics.dropped_stale)}</div>
            <div class="row"><strong>{"Skipped (hash match):"}</strong>{format!(" {}", metrics.skipped_hash_match)}</div>
            <div class="row"><strong>{"Last latency:"}</strong>{metrics.last_latency_ms.map(|v| format!("{} ms", v)).unwrap_or_else(||"—".into())}</div>
            <div class="row"><strong>{"Avg latency:"}</strong>{avg_lat.map(|v| format!("{:.1} ms", v)).unwrap_or_else(||"—".into())}</div>
            <div class="row"><strong>{"In flight:"}</strong>{if metrics.in_flight {"yes"} else {"no"}}</div>
            <div class="row"><strong>{"Policy:"}</strong>{policy_name}</div>
        </div>
    }
}
