92-theta-preset-norming — Outcome
=================================

Date: 2026-02-03
Owner: claro-fix, agentic-llm
Branch: workspace edits (local)

Summary
-------
This work completed the planned normalization and UI wiring around theta presets so the editor shows an authoritative, deterministic preset view that matches the render payload. Key parts implemented in this change set:

- `TraceThetaPreset::Custom` now carries explicit numeric bounds `(min, max)` and is used by the UI as the authoritative per-trace representation for custom windows.
- The `ThetaWindowSection` component was refactored to be parent-driven (props: `active_preset`, `active_min`, `active_max`) and is a controlled input with reliable selection behaviour.
- The `LayerInspector` now deterministically computes the display preset shown to the user: it prefers the edited `TraceState` when intentional, but will prefer the `CanvasEntry`-derived preset when the trace appears to be an unmodified default — ensuring the inspector reflects the actual render payload on pageload.
- UI option selection was hardened by explicitly marking the matching `<option selected=...>` so browsers show the intended label reliably.
- Temporary diagnostic logs added during investigation were removed before finalization.
- Removed legacy/global theta persistence keys (per-trace state is authoritative in RAM).

Files changed
-------------
- `src/model/trace.rs` — `TraceThetaPreset::Custom(min,max)` and helpers (window, code, from_code, match_window) refined.
- `src/components/theta_window_section.rs` — made prop-driven, controlled select, explicit option `selected` attributes.
- `src/components/layer_inspector.rs` — added deterministic display preset computation `display_preset_for_inspector`, `display_theta_preset_for_entry` usage, explicit option selection, custom bounds wiring, and removed temporary logs.
- `src/persistence.rs` — removed the global/default theta persistence key usage (no longer used for per-trace defaults).
- Minor related callers updated to use `Custom(min,max)` where appropriate (render payload helpers, inspector commit handlers).

Deliverables checklist (from task brief)
--------------------------------------
- Updated type surface: `TraceThetaPreset` used everywhere — PARTIALLY COMPLETED
  - Status: The canonical `TraceThetaPreset` is the authoritative type for UI and trace state in the frontend; `Custom(min,max)` is implemented and used in the inspector and theta editor. A full repo-wide removal of any hypothetical legacy type was not necessary in this workspace snapshot (no legacy type found), but the frontend now consistently relies on `TraceThetaPreset` for preset logic.

- Centralized parsing/matching helpers (codes, match-with-eps) — COMPLETED (for active areas)
  - Status: `src/theta.rs` and `TraceThetaPreset::match_window` are used for eps-based matching (eps = 0.001). `theta_preset_from_code` / `from_code` are in place and used by the inspector & editor.

- DomainMode / domain_to_window updated to use the canonical type — NOT APPLICABLE/NOT CHANGED
  - Status: DomainMode remains unchanged in this patch; the render builders already resolve numeric windows using `domain_to_window` as before. No breaking changes to orchestrator APIs were required.

- UI & payload references updated to use `TraceThetaPreset` — COMPLETED (inspector + theta editor + payload wiring)
  - Status: The `LayerInspector` and `ThetaWindowSection` are now deterministic and show the correct preset/window for both trace-owned state and entry-derived previews. The render payload builders read numeric windows from entries (unchanged) so renders match UI display.

- Tests updated & strengthened — NOT COMPLETED
  - Status: No new unit tests were added in this change set. `cargo check` was run and is clean. Adding targeted unit tests for `display_theta_preset` and the eps-match behaviour is recommended as a follow-up.

- Documentation updated — NOT COMPLETED
  - Status: No docs changed in this patch. Recommend updating docs to mention `Custom(min,max)` semantics and the deterministic display preference.

Verification & results
----------------------
- Build: `cargo check` passed for the frontend workspace after edits.
- Manual UI verification: The inspector now reflects the rendered theta window on pageload in the reported scenario (the `CanvasEntry` request had start/end = ±8π; the inspector displays `Entire [-8pi,8pi]` or `Custom` with explicit bounds as appropriate). The user confirmed the UI change was working.

How to reproduce locally
------------------------
1. Start the backend and the frontend dev server:

```bash
cargo run -p pf-synth-backend
trunk serve
```

2. Open browser DevTools Console and load the app. Inspect the Layer Inspector for a layer whose render payload uses a document-derived theta window; the inspector dropdown should show the same preset or `Custom` with matching numeric bounds. The HTTP payload and the inspector display should match.

Outstanding / next steps
------------------------
- Add unit tests for `TraceThetaPreset::match_window` and `display_theta_preset_for_entry` covering eps boundary cases (eps = 0.001) — Recommended prior to merge.
- Add a small UI badge when the inspector is showing an entry-derived preview (optional, for user clarity).
- Commit the changes on a feature branch (`92-theta-preset-norming`) and open the PR with this outcome attached.

Notes
-----
- This outcome file documents the work performed in the frontend crate to make theta preset display deterministic and to persist custom numeric ranges per-trace. The large migration checklist in `tasks/92-theta-preset-norming.md` described a wider, repo-level sweep. The changes here complete the UI and model behaviour required by that task; the remaining items are primarily tests, docs, and the mechanical step of authoring a PR branch and commit history.

If you'd like, I can now:
- add the unit tests (recommended),
- add the UI badge indicating entry-derived preview,
- or prepare and create a commit on a branch and open a PR with this outcome attached.

-- agentic-llm
