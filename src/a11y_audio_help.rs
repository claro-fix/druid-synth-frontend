//! Web Speech helper for speaking audio cue help (wasm-only). Falls back to no-op when unavailable.

#[cfg(target_arch = "wasm32")]
pub fn speak(text: &str) -> bool {
    let Some(win) = web_sys::window() else {
        return false;
    };
    let Some(speech) = win.speech_synthesis().ok() else {
        return false;
    };
    let u = web_sys::SpeechSynthesisUtterance::new_with_text(text).ok();
    if let Some(utt) = u {
        speech.speak(&utt);
        true
    } else {
        false
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn speak(_text: &str) -> bool {
    false
}
