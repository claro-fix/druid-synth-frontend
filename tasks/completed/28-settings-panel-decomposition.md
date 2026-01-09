# Task 28 — SettingsPanel decomposition (left sidebar)

Status: In Progress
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
1) Helpers first (pure + tested)
- Move `parse_zoom_snaps_str` and `format_zoom_snaps` into `src/components/settings/helpers.rs` (or `src/components/helpers.rs`).
- Add unit tests that cover:
	- Parsing tolerant to commas/spaces; ignores non-finite and non-positive values
	- Clamp to [0.25, 6.0], sort ascending with partial_cmp, dedup via epsilon 1e-6
	- Empty input fallback to defaults (from `DEFAULT_ZOOM_SNAPS`)
	- Canonical formatting: one decimal for multiples of 0.5, otherwise two decimals

2) Section extraction (one-by-one, green between steps)
- ThemeSection
	- Inputs: none; reads/writes `persistence::keys::THEME` ("Dark"|"Light").
	- Behavior: When changed, persist and immediately toggle body class (wasm only).
	- ARIA/test: Select element retains id/data-testid; no change to labels.

- RenderPolicySection
	- Inputs: none; reads/writes `persistence::set_render_trigger_policy` via code string.
	- Debounce field: numeric input; clamps via `clamp_debounce_ms` and shows toast if clamped.
	- Immediate apply: call `use_render_orchestrator()?.set_debounce(v)` if service available; persist value.
	- ARIA/test: input ids and messages preserved.

- RecentToggleSection
	- Inputs: consumes `SettingsProvider` context; toggles `show_recent_in_canvas` via `set_show_recent_in_canvas`.
	- Persistence: unchanged (provider handles feature-gated persistence).
	- ARIA/test: checkbox id/data-testid preserved; role and label unchanged.

- HistoryControlsSection
	- Inputs: two numeric inputs: `history_k`, `max_history`.
	- Clamp: `history_k` to [1,64], `max_history` to [1,256]; toast on clamp.
	- Context: emit through `AppSettingsContext` setters; persist as today.
	- ARIA/test: same ids/data-testids.

- RenderSizeSection
	- Select for default render size in px; writes `persistence::keys::DEFAULT_RENDER_PX`.
	- No side effects beyond persist.

- ThetaSection
	- Select mode writes `DEFAULT_THETA_MODE`.
	- If custom mode, show min/max numeric inputs, canonicalize (swap if min>max) before persist.
	- Maintain same validators and ids.

- ZoomSnapsSection
	- Text input; uses helpers for parse/format and canonicalization.
	- Persist same key; keep display stable using formatted value.
	- Unit tests already cover helpers.

- ExportSection
	- Controls: format, filename pattern, embed metadata, dpi.
	- Persist to the same keys; explicit note that current build doesn’t embed metadata/DPI (toast).

- AudioCuesSection
	- Toggle enable/disable; reads/writes `DEFAULT_AUDIO_CUES_ENABLED` key (existing behavior preserved).

3) Orchestration (keep small and declarative)
- `SettingsPanel` becomes a thin shell that:
	- Imports sections from `src/components/settings/mod.rs` (re-exports of all sections)
	- Passes only the required props/context references
	- Keeps closures hoisted outside `html!` for readability and performance
	- Maintains section order and grouping per current UI

## Acceptance criteria
- Build/tests PASS after each phase; unit tests exist for zoom snaps helpers.
- No behavior drift in persistence writes or toasts; ARIA/test hooks preserved.
- `settings_panel.rs` LOC reduced by ≥40%.

## Checkbox usage instructions (multi-session tracking)
- Use the checklists below to track progress deterministically across sessions.
- Mark completion by changing "[ ]" to "[x]" and append a brief note with date and short commit hash, e.g.: `[x] Extract ThemeSection — 2025-11-18 @ 5606a6d`.
- Do not reorder checklist items; add new items at the end of the relevant list if needed.
- If a step is intentionally skipped, mark as `[x]` and add `SKIPPED:` with a one-line rationale.
- Keep the “Next focus” line updated to show the single immediate next action.

Next focus: [ ] Prepare PR for review (outcome summary, quick manual ARIA/persistence check)

## Operational checklist
- [x] Create `src/components/settings/` with `mod.rs` — 2025-11-18
- [x] Move helpers to `settings/helpers.rs` and add unit tests — 2025-11-18
- [x] Extract ThemeSection — 2025-11-18
- [x] Extract RenderPolicySection (with debounce clamp + toast, service.set_debounce) — 2025-11-18
- [x] Extract RecentToggleSection — 2025-11-18
- [x] Extract HistoryControlsSection — 2025-11-18
- [x] Extract RenderSizeSection — SKIPPED: handled within RenderPolicySection to avoid duplication
- [x] Extract ThetaSection — 2025-11-18
- [x] Extract ZoomSnapsSection (uses helpers) — 2025-11-18
- [x] Extract ExportSection — 2025-11-18
- [x] Extract AudioCuesSection — 2025-11-18
- [x] Refactor `SettingsPanel` into a thin orchestrator composing sections — 2025-11-18
- [x] Verify no behavior drift (manual clicks + grep for keys)
- [x] Ensure ARIA roles/labels and test hooks preserved
- [x] Ensure `settings_panel.rs` LOC reduced by ≥40%
- [x] Build + test: PASS
- [ ] Update task outcome on completion

## Acceptance criteria (checklist)
- [x] Build/tests PASS after each phase and at final state
- [x] Unit tests exist for zoom snaps helpers (parse + format + canonicalize)
- [x] No persistence key changes; writes/reads behave identically
- [x] Toasts content/kind/timing preserved
- [x] ARIA/test hooks preserved (ids, roles, data-testid, aria-live)
- [x] `settings_panel.rs` LOC reduced by ≥40%
- [x] Service `.set_debounce` used (safe no-op when not present)

## Detailed contracts

### Shared
- Persistence keys: must remain unchanged; all writes routed to the same keys as current code.
- Toasters: messages and kinds (Info/Error) preserved; durations retained unless otherwise specified in code.
- ARIA/test hooks: ids, roles, aria-live, and data-testid attributes remain identical.

### ThemeSection
- API: none. Side effects: toggle body class to `theme-dark`/`theme-light` on wasm.
- Errors: none expected.

### RenderPolicySection
- API: none. Reads/writes policy code; debounce input clamps to [30, 2000].
- Immediate orchestrator update using service if present; no panic if not present (safe no-op).

### RecentToggleSection
- API: consumes `AppSettingsContext`; emits boolean via provided setter.

### HistoryControlsSection
- API: consumes `AppSettingsContext`; emits `history_k` (usize) and `max_history` (usize).
- Clamp rules: enforce bounds before emitting; toast on adjust.

### RenderSizeSection
- API: reads/writes `DEFAULT_RENDER_PX` value.

### ThetaSection
- API: writes mode key; if custom, persists canonical (min<=max) values.

### ZoomSnapsSection
- API: uses helpers to parse/format; persists canonical string representation.

### ExportSection
- API: reads/writes `EXPORT_*` keys; optional toasts to indicate metadata/DPI not embedded.

### AudioCuesSection
- API: reads/writes enable flag; mirrors existing NotificationBoundary toggles.

## Step-by-step execution (green between steps)
1. Create `src/components/settings/` with `mod.rs` and `helpers.rs`; move helpers and add tests.
2. Extract `ThemeSection` and wire it.
3. Extract `RenderPolicySection` and wire orchestrator service `.set_debounce`.
4. Extract `RecentToggleSection`.
5. Extract `HistoryControlsSection`.
6. Extract `RenderSizeSection`.
7. Extract `ThetaSection`.
8. Extract `ZoomSnapsSection` (helpers already tested).
9. Extract `ExportSection`.
10. Extract `AudioCuesSection`.
11. Trim `SettingsPanel` to orchestrate sections; ensure LOC reduction ≥40%.
12. Run cargo check/test; fix any regressions.

## Risks and mitigations
- Risk: Silent behavior drift (persistence keys). Mitigation: exhaustive grep and code review; unit tests for helpers; manual clicks.
- Risk: ARIA regression. Mitigation: preserve attributes verbatim and add a minimal wasm test hook if needed.
- Risk: Service unavailability outside wasm. Mitigation: `set_debounce` guarded by `Option` (no-op when not present).

## Done definition
- All sections extracted and wired; helpers tested; `settings_panel.rs` reduced by ≥40%; build/tests PASS; docs (this plan) in sync.

## References
- RFC: `docs/YEW_COMPONENT_DESIGN.md`
- Migration: `docs/YEW_MONOLITH_MIGRATION.md`
- Style: `docs/UI_STYLE_GUIDE.md`

## Next steps (after approval)
- Create branch; extract helpers + unit tests; proceed with section components incrementally.
