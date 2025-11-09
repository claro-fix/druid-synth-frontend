# 05 — Settings persistence (flat keys)
Status: planned
Milestone: R1 (settings)
Owner: single-agent
Related: PLAN.md → Persistence & Migration; IMPLEMENTATION.md → 05
Depends on: none

## Purpose
Introduce deterministic persistence for editor settings using flat localStorage keys under `pfse:*` with sane defaults and safe fallbacks.

## Scope
- Implement `src/persistence.rs` with get/set helpers, defaults, and JSON parse + fallback.
- Keys include: `theme`, `render_trigger_policy`, `render_debounce_ms`, `show_recent_in_canvas`, `history_k`, `max_history`, `default_render_px`, `default_theta_mode`, `custom_theta_min`, `custom_theta_max`, `zoom_snaps`, `enable_shortcut_hints`, `export_include_label`, `export_format`, `export_filename_pattern`, `export_dpi`, `audio_cues_enabled`, `version`.

## Deliverables
- `src/persistence.rs`
- Calls from scaffold to read/write a couple of keys (smoke path)

## Acceptance
- Fresh load uses defaults; user changes persist across reloads.
- Corrupt values fall back to defaults with no crash.

## Tasks
- [ ] Define Settings struct(s) or per-key helpers with deterministic defaults.
- [ ] Implement `get_json`, `set_json`, `get_str`, `set_str`, etc., with prefix `pfse:`.
- [ ] Add minimal wiring: e.g., theme read on startup; toggle write persists.
- [ ] Document keys in comments, including version integer.

## Tests
- [ ] Unit: round-trip for representative keys.
- [ ] Unit: inject corrupt JSON and confirm default + quarantine behavior TBD in 06.

## Dependencies
- None.

## Rollback
- Stub helpers to no-op; remove calls from scaffold.

## Notes
- Keep API small; migration/backups are added in 06.

## Docs impact
- README.md
	- Add "Settings & Persistence" section explaining pfse:* flat keys, defaults, and how to reset (localStorage clear command) with caution.
- pf_synth_preset_editor_spec.md
	- Document the list of keys, types, and defaults; note determinism policy and safe no-op when feature disabled (if applicable).
- AGENTS.md
	- Reinforce persistence invariant (feature gate, no hidden side effects) and mention `persistence.rs` as the entry point.
- CHANGELOG.md
	- Unreleased: "Introduced local settings persistence via pfse:* flat keys (with defaults)." 
