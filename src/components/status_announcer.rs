use yew::prelude::*;

/// Visually-hidden live region that announces render start/finish events.
/// Driven by polling the global orchestrator metrics snapshot at 300 ms.
/// Guarantees a single mounted instance via a thread-local guard.
#[function_component(StatusAnnouncer)]
pub fn status_announcer() -> Html {
    // Single-mount guard
    thread_local! {
        static MOUNTED: std::cell::RefCell<bool> = const { std::cell::RefCell::new(false) };
    }

    let active = use_state(|| {
        MOUNTED.with(|m| {
            let mut b = m.borrow_mut();
            if *b {
                // Duplicate mount detected; warn once.
                #[cfg(target_arch = "wasm32")]
                web_sys::console::warn_1(&wasm_bindgen::JsValue::from_str("StatusAnnouncer already mounted; ignoring duplicate"));
                false
            } else {
                *b = true;
                true
            }
        })
    });

    if !*active {
        return html! {};
    }

    // Acquire orchestrator service once via context; safe to clone into interval closure.
    let svc = crate::render_orchestrator::use_render_orchestrator();

    // Internal state: previous in_flight flag, last announcement content/time, and current text.
    let prev_in_flight = use_state(|| false);
    let last_executed = use_state(|| 0_u64);
    let last_msg = use_state(String::new);
    let last_at_ms = use_state(|| 0u64);
    let text = use_state(String::new);

    // Poll metrics and update when in_flight transitions occur.
    {
        let prev_in_flight = prev_in_flight.clone();
        let last_msg = last_msg.clone();
        let last_at_ms = last_at_ms.clone();
        let text = text.clone();
        let svc = svc.clone();
        use_effect_with((), move |_| {
            let interval = gloo::timers::callback::Interval::new(300, move || {
                // Prefer context service snapshot when available; fallback to global metrics.
                if let Some(svc) = svc.as_ref() {
                    let snap = svc.snapshot();
                    let now_f = snap.metrics.in_flight;
                    let was_f = *prev_in_flight;
                    if !was_f && now_f {
                        let msg = crate::status_strings::rendering_start();
                        let now_ms = js_sys::Date::now() as u64;
                        if *last_msg != msg || now_ms.saturating_sub(*last_at_ms) >= 500 {
                            text.set(msg.to_string());
                            last_msg.set(msg.to_string());
                            last_at_ms.set(now_ms);
                        }
                        prev_in_flight.set(true);
                    } else if was_f && !now_f {
                        if snap.metrics.executed > *last_executed {
                            let dur = snap.metrics.last_latency_ms.unwrap_or(0);
                            let msg = crate::status_strings::render_complete_ms(dur);
                            let now_ms = js_sys::Date::now() as u64;
                            if *last_msg != msg || now_ms.saturating_sub(*last_at_ms) >= 500 {
                                text.set(msg.clone());
                                last_msg.set(msg);
                                last_at_ms.set(now_ms);
                            }
                            last_executed.set(snap.metrics.executed);
                        }
                        prev_in_flight.set(false);
                    }
                } else if let Some(m) = crate::render_orchestrator::global_metrics_snapshot() {
                    let now_f = m.in_flight;
                    let was_f = *prev_in_flight;
                    if !was_f && now_f {
                        // false -> true: announce start
                        let msg = crate::status_strings::rendering_start();
                        let now_ms = js_sys::Date::now() as u64;
                        // dedupe within 500 ms for identical messages
                        if *last_msg != msg || now_ms.saturating_sub(*last_at_ms) >= 500 {
                            text.set(msg.to_string());
                            last_msg.set(msg.to_string());
                            last_at_ms.set(now_ms);
                        }
                        prev_in_flight.set(true);
                    } else if was_f && !now_f {
                        // true -> false: announce completion exactly once per execution
                        if m.executed > *last_executed {
                            let dur = m.last_latency_ms.unwrap_or(0);
                            let msg = crate::status_strings::render_complete_ms(dur);
                            let now_ms = js_sys::Date::now() as u64;
                            if *last_msg != msg || now_ms.saturating_sub(*last_at_ms) >= 500 {
                                text.set(msg.clone());
                                last_msg.set(msg);
                                last_at_ms.set(now_ms);
                            }
                            last_executed.set(m.executed);
                        }
                        prev_in_flight.set(false);
                    }
                }
            });
            move || drop(interval)
        });
    }

    // Visually-hidden live region: perceivable by AT, not by sighted users.
    html! {
        <div role="status" aria-live="polite" aria-atomic="true" class="sr-only">{ (*text).clone() }</div>
    }
}
