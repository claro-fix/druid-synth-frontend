//! Example: Virtualization performance harness.
//! Run with: cargo run --example virtualization_perf --features force-webdriver (if measuring in browser) or native for rough timing.
//! Generates synthetic activations vector at various sizes and measures component render time.

use std::time::Instant;
use yew::prelude::*;
use pf_synth_preset_editor::{PublicActivationsGrid};

#[function_component(PerfHarness)]
fn perf_harness() -> Html {
    let sizes = vec![200usize, 800, 1600, 3200];
    let logs = use_state(|| Vec::<String>::new());
    let resolution = use_state(|| 3200u32); // largest for initial mount
    let activations = use_state(|| vec![0.0f32; *resolution as usize]);
    let activations_edit = use_state(|| activations.iter().map(|v| format!("{:.3}", v)).collect::<Vec<_>>());
    let muted = use_state(|| vec![false; *resolution as usize]);
    let on_change = {
        let logs = logs.clone();
        Callback::from(move |()| {
            // placeholder refresh (legacy orchestrator not wired in new UI yet)
            let mut l = (*logs).clone();
            l.push("refresh".into());
            logs.set(l);
        })
    };

    // On mount iterate through sizes and measure set-state + render settle time (approximate)
    {
        let sizes = sizes.clone();
        let resolution = resolution.clone();
        let activations = activations.clone();
        let activations_edit = activations_edit.clone();
        let muted = muted.clone();
        let logs = logs.clone();
        use_effect(move || {
            wasm_bindgen_futures::spawn_local(async move {
                for sz in sizes {
                    let start_alloc = Instant::now();
                    let mut a = vec![0.0f32; sz];
                    // deterministic pattern
                    for (i, v) in a.iter_mut().enumerate() {
                        *v = ((i % 5) as f32) * 0.5;
                    }
                    let edit = a.iter().map(|v| format!("{:.3}", v)).collect::<Vec<_>>();
                    let m = vec![false; sz];
                    let alloc_ms = start_alloc.elapsed().as_millis();
                    let start_apply = Instant::now();
                    resolution.set(sz as u32);
                    activations.set(a);
                    activations_edit.set(edit);
                    muted.set(m);
                    let apply_ms = start_apply.elapsed().as_millis();
                    // allow next tick for render
                    gloo::timers::future::TimeoutFuture::new(30).await;
                    let mut l = (*logs).clone();
                    l.push(format!(
                        "size={} alloc_ms={} apply_ms={} (virtualized={})",
                        sz,
                        alloc_ms,
                        apply_ms,
                        if sz > pf_synth_preset_editor::virtualization::VIRTUALIZE_THRESHOLD { "yes" } else { "no" }
                    ));
                    logs.set(l);
                }
            });
            || ()
        });
    }

    html! {
        <div style="padding:12px; font-family:monospace;">
            <h3>{"Virtualization Perf Harness"}</h3>
            <p>{"Logs:"}</p>
            <ul>{ for (*logs).iter().map(|l| html!{ <li>{l.clone()}</li> }) }</ul>
            <div style="border:1px solid #333; margin-top:12px; padding:8px; max-height:400px; overflow:auto;">
                <PublicActivationsGrid resolution={resolution.clone()} activations={activations.clone()} activations_edit={activations_edit.clone()} muted={muted.clone()} on_change={on_change.clone()} />
            </div>
        </div>
    }
}

fn main() {
    yew::Renderer::<PerfHarness>::new().render();
}
