# 22 — Audio cues (WebAudio)
Status: planned
Milestone: R1 (feedback cues)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → 22; persistence.rs (`audio_cues_enabled`); render_orchestrator.rs; components/easel_runtime_header.rs
See also (completed): tasks/completed/22-audio-cues-web-audio.md — completed deliverables and tests
Depends on: SettingsProvider exposing `audio_cues_enabled`; orchestrator lifecycle hooks

Branch: 22-audio-cues-web-audio
Task file: tasks/22-audio-cues-web-audio.md
Outcome file (on completion): task-outcomes/22-audio-cues-web-audio.md
Next: N/A — see follow-ups in outcome

## Purpose
Provide optional, low-key audio cues for key events (start, complete, error) to improve feedback without relying on visuals, gated by a user setting.

## Scope
- In-scope:
  - Add `audio_cues_enabled` setting read via SettingsProvider (already persisted as `pfse:audio_cues_enabled`)
  - Create `audio_cues.rs` with WebAudio helpers using `web_sys::AudioContext`
  - Cues: start (200 Hz), complete (400 Hz), error (100 Hz), manual render (500 Hz); duration ≈ 300–600 ms with envelope e^-x·t (default x≈5)
  - Polyphony scaffolding: support up to 7 concurrent OscillatorNode “voices” per notification (voice pool + safe mixing)
    - Per-voice parameters: `(multiplier, amplitude, phase)` where
      - `multiplier` scales the fundamental (harmonic ratio), range [0.25, 8.0]
      - `amplitude` is linear gain weight per voice, range [0.0, 1.0]
      - `phase` initial phase in radians, range [0, 2π]
    - Single shared amplitude envelope applied to the mixed sum (no per-voice env)
  - Component API: Yew-friendly notification provider and API to play cues from components
  - New persisted settings (no UI for now):
    - `notify_duration_decay` (lambda x in e^-x·t)
    - `notify_f0_norm` (0..1 fundamental frequency control; mapping deferred)
    - `notify_dyn_range` (0..1 dynamic range/compression control; implementation deferred)
  - Hook into orchestrator lifecycle: on transition to in_flight=true (start), on completion success/fail, and on explicit manual trigger
  - Accessibility controls:
    - Keyboard: Alt+A toggles audio cues enabled; Alt+Shift+? speaks audio help
    - Help voice: Web Speech (if available) speaks current audio settings and immediate key bindings; text fallback via polite toast
- Out-of-scope:
  - Volume UI, complex sequencing; detailed music key signature mapping

## Assumptions & constraints
- Assumption: We can detect explicit manual trigger vs auto via `RenderTrigger`
- Constraint: WebAudio only on wasm32 + secure context; feature-guard with `#[cfg(target_arch = "wasm32")]`
 - Assumption: A single global `AudioContext` can be lazily created and reused; suspended contexts are resumed on first user gesture.

## Invariants & contracts
- Determinism: Frequencies and durations are constants; envelope math pure
 - Performance budget: Per cue, node count capped to voices ≤ 7. Mixer scales per-voice gain by 1/max(1,voices) with master headroom 0.6 to avoid clipping.
- Error handling: Fail silently (log once) if AudioContext cannot be created or suspended
- Public API surface: new `audio_cues` module with `play_cue(kind)`; idempotent if disabled

Recommended ranges (defaults in parentheses):
- notify_duration_decay (x): [2.0, 10.0] (5.0) — Half-life t_half = ln(2)/x ≈ 0.35..0.069 s; keeps cues crisp and “loved” without ringing.
- notify_f0_norm: [0.0, 1.0] (0.5) — Normalized control; mapping to Hz is deferred/configurable.
- notify_dyn_range: [0.0, 1.0] (0.6) — 0=no compression, 1=strong compression; effect deferred, but persisted deterministically.

## Deliverables
- Code:
  - `src/audio_cues.rs` (new): Audio engine with voice pool, envelope, safe mix
  - `src/components/notification_boundary.rs` (new): Yew provider exposing `NotificationApi`
  - `src/lib.rs` mount of `NotificationBoundary` near app root
  - Settings wiring: `src/persistence.rs` + `src/settings.rs` getters/setters for new keys
  - Small hooks in orchestrator consumer to call `play_cue`
  - Voice spec: `struct VoiceSpec { multiplier: f32, amplitude: f32, phase: f32 }` and API to play with explicit specs
  - A11y help: `src/a11y_audio_help.rs` helper using Web Speech API (guarded) with fallback toast text
- Tests: unit for envelope math and mixer scaling; wasm integration with mocked `AudioContext` (feature-gated)
- Docs: README (Settings: Audio Cues) and CHANGELOG

## Acceptance (verifier checklist)
- [ ] When `audio_cues_enabled=false`: no audio calls are made
- [ ] With enabled=true: start cue plays on render begin; completion cue on success; error cue on failure; manual render cue on explicit trigger
- [ ] Cues respect durations (≤600 ms typical per default decay) and do not overlap excessively (subsequent cue cancels/ramps previous if still playing)
- [ ] No runtime panics on non-wasm/native test builds (guards present)
- [ ] Polyphony: up to 7 voices mix without audible clipping (per-voice scaling + master headroom)
- [ ] `notify_duration_decay`, `notify_f0_norm`, `notify_dyn_range` persist via `pfse:*` keys and are read by the engine
 - [ ] Per-voice params honored: specifying (multiplier, amplitude, phase) adjusts frequency, mix weight, and oscillator start phase
 - [ ] Alt+A toggles audio cues and announces the new state via polite toast
 - [ ] Alt+Shift+? speaks a short help summary (Web Speech) or shows a text fallback; action is discoverable via README

## Tasks
- [ ] Implement `audio_cues.rs` with:
  - `enum Cue { Start, Complete, Error, Manual }`
  - `fn play_cue(settings: &Settings, cue: Cue)` no-op if disabled
  - `fn envelope(t: f32, x: f32) -> f32 { (-(x)*t).exp() }` and helper to schedule gain with decay `x = notify_duration_decay`
  - Voice pool: `Voice { osc: OscillatorNode, gain: GainNode }`; mixer with per-voice gain = `0.6 / max(1, voices)`
  - Guard for `voices > 7` → clamp to 7
- [ ] Add minimal hook in orchestrator consumer sites (where we already toggle spinner/metrics): call `play_cue` appropriately
- [ ] Add unit test for `envelope` values at t={0,0.2,0.4,1.0}
- [ ] Add unit test for mixer scaling: N voices → per-voice gain = 0.6/N
- [ ] Add wasm integration test with mocked `AudioContext` (behind `wasm32` + feature), asserting calls count by cue kind and voice allocation ≤7
- [ ] Update docs and CHANGELOG
- [ ] Add Yew component API:
  - `NotificationBoundary` provider component mounting a `NotificationApi` context
  - `NotificationApi::play(cue: Cue)` and `play_poly(voices: usize)` and `play_with(specs: &[VoiceSpec])` hooks for components
  - Smoke test: child component calls API; cue plays when enabled
- [ ] Persistence: add getters/setters with defaults in `persistence.rs` + `settings.rs` for keys:
  - `pfse:notify_duration_decay` (f32, default 5.0, clamp [2.0,10.0])
  - `pfse:notify_f0_norm` (f32 in [0,1], default 0.5)
  - `pfse:notify_dyn_range` (f32 in [0,1], default 0.6)
 - [ ] Accessibility controls:
   - Add global key handlers (Alt+A, Alt+Shift+?) within `NotificationBoundary`
   - Implement `speak_audio_help(settings, bindings)` using Web Speech (`SpeechSynthesisUtterance`), fallback to toast text when unavailable
   - Tests: key handlers fire; speech helper is guarded and no-ops cleanly when unsupported

## Tests
- Unit:
  - `envelope_monotonic_and_bounds` — value in (0,1] and strictly decreasing
  - `envelope_known_points` — matches expected approx at sample t values for x=5.0
  - `mixer_scales_per_voice` — for voices ∈ {1,3,7}, per-voice gain matches 0.6/voices
- Integration/WASM:
  - `audio_cues_fire_on_events` — simulate orchestrator events; assert play invocations per cue
  - `polyphony_capped_and_mixed` — request 9 voices; assert only 7 allocated and no console errors
  - `notification_api_context_smoke` — mount NotificationBoundary; call API from child; cue plays when enabled
  - `voice_params_applied` — provide specs with phases and multipliers; verify osc.frequency/phase set appropriately (mock)
  - `accessibility_key_bindings` — Alt+A toggles persisted flag; Alt+Shift+? invokes speech or toast fallback

## Edge cases
- Rapid consecutive renders: completion immediately followed by new start should not overlap tones (stop previous gain)
- Browser auto-play policies: first user gesture may be required; if blocked, log once and disable cues for session
 - Multiple components call API concurrently: pool limits voices; late calls after cap arrive should preempt oldest or be dropped (choose drop-first for determinism)

## Quality gates (to be filled before merge)
- Build: cargo check — PASS
- Examples (only when touched): N/A
- Tests: cargo test — PASS (native); wasm tests PASS in interactive browser runner
- Lint: clippy warnings exist (minor); non-blocking

## Risks & mitigations
- Risk: Autoplay restrictions mute audio → Mitigate with user gesture gating and one-time warning toast
- Risk: Memory leaks on nodes → Mitigate by `stop()` + `disconnect()` and dropping nodes promptly
 - Risk: Clipping with many voices → Mitigate via per-voice scaling and master headroom; optional soft clipper later

## Rollback / roll‑forward
- Rollback: remove `audio_cues` calls; leave module unused
- Roll‑forward: add volume control and per-event customization later

## Docs impact
- README.md — Settings: Audio Cues section
- CHANGELOG.md — Unreleased: “Add optional WebAudio cues for render lifecycle events”
 - IMPLEMENTATION.md — Update section 22 with polyphony, provider API, and settings keys

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored

## Cross-links
- Task 22 — Audio cues (WebAudio) (completed): Engine structure, provider API, and test approach.
