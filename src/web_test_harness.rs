//! Minimal in-browser test harness to run a subset of wasm tests and report to DOM/console.

#[cfg(all(target_arch = "wasm32", feature = "web_tests"))]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn run_web_tests() {
    use wasm_bindgen::JsValue;
    let doc = web_sys::window().and_then(|w| w.document());
    let root = doc.as_ref().and_then(|d| d.get_element_by_id("web-tests"));
    let log = |msg: &str| {
        web_sys::console::log_1(&JsValue::from_str(msg));
        if let (Some(d), None) = (&doc, &root) {
            let el = d.create_element("pre").ok();
            if let Some(el) = el {
                el.set_text_content(Some(msg));
                let _ = d.body().unwrap().append_child(&el);
            }
        } else if let (Some(_d), Some(root)) = (&doc, &root) {
            let el = _d.create_element("div").ok();
            if let Some(el) = el {
                el.set_text_content(Some(msg));
                let _ = root.append_child(&el);
            }
        }
    };
    let mut passed = 0usize;
    let mut failed = 0usize;

    // Test 1: polyphony cap
    let mut s = crate::PublicAppSettings::default();
    s.audio_cues_enabled = true;
    s.notify_f0_norm = 0.5;
    let specs: Vec<crate::audio_cues::VoiceSpec> =
        (0..9).map(|i| crate::audio_cues::VoiceSpec { multiplier: 1.0 + i as f32 * 0.1, amplitude: 1.0, phase: 0.0 }).collect();
    let base = crate::audio_cues::cue_base_hz(crate::audio_cues::Cue::Start, s.notify_f0_norm);
    crate::audio_cues::play_with(&s, base, &specs);
    match crate::audio_cues::__test_get_metrics() {
        Some((vc, _f)) if vc == 7 => {
            log("ok: polyphony_capped == 7");
            passed += 1;
        }
        Some((vc, _)) => {
            log(&format!("fail: polyphony_capped expected 7 got {}", vc));
            failed += 1;
        }
        None => {
            log("fail: no metrics available");
            failed += 1;
        }
    }

    // Summary
    log(&format!("web-tests summary: passed={}, failed={}", passed, failed));

    // Tiny demo UI: buttons to play cues and a table showing last voice metrics
    if let Some(d) = &doc {
        let root = d.get_element_by_id("web-tests").unwrap_or_else(|| d.body().unwrap().into());
        let make_btn = |label: &str, cue: crate::audio_cues::Cue| {
            let el = d.create_element("button").unwrap();
            el.set_text_content(Some(label));
            let mut s = crate::PublicAppSettings::default();
            s.audio_cues_enabled = true;
            let closure = wasm_bindgen::closure::Closure::wrap(Box::new(move || {
                let base = crate::audio_cues::cue_base_hz(cue, 0.5);
                crate::audio_cues::play_with(
                    &s,
                    base,
                    &[
                        crate::audio_cues::VoiceSpec { multiplier: 1.0, amplitude: 1.0, phase: 0.0 },
                        crate::audio_cues::VoiceSpec { multiplier: 2.0, amplitude: 0.3, phase: 0.0 },
                        crate::audio_cues::VoiceSpec { multiplier: 0.5, amplitude: 0.2, phase: 0.0 },
                    ],
                );
                if let Some((vc, freqs)) = crate::audio_cues::__test_get_metrics() {
                    web_sys::console::log_1(&wasm_bindgen::JsValue::from_str(&format!("voices={}, freqs={:?}", vc, freqs)));
                    if let Some(panel) = d.get_element_by_id("osc-panel") {
                        panel.set_text_content(Some(&format!("voices={}, freqs={:?}", vc, freqs)));
                    }
                }
            }) as Box<dyn FnMut()>);
            el.add_event_listener_with_callback("click", closure.as_ref().unchecked_ref()).unwrap();
            closure.forget();
            el
        };
        let container = d.create_element("div").unwrap();
        container.set_attribute("style", "position:fixed;bottom:12px;left:12px;display:flex;gap:8px;z-index:2000;").ok();
        container.append_child(&make_btn("Play Start", crate::audio_cues::Cue::Start)).ok();
        container.append_child(&make_btn("Play Complete", crate::audio_cues::Cue::Complete)).ok();
        container.append_child(&make_btn("Play Error", crate::audio_cues::Cue::Error)).ok();
        container.append_child(&make_btn("Play Manual", crate::audio_cues::Cue::Manual)).ok();
        let panel = d.create_element("div").unwrap();
        panel.set_id("osc-panel");
        panel.set_attribute("style", "margin-left:12px;color:#cde;font:12px monospace;").ok();
        panel.set_text_content(Some("voices=0, freqs=[]"));
        container.append_child(&panel).ok();
        d.body().unwrap().append_child(&container).ok();
    }
}
