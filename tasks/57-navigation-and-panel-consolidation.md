# Task 57 - Navigation & Panel Consolidation (Macro Group A)
Status: open
Owner: UI/Frontend
Branch: 57-navigation-and-panel-consolidation
Depends on: Prior sidebar restructuring (baseline removals complete), Task 53 (CSS token governance) for style consistency.
Next:
- [Done] Branch created
- [Done] Pip nav hover/focus + aria-selected improvements
- [Done] Panel rename to PF Synth Controls
- [Done] Consolidated render/download/status cluster component
- [Done] Legacy render_controls.rs & export_panel.rs removed
- [Done] Cluster visibility + status line tests
- [Done] ThetaWindowSection migration (legacy theta_section deprecated, not yet deleted)
- [Pending] Delete deprecated theta_section after confirmation
- [Pending] Documentation updates (README, CHANGELOG, AGENTS invariants)
- [Pending] Outcome file summarizing changes

## Purpose
Improve clarity and interaction affordances of primary navigation (pip tabs) and consolidate scattered render/download/status controls while relocating theta/domain adjustments into the main composition flow (Easel). Reduces cognitive fragmentation and aligns panel semantics with actual editing tasks.

## Scope
In-scope:
- `.pip-nav` and child pip elements (Gallery/Easel/Info).
- Panel naming changes in Yew components (Interactive panel rename).
- Render + Download button relocation and status line consolidation.
- Migration of theta/domain controls from Settings/Gallery to Easel panel.
Out-of-scope:
- Introduction of new navigation paradigms (no full tab redesign).
- Changes to underlying render orchestration logic.

## Invariants
- Deterministic render behavior remains unchanged (same inputs -> same PNG).
- No new persistence keys beyond existing size/policy keys.
- Existing keyboard shortcuts unaffected (Alt+1..4 region focus, Alt+[ / Alt+] history nav).

## Contracts
1. Pip Navigation:
   - Inputs: user clicks pip element (`Gallery`, `Easel`, `Info`).
   - Outputs: active view switch; focused pip gets `aria-selected="true"`.
   - Errors: None (silent no-op if already active).
   - Success: Hover shows pointer + subtle token background; focus ring visible; screen reader announces selection.
2. Render/Download Cluster:
   - Inputs: Render button click (Manual policy), Download click (when latest object URL exists & not in-flight).
   - Outputs: Trigger orchestrator request / initiate PNG file save.
   - Errors: Disabled state prevents interaction; toast appears on error as existing logic.
   - Success: Status line updates with current size, policy, debounce (e.g. `1400 px • Debounced • 300 ms`).
3. Theta/Domain Migration:
   - Inputs: user edits range sliders/inputs (theta_min, theta_max, domain fields).
   - Outputs: Debounced or immediate render triggers per policy; settings persisted (if feature `persist`).
   - Errors: Validation error shows inline token-styled message; no render triggered.
   - Success: Distinct render when range changes; values accessible via aria labels.

## Files Expected to Change
- `src/components/pip_nav.rs` (add pointer cursor, hover/focus classes, aria-selected; existing selector `.pip-nav`).
- `style/components/tabs-pips.css` (extend with new hover/focus class e.g. `.pip:hover`, `.pip:focus-visible`, optional `.pip--hover` utility; DO NOT create `pip-nav.css`).
- `src/components/interactive_panel.rs` (rename display title only OR perform file rename to `pf_synth_controls_panel.rs` — if file rename chosen, create new file and move code; update module export in `src/components/mod.rs`).
- `src/components/pages/easel.rs` (confirm insertion point for relocated theta/domain controls) OR integrate directly inside renamed panel component.
- `src/components/settings/theta_section.rs` (source of existing theta/domain controls) — logic will be moved; after migration this file may be deleted or converted to a thin re-export; task must state disposition (delete).
- New file: `src/components/render_export_cluster.rs` (consolidated Render/Download/Status cluster component).
- `src/render_orchestrator/orchestrator.rs` (may add callback hook for consolidated cluster if not already exposed; prefer reusing existing public functions).
- `style/components/render-controls.css` (augment with `.status-line` styling; reuse token palette; no new hex codes).
- Update docs: `README.md` (panel naming + theta/domain location), `AGENTS.md` (invariants about single cluster), `CHANGELOG.md` (Unreleased entry).

## Style Selectors (Existing / To Reuse)
- `.pip-nav`, `.pip`, `.pip.pip--active` (existing in `tabs-pips.css`).
- Add: `.pip--focus`, `.pip--hover` (state classes if pseudo-class styling insufficient — optional).
- `.panel-title` (retain for renamed panel heading).
- `.form-section`, `.field-group`, `.field-label` (reuse from existing components; do not invent new wrappers).
- `.btn`, `.btn--primary`, `.btn--disabled` (existing button styles).
- `.status-line` (new cluster inline status container; add to `render-controls.css`).

## Detailed Subtasks
1. Pip Nav Affordances
   - Add pointer cursor: CSS `.pip-nav button { cursor:pointer; }`.
   - Introduce hover/focus styles using tokens: background `var(--pfse-bg-hover)`; focus outline `var(--pfse-focus-ring)`.
   - Add `role="tablist"`; pips get `role="tab"` and `aria-selected`.
   - Tests: WASM – clicking pip switches view; `aria-selected` updated; hover class present.
2. Panel Renaming
   - Rename displayed name "Interactive" -> "PF Synth Controls" (static string constant moved to `constants.rs` or component).
   - Update aria-label attributes (e.g., `aria-label="PF Synth Controls"`).
   - Tests: snapshot or DOM query verifying panel title text changed.
3. Render/Download Cluster Consolidation
   - Create component `RenderExportCluster` (`src/components/render_export_cluster.rs`) with props: `{ in_flight: bool, latest_url: Option<String>, size_px: u32, policy: RenderPolicy, debounce_ms: u32 }`.
   - UI: Render button (only Manual policy), Download button (disabled if `latest_url.is_none()` or `in_flight`), status line.
   - Remove legacy buttons from `render_controls.rs`, `export_panel.rs` if duplicated; ensure no double triggers.
   - Tests: Unit – visibility logic; WASM – policy toggle shows/hides Render; status line updates.
4. Theta/Domain Migration
   - Move logic from `src/components/settings/theta_section.rs` into renamed controls panel under Easel (after Activations/Evolution/Yarn).
   - Introduce helper `validate_theta_range(min: f64, max: f64) -> Result<(), ThetaRangeError>` in `src/validation.rs` (if not present) — pure, deterministic.
   - Edge handling: `min >= max` => show inline `.field-error` message; suppress render trigger.
   - Delete `theta_section.rs` post-migration OR leave stub re-export (decision recorded in outcome).
   - Tests: unit – validation error path; WASM – editing valid range triggers debounced render.
5. Docs & CHANGELOG Update
   - Add Unreleased entries documenting navigation affordances, panel rename, cluster consolidation, and migration.
   - Update `AGENTS.md` invariants: single cluster for render/export/status, theta/domain lives in Easel.

## Acceptance Criteria
- Hover/focus pip interactions visually distinct, accessible.
- Panel title updated everywhere (no stray "Interactive").
- Single Render/Download cluster present; old buttons removed.
- Status line displays correct tokens and updates after size/policy changes.
- Theta/domain controls accessible in Easel; removed from previous location.
- All tests (new + existing) PASS; build PASS.
- CHANGELOG & README updated.

## Tests Plan
Unit:
- `render_export_cluster_visibility.rs`: Manual policy shows Render; others hide it.
- `theta_range_validation.rs`: invalid ranges produce error variant.
Integration (WASM):
- `pip_nav_affordances_wasm.rs` – click navigation + aria-selected.
- `theta_domain_in_easel_wasm.rs` – adjusting values triggers render.
- `render_cluster_status_wasm.rs` – status line updates after size change.

## Edge Cases
- No object URL yet: Download disabled.
- Policy switch while in-flight: Render button hides if not Manual; ensure no panic.
- Theta range collapsed: show validation message and do not trigger render.

## Risks & Mitigations
- Styling regressions: limit changes to pip-specific stylesheet; token-only colors.
- Render cluster duplication: search & remove old buttons to avoid double triggers.

## Rollback
- Revert component renames; re-add old panel & button placements from previous commit.

## Definition of Done
- Acceptance checklist all met.
- Outcome file `task-outcomes/57-navigation-and-panel-consolidation.md` with summary.
- Branch merged via squash with passing CI.
