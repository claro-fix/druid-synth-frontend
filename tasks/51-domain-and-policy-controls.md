# Task 51 — Domain mode & render policy controls

Status: Open
Owner: claro-fix; agentic-llm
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

### Implementation checklist (guidance)
- Domain panel component: `src/components/domain_panel.rs` (new) mounted within Config or as separate card in `split_layout.rs`.
- Enum definition: `src/domain_presets.rs` with `pub enum DomainPreset { Full, LowerHalf, UpperHalf, Custom }` and `impl DomainPreset { pub fn to_value(&self) -> (f64,f64) { /* placeholder ranges */ } }` using SD length `sd = 2*(pi^3)`.
  - Full: (-sd/2, sd/2); LowerHalf: (-sd/2, 0); UpperHalf: (0, sd/2); Custom: managed by user inputs.
- Custom inputs: two number fields with test hooks `domain-min-input`, `domain-max-input`; commit on blur/Enter.
- Validation helper: `fn validate_domain(min: f64, max: f64) -> Result<(f64,f64), DomainErr>` — unit tested; logs once per invalid pair with prefix `pfse:domain:`.
- Error styling: apply `.input-error` utility class (red border via `--pfse-danger`) on invalid fields.
- Policy selector integration: on policy change flush pending renders (`orchestrator_service.flush_pending()` or queued debounce reset) before applying new mode.
- Domain tagging in filename: add TODO comment near preview logic; no implementation now.

Test hook IDs:
- Domain panel root: `panel-domain`.
- Preset buttons: `domain-preset-full`, `domain-preset-lower`, `domain-preset-upper`, `domain-preset-custom`.
- Policy selector (from Task 49): reused `policy-mode-select` plus ensure domain triggers render counts align with mode.

Console log rules:
- Prefix domain validation failures with `pfse:domain:`; single log per invalid unchanged pair.

Accessibility:
- Preset buttons have aria-label including theta range (e.g., "Domain Full minus SD/2 to plus SD/2").
- Custom inputs use `aria-invalid` when in error state.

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
 - Flush semantics: switching from Auto Debounced to Manual Only results in zero pending auto renders.
 - Invalid domain entries neither trigger renders nor change committed theta range.
 - Error styling uses token-based color only (no hard-coded hex).

## Test Plan
- WASM: switch to Auto Immediate, change domain — assert render count increments immediately.
- WASM: Manual mode change domain — assert no render until Render clicked.
- Unit: validate domain range parsing function.

### Expanded test plan (added)
Unit:
- `validate_domain` cases: min < max (ok), min == max (Err), min > max (Err), extremely large magnitude values (still accepted if finite), NaN input (Err), Infinity (Err).
- DomainPreset `to_value` correctness for placeholder ranges; ensure symmetry of Full (-sd/2, sd/2) and halves partition without overlap/gap.

WASM:
- Selecting each preset triggers a render in Auto modes; in Manual mode no render until explicit trigger.
- Domain invalid entry logs once (`pfse:domain:`) per unchanged invalid pair (enter invalid, blur again → single log).
- Policy switch flush: start in Auto Debounced, make change (debounced pending), switch to Manual → verify pending aborted (render count does not increment later).
- Auto Immediate vs Auto Debounced latency difference: measure time between input commit and render completion (basic monotonic measurement if harness permits; else count sequencing).
- Filename preview domain tag TODO presence (ensure a TODO comment in code; test may read for placeholder string through DOM comment or omit test if inaccessible).
- Error styling: invalid domain inputs show `.input-error` class and `aria-invalid=true`, revert on correction.

Edge cases:
- Rapid alternating between presets and custom partial entries (only min filled) → no render until both valid; ensure stable state.
- Input cleared; treat as invalid and do not trigger render.

Accessibility:
- Preset buttons aria-label include numeric approximations of ranges (rounded); ensure truncation does not remove clarity.
- Tab order logical: presets → custom inputs → policy selector.

Regression guard:
- Activation grid still only appears in Interactive panel (query ensures not duplicated).

## Risks
- Race conditions between policy mode switch and queued render; mitigate by serial orchestrator updates.
- Edge-case theta ranges (equal values) — reject gracefully.

## Next
- Task 52: Deferred refinements (icons, activation grid redesign, export pattern editing specifics, density mode).
