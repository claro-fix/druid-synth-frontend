# N3 — A11y contributions: live status, audio cues help, and shortcuts

Status: recorded (cross-cutting outcome for Tasks 21 and 22)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: tasks/21-aria-live-and-toasts.md, tasks/22-audio-cues-web-audio.md
Branch: n3-a11y-audio-cues-and-help (virtual; spans multiple tasks)

## Summary
This outcome records accessibility improvements introduced across live status messaging and audio cues:
- Added a polite `aria-live` status announcer for render lifecycle (“Rendering…”, “Render complete (N ms)”) with duplicate suppression.
- Introduced optional audio cues with keyboard accessibility and discoverability support:
  - Global shortcuts: Alt+A toggles audio cues; Alt+Shift+? speaks a brief help summary of current audio settings and available key bindings.
  - Speech help uses the Web Speech API when available; otherwise falls back to a concise polite toast.
- Settings (persisted, no UI yet): `pfse:audio_cues_enabled`, `pfse:notify_duration_decay`, `pfse:notify_f0_norm`, `pfse:notify_dyn_range`.
- Deterministic strings and labels; test hooks ensure a stable DOM shape for a11y assertions.

## Why
Improve non-visual feedback and make render state and controls discoverable by screen reader users and keyboard-only users, maintaining deterministic behavior.

## Artifacts & locations
- Live status announcer: `src/components/status_announcer.rs` (planned) — single `role="status" aria-live="polite"` region mounted near root alongside ToastHost.
- Audio cues engine & provider: `src/audio_cues.rs` + `src/components/notification_boundary.rs` (planned) — exposes `NotificationApi` with `play`, `play_poly`, and `play_with(VoiceSpec)`.
- Speech help helper: `src/a11y_audio_help.rs` (planned) — guarded Web Speech synthesis with toast fallback.
- Persistence keys: in `src/persistence.rs` / `src/settings.rs` (planned) — flat keys listed above.

## Keyboard and a11y contract
- Live region: one instance only, text content deterministic, duplicate messages suppressed within 500 ms.
- Shortcuts:
  - Alt+A — Toggle audio cues, announce state change via polite toast.
  - Alt+Shift+? — Speak audio help or show fallback toast.
- Labels and roles: No change to landmark roles; new live region and help are non-intrusive.

## Tests (planned/added)
- WASM: presence of single live region; start/finish announcements once each; duplicate suppression works.
- WASM: Alt+A toggles and persists; Alt+Shift+? triggers speech or toast fallback (guarded by feature/availability).
- Unit: envelope math parameterization; mixer gain scaling bounds; deterministic string builders for help text.

## Determinism & performance
- No time-based label contents; dedupe window is a fixed constant.
- Audio engine enforces voice cap (≤7) and safe mixing (headroom 0.6); shared amplitude envelope.

## Risks & mitigations
- Screen-reader chatter during rapid renders → dedupe window and concise phrasing.
- Speech availability varies → guarded Web Speech usage with toast fallback.

## Acceptance snapshot
- A polite live region announces render lifecycle exactly once per event cluster.
- Keyboard shortcuts function and are discoverable via help; settings persist.

## Notes
This outcome cross-references Tasks 21 and 22; concrete code lands within those tasks’ branches. Future follow-up may consolidate a11y utilities under `src/a11y.rs` (see Task N2).
