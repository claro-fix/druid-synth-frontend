# 22 — Audio cues (WebAudio): Outcome

Status: completed
Date: 2025-11-12
Branch: 22-audio-cues-web-audio

## Summary
Implemented optional WebAudio cues for render lifecycle events with a small, deterministic audio engine and a Yew provider that wires keyboard shortcuts and orchestrator metrics. Added wasm browser tests to validate polyphony caps and parameter application without requiring wasm-pack.

## What changed
- New: `src/audio_cues.rs` — Audio engine with exponential decay envelope, voice specs, polyphony cap (≤7), safe mixing with master headroom; wasm-only playback via `web_sys::AudioContext`.
- New: `src/a11y_audio_help.rs` — Web Speech helper; gracefully no-ops when unavailable.
- New: `src/components/notification_boundary.rs` — Provider capturing orchestrator transitions and exposing `NotificationApi`. Global shortcuts:
  - Alt+A — toggle audio cues with toast
  - Alt+Shift+? — speak help or toast fallback (also triggers a manual cue)
- Updated: `src/render_orchestrator.rs` — metrics extended with `last_error_count` and `last_error_message`; error/manual cues wired.
- Updated: `src/settings.rs` — persisted settings: `audio_cues_enabled`, `notify_duration_decay`, `notify_f0_norm`, `notify_dyn_range` (clamped, feature-gated persistence).
- Updated: `src/lib.rs` — mounts provider and exposes public test helpers; `pub mod audio_cues`.
- Tests:
  - Native unit tests for envelope math and disabled-noop behavior.
  - Wasm: `tests/wasm_audio_cues.rs` with `wasm-bindgen-test` using a `test-api` snapshot to assert voice cap and parameter mapping.
- Build config: `Cargo.toml` enables required `web-sys` Audio/Speech features and adds `test-api`.

## How to use
- Start the app (Trunk): open the local URL in Chrome.
- Click once to allow audio. Press Alt+A to enable audio cues.
- Trigger a render to hear Start/Complete; induce an error to hear Error; use Alt+Shift+? for help + manual cue.

## How to test
- Native tests: cargo test -p pf-synth-preset-editor
- Wasm (interactive, no WebDriver required):
  - NO_HEADLESS=1 cargo test -p pf-synth-preset-editor --target wasm32-unknown-unknown --features test-api --test wasm_audio_cues -- --nocapture
  - Open the printed http://127.0.0.1:PORT URL in Chrome; both tests should pass.

## Acceptance checklist
- Cues play on Start/Complete/Error/Manual when enabled; disabled mode is a no-op.
- Durations are short (decay-driven, ≤ ~600 ms) and subsequent cues cancel/replace ongoing audio.
- Polyphony is capped at 7 with safe mixing.
- Settings persisted (when feature enabled) and respected.
- Alt+A and Alt+Shift+? work with toast/speech.

## Quality gates
- Build: PASS (cargo check --quiet)
- Tests: PASS (native); wasm tests pass in browser runner
- Lint: Minor warnings remain; non-blocking. Suggested: `cargo fix` follow-up for a few unused mut/noop clone.

## Follow-ups
- Optional UI “Test cue” button near settings for quick audio verification.
- README: add a short “Audio cues” section (settings and shortcuts).
