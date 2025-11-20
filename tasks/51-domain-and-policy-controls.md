# Task 51 — Domain mode & render policy controls

Status: Open
Owner: UI/Frontend
Depends on: Task 49 (panel restructure), Task 50 (history stable)

## Scope
Add domain customization and finalize render policy logic.

## Requirements
- Domain Panel (new card or inside Config):
  - Presets (e.g., Full, Lower Half, Upper Half, Custom) — placeholder set; actual definitions TBD.
  - Custom theta range inputs: min, max; validation (min < max); commit on blur/Enter.
  - Render trigger behavior: Auto modes trigger immediately (respecting debounce or immediate); Manual mode queues until user clicks Render.
- Render policy logic enforcement:
  - Auto Debounced: existing debounced path.
  - Auto Immediate: bypass debounce for domain/activation/label/size changes.
  - Manual Only: suppress auto; only explicit Render button.
- Activations grid permanence documented (remains Interactive panel; not duplicated).
- Filename preview: optionally include domain tag segment (e.g., label_full.png or label_lower.png); TODO if domain tagging deferred.
- Validation & error messaging: invalid input logs descriptive message; field highlights (token-based) on error.
- Postpone export pattern editing clarifications (document TODO).

## Non-Goals
- Advanced domain math or period palette integration.
- Policy expansion beyond 3 modes.
- Activation grid visual redesign (Task 52).

## Acceptance Criteria
- Domain presets visible; selecting one updates theta range and (if Auto) triggers render.
- Custom range entry commits on blur/Enter; invalid entries prevented (no render) with log and visual hint.
- Policy modes operate as spec; immediate vs debounced vs suppressed verified by test counts.
- Filename preview remains correct; domain tag either present if implemented or documented as TODO.
- Tests: domain preset triggers, custom range validation, policy mode timing differences.

## Test Plan
- WASM: switch to Auto Immediate, change domain — assert render count increments immediately.
- WASM: Manual mode change domain — assert no render until Render clicked.
- Unit: validate domain range parsing function.

## Risks
- Race conditions between policy mode switch and queued render; mitigate by serial orchestrator updates.
- Edge-case theta ranges (equal values) — reject gracefully.

## Next
- Task 52: Deferred refinements (icons, activation grid redesign, export pattern editing specifics, density mode).
