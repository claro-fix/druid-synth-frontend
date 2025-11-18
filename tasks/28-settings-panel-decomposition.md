# Task 28 — SettingsPanel decomposition (left sidebar)

Status: Proposed
Branch: 28-settings-panel-decomposition
Related: docs/YEW_COMPONENT_DESIGN.md (RFC), docs/YEW_MONOLITH_MIGRATION.md (guide), docs/UI_STYLE_GUIDE.md
Target file: `src/components/settings_panel.rs` (~864 LOC)

## Motivation
`SettingsPanel` mixes multiple unrelated concerns (theme, render policy/debounce, history, render size, theta, zoom snaps, export, audio cues). This inflates risk of regressions and hinders focused testing.

## Goals
- Extract dedicated child components/sections per concern with minimal props and clear callbacks.
- Keep persistence keys and behaviors unchanged; preserve ARIA/test hooks.

## Non-goals
- Visual redesign; new settings; persistence semantics changes.

## Plan (phased; green-between-steps)
1) Helpers first
- Move `parse_zoom_snaps_str` and `format_zoom_snaps` into `components/helpers.rs` (or `view/helpers.rs`) with unit tests.

2) Section extraction
- ThemeSection (theme select + immediate class toggle on body).
- RenderPolicySection (policy select + debounce input with clamp & toast).
- RecentToggleSection (show recent toggle via SettingsContext).
- HistoryControlsSection (history_k, max_history with clamp & toasts).
- RenderSizeSection (default render px).
- ThetaSection (mode select; custom min/max if present).
- ZoomSnapsSection (string parse/format; deterministic canonicalization).
- ExportSection (format, filename pattern, embed metadata, dpi).
- AudioCuesSection (enable/disable).

3) Orchestration
- Keep `SettingsPanel` as a thin orchestrator composing the sections; closures hoisted outside `html!`.

## Acceptance criteria
- Build/tests PASS after each phase; unit tests exist for zoom snaps helpers.
- No behavior drift in persistence writes or toasts; ARIA/test hooks preserved.
- `settings_panel.rs` LOC reduced by ≥40%.

## References
- RFC: `docs/YEW_COMPONENT_DESIGN.md`
- Migration: `docs/YEW_MONOLITH_MIGRATION.md`
- Style: `docs/UI_STYLE_GUIDE.md`

## Next steps (after approval)
- Create branch; extract helpers + unit tests; proceed with section components incrementally.
