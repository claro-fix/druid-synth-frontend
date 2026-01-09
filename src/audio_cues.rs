//! Optional WebAudio cues for render lifecycle events (wasm-only). No-ops on non-wasm.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Start,    // 200 Hz
    Complete, // 400 Hz
    Error,    // 100 Hz
    Manual,   // 500 Hz
}

/// Pure exponential decay envelope e^{-x t}.
pub fn envelope(t: f32, x: f32) -> f32 {
    (-x * t).exp()
}

/// Gain scaling per voice to avoid clipping; master headroom 0.6.
pub fn per_voice_gain(voices: usize) -> f32 {
    let n = voices.max(1) as f32;
    0.6 / n
}

#[derive(Clone, Copy, Debug)]
pub struct VoiceSpec {
    pub multiplier: f32, // [0.25, 8.0]
    pub amplitude: f32,  // [0.0, 1.0]
    pub phase: f32,      // [0, 2π]
}

impl Default for VoiceSpec {
    fn default() -> Self {
        Self { multiplier: 1.0, amplitude: 1.0, phase: 0.0 }
    }
}

/// Map Cue to a base fundamental frequency in Hz.
pub fn cue_base_hz(cue: Cue, f0_norm: f32) -> f32 {
    // Map normalized f0 in [0,1] to 150..600 Hz (gentle range); blend with cue default.
    let mapped = 150.0 + (600.0 - 150.0) * f0_norm.clamp(0.0, 1.0);
    let def = match cue {
        Cue::Start => 200.0,
        Cue::Complete => 400.0,
        Cue::Error => 100.0,
        Cue::Manual => 500.0,
    };
    // Weighted mix (0.5 default, 0.5 mapped)
    0.5 * def + 0.5 * mapped
}

/// Play a simple cue using default 3-voice spec.
pub fn play_cue(settings: &crate::settings::AppSettings, cue: Cue) {
    if !settings.audio_cues_enabled {
        return;
    }
    let f0 = cue_base_hz(cue, settings.notify_f0_norm);
    let specs = [
        VoiceSpec { multiplier: 1.0, amplitude: 1.0, phase: 0.0 },
        VoiceSpec { multiplier: 2.0, amplitude: 0.3, phase: 0.0 },
        VoiceSpec { multiplier: 0.5, amplitude: 0.2, phase: 0.0 },
    ];
    play_with(settings, f0, &specs);
}

/// wasm-only implementation; native builds are no-ops.
#[cfg(all(target_arch = "wasm32"))]
pub fn play_with(settings: &crate::settings::AppSettings, base_f0_hz: f32, specs: &[VoiceSpec]) {
    use web_sys::{window, AudioContext, OscillatorNode, GainNode, PeriodicWave, PeriodicWaveOptions};
    thread_local! {
        static CTX: std::cell::RefCell<Option<AudioContext>> = std::cell::RefCell::new(None);
        static ACTIVE: std::cell::RefCell<Vec<(OscillatorNode, GainNode)>> = std::cell::RefCell::new(Vec::new());
    }
    let Some(_win) = window() else {
        return;
    };
    // Get or create a shared AudioContext
    let ctx = CTX.with(|c| {
        let mut b = c.borrow_mut();
        if b.is_none() {
            *b = AudioContext::new().ok();
        }
        b.clone()
    });
    let Some(ctx) = ctx else {
        return;
    };
    // Cancel any previous active cue to avoid overlap
    ACTIVE.with(|a| {
        let mut v = a.borrow_mut();
        for (osc, gain) in v.drain(..) {
            let _ = osc.stop();
            let _ = gain.disconnect();
        }
    });
    let count = specs.len().min(7);
    if count == 0 {
        return;
    }
    let per = per_voice_gain(count);
    let master = ctx.create_gain().ok();
    if let Some(master_gain) = &master {
        master_gain.gain().set_value(1.0f32);
        let dest = ctx.destination();
        let _ = master_gain.connect_with_audio_node(&dest);
    }
    let mut voices: Vec<(OscillatorNode, GainNode)> = Vec::with_capacity(count);
    for spec in specs.iter().take(count) {
        let osc = ctx.create_oscillator().ok();
        let gain = ctx.create_gain().ok();
        if let (Some(osc), Some(gain)) = (osc, gain) {
            let freq = base_f0_hz * spec.multiplier.clamp(0.25, 8.0);
            osc.frequency().set_value(freq as f32);
            #[cfg(feature = "test-api")]
            TEST_LAST.with(|c| {
                let mut s = c.borrow_mut();
                s.freqs.push(freq as f32);
                s.phases.push(spec.phase as f32);
            });
            // If phase specified, approximate via PeriodicWave first harmonic with phase
            if spec.phase != 0.0 {
                let real = js_sys::Float32Array::new_with_length(2);
                let imag = js_sys::Float32Array::new_with_length(2);
                real.set_index(0, 0.0);
                imag.set_index(0, 0.0);
                real.set_index(1, spec.phase.cos());
                imag.set_index(1, spec.phase.sin());
                let opts = PeriodicWaveOptions::new();
                opts.set_real(&real);
                opts.set_imag(&imag);
                opts.set_disable_normalization(true);
                if let Ok(wave) = PeriodicWave::new_with_options(&ctx, &opts) {
                    let _ = osc.set_periodic_wave(&wave);
                }
            }
            let g = per * spec.amplitude.clamp(0.0, 1.0);
            gain.gain().set_value(g as f32);
            // Connect: osc -> gain -> master/dest
            let _ = osc.connect_with_audio_node(&gain);
            if let Some(master_gain) = &master {
                let _ = gain.connect_with_audio_node(master_gain);
            } else {
                let dest = ctx.destination();
                let _ = gain.connect_with_audio_node(&dest);
            }
            voices.push((osc, gain));
        }
    }
    // Start oscillators and schedule decay using a gain envelope on master
    let now = ctx.current_time();
    for (osc, _) in voices.iter() {
        let _ = osc.start();
    }
    if let Some(master_gain) = master {
        let g = master_gain.gain();
        let start = now;
        let _ = g.cancel_scheduled_values(start);
        g.set_value_at_time(1.0f32, start).ok();
        // Approximate e^{-x t} using setTargetAtTime with timeConstant = 1/x
        let tc = 1.0f64 / (settings.notify_duration_decay.max(0.001) as f64);
        let _ = g.set_target_at_time(0.0001f32, start, tc);
    }
    // Stop oscillators after ~600ms
    let stop_at = now + 0.6_f64;
    for (osc, _gain) in voices.iter() {
        let _ = osc.stop_with_when(stop_at);
    }
    // Retain as current active cue to allow cancellation on next play
    ACTIVE.with(|a| {
        *a.borrow_mut() = voices.clone();
    });
    #[cfg(feature = "test-api")]
    TEST_LAST.with(|c| {
        let mut s = c.borrow_mut();
        s.plays += 1;
        s.voices_used = voices.len();
    });
    // Context will auto-mix; keep it live
    let _ = ctx.resume();
}

#[cfg(all(target_arch = "wasm32", feature = "test-api"))]
#[derive(Default, Clone)]
pub struct TestSnapshot {
    pub plays: u32,
    pub voices_used: usize,
    pub freqs: Vec<f32>,
    pub phases: Vec<f32>,
}

#[cfg(all(target_arch = "wasm32", feature = "test-api"))]
thread_local! {
    static TEST_LAST: std::cell::RefCell<TestSnapshot> = std::cell::RefCell::new(TestSnapshot::default());
}

#[cfg(all(target_arch = "wasm32", feature = "test-api"))]
pub fn test_reset_audio_counters() {
    TEST_LAST.with(|c| *c.borrow_mut() = TestSnapshot::default());
}

#[cfg(all(target_arch = "wasm32", feature = "test-api"))]
pub fn test_get_audio_snapshot() -> TestSnapshot {
    TEST_LAST.with(|c| c.borrow().clone())
}

#[cfg(not(all(target_arch = "wasm32")))]
pub fn play_with(_settings: &crate::settings::AppSettings, _base_f0_hz: f32, _specs: &[VoiceSpec]) {
    // no-op on native
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_known_points() {
        let x = 5.0_f32;
        let e0 = envelope(0.0, x);
        let e02 = envelope(0.2, x);
        let e04 = envelope(0.4, x);
        let e10 = envelope(1.0, x);
        assert!((e0 - 1.0).abs() < 1e-6);
        assert!(e02 < 1.0 && e02 > 0.0);
        assert!(e04 < e02);
        assert!(e10 < e04);
    }

    #[test]
    fn mixer_scales_per_voice() {
        assert!((per_voice_gain(1) - 0.6).abs() < 1e-6);
        assert!((per_voice_gain(3) - 0.2).abs() < 1e-6);
        assert!((per_voice_gain(7) - (0.6 / 7.0)).abs() < 1e-6);
    }
}
