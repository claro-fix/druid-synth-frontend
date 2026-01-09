# n4 — Dogfooding audio cues
Status: planned
Milestone: N-series (developer ergonomics)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: Task 22 (audio cues), IMPLEMENTATION.md → 22; NotificationBoundary/Api
Depends on: Task 22 (engine + NotificationApi + settings)

Branch: n4-dogfooding-audio-cues
Task file: tasks/n4-dogfooding-audio-cues.md
Outcome file (on completion): task-outcomes/n4-dogfooding-audio-cues.md
Next:
- Define palette structs and defaults
- Wire developer hooks to trigger cues
- Add unit + wasm tests

## Purpose
Use the audio notification system to aid development by mapping common dev lifecycle events (open, success, fail, start, pause, done, exit, progress) to recognizable tones. Provide a small set of expressive, deterministic tone palettes for quick feedback without reading logs.

## Scope
- In-scope:
  - `AudioCuePalette` and `ToneMap` types with per-voice specs `(multiplier, amplitude, phase)`
  - Preset tone orientations: `Default`, `Stasis`, `Joy`, `Somber`, `Fury`, `Fear`
  - Developer hooks to trigger cues via `NotificationApi` for: open, success, fail, start, pause, done, exit, progress, and optional `progresses: Vec<ToneSpec>`
  - Optional persistence of selected palette name (flat key); no UI yet
- Out-of-scope:
  - Complex sequencing beyond simple arpeggios; user-editable palette UI

## Assumptions & constraints
- Assumes Task 22 provides `NotificationApi::play_with(specs: &[VoiceSpec])`
- Palettes are deterministic and small; no runtime randomization

## Invariants & contracts
- Determinism: Given a palette and event, the same voice specs are emitted each time
- Performance budget: ≤7 voices per event, ≤600 ms envelope duration
- Public API surface: `audio_palettes.rs` module with `AudioCuePalette`, `ToneMap`, and `palette_by_orientation(orientation)` factory

## Deliverables
- Code:
  - `src/audio_palettes.rs` (new): definitions + preset data + mapping
  - Small integration glue to call `NotificationApi::play_with` for dev events (feature-gated `dev_cues`)
  - Persistence wiring for `pfse:dev_audio_palette` (string) (optional)
- Tests: unit tests for palette selection and emitted voice vectors; wasm smoke test calling a couple of events
- Docs: README dev section; CHANGELOG

## Acceptance (verifier checklist)
- [ ] Preset orientations yield distinct, deterministic voice sets for each event
- [ ] Hooks can trigger cues for open/success/fail/start/pause/done/exit/progress
- [ ] Voices never exceed 7 and envelope lengths respect Task 22 settings
- [ ] Optional: selected palette name persisted and loaded on startup when feature enabled

## Tasks
- [ ] Define types:
  - `enum ToneOrientation { Default, Stasis, Joy, Somber, Fury, Fear }`
  - `struct VoiceSpec { multiplier: f32, amplitude: f32, phase: f32 }`
  - `struct ToneMap { open: Vec<VoiceSpec>, success: Vec<VoiceSpec>, fail: Vec<VoiceSpec>, start: Vec<VoiceSpec>, pause: Vec<VoiceSpec>, done: Vec<VoiceSpec>, exit: Vec<VoiceSpec>, progress: Vec<VoiceSpec>, progresses: Option<Vec<Vec<VoiceSpec>>> }`
  - `struct AudioCuePalette { label: Option<ToneOrientation>, timbre: ToneMap }`
- [ ] Author presets for each orientation with ≤7 voices per event; keep multipliers within [0.25, 8.0], amplitudes in [0,1], phases in [0,2π]
- [ ] Implement `palette_by_orientation(orientation)` and unit tests comparing against known vectors (hashable approx)
- [ ] Add feature-gated `dev_cues` glue to invoke events (e.g., behind keyboard shortcuts Ctrl+Alt+[key] or debug-only API)
- [ ] Add persistence for `pfse:dev_audio_palette` (string) with default "Default"; safe no-op when feature disabled
- [ ] Update docs and CHANGELOG

## Tests
- Unit:
  - `palette_vectors_deterministic` — orientation selects expected voice specs (approx equality on floats)
  - `voices_bounded` — max 7 voices per event; parameter clamps respected
- Integration/WASM:
  - `dev_cues_smoke` — with feature enabled, trigger a couple of events; ensure play_with invoked

## Edge cases
- Progresses vector long sequences: clamp to 7 voices per chord; per-event duration is still governed by Task 22 decay
- Missing palette (corrupt persistence): fallback to Default

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Examples: cargo check --examples — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Risk: Audible clutter in noisy environments → Developers can disable via setting or feature flag
- Risk: Float drift in comparisons → Use approx equality in tests

## Rollback / roll‑forward
- Rollback: remove `dev_cues` glue and palette lookups; keep data module unused
- Roll‑forward: add UI to select palette; allow per-event edits later

## Docs impact
- README.md — Dev cues section (feature-gated)
- CHANGELOG.md — Unreleased: “Add developer audio cue palettes and hooks”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored