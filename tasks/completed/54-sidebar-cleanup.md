# Task 54 – Sidebar / Panels Cleanup & Control Consolidation

## Goal
Rationalize the left/easel sidebar and related panels to remove obsolete controls (baseline, counts), eliminate duplicate size/render/download affordances, and centralize configuration + export ergonomics. Improve clarity and determinism of render interactions ahead of Domain Panel & future policy work.

## Background / Problem
Current UI has:
- Two size selectors (`RenderScaleSection` dropdown presets + separate `SizeSelector` button bar/custom input) – confusing duplication.
- Baseline save/reset duplicated (inline logic + hook variant) adding cognitive overhead; baseline snapshot concept is being retired.
- An unused activation mode toggle (Counts/Binary) – counts mode not implemented; binary already implied by activations.
- Multiple render + download buttons (in parameters panel, export panel, possibly legacy components) – fragments user mental model of when a render is triggered vs exported.
- Config (render policy + filename preview) intermixed with Easel panel rather than a neutral information context (Info PIP).

## In-Scope Changes
1. Remove baseline components & logic:
   - Delete Baseline section from `PfSynthParamsPanel` and any baseline hook usage (`baseline_hook.rs`).
   - Remove baseline state handling from `SplitLayout` (snapshot capture/restore, tokens).
   - Delete persistence key usage for baseline snapshot unless needed elsewhere (mark deprecated).
2. Remove Counts/Binary activation mode toggle (delete `activation_mode_toggle.rs` if no references remain).
3. Unify size control:
   - Keep dropdown preset approach (`RenderScaleSection`) and extend it to support a custom numeric input (the current button bar’s custom input logic should be merged here).
   - Delete `SizeSelector` component and its usage.
4. Relocate Config & Name/Render Settings:
   - Move `ConfigPanel` (policy select + filename preview) and label editing out of Easel panels into the `Info` page (PIP) under a new section “Configuration & Naming”.
   - Ensure label editing remains accessible there (or create a small label edit stub in Info page).
5. Centralize export / render / download:
   - Keep a single `ExportPanel` at the top of the left pane in Easel mode containing:
     - Render Now (only visible when policy is Manual).
     - Download button (disabled until a snapshot/object URL exists).
     - Optional status line (size, policy, debounce) consolidated here (migrate logic from `RenderControls` if useful; then remove `RenderControls`).
   - Remove other render or download buttons from `PfSynthParamsPanel`, InteractivePanel, SplitLayout duplicates.
6. Update persistence semantics:
   - Confirm size selection writes only one key (retain existing `DEFAULT_RENDER_PX`).
   - Remove baseline persistence key usage.
7. Documentation update:
   - Update `README.md` and any UX specs referencing baseline, counts, or dual size selectors.
   - Add a brief note in `AGENTS.md` under invariants about single render control + single size control.

## Out-of-Scope
- Domain Panel implementation, policy semantics changes beyond relocating existing selector.
- Adding Counts mode logic (will re-enter later if needed).
- Metadata embedding/dpi modification (unchanged).

## Rationale
- Reduces redundant controls → clearer mental model.
- Eliminates dead/unused features (Counts, baseline) → smaller surface area and fewer persistence paths.
- Improves consistency: one path to change size, one path to trigger manual render, one path to download output.
- Aligns with planned Domain & Policy enhancements by creating a clean baseline structure.

## Acceptance Criteria
- No Baseline controls or persistence references remain; baseline hook removed.
- Activation mode toggle removed; no unused component left.
- Only one size control exists: dropdown preset + custom input integrated in `RenderScaleSection`.
- `SizeSelector` deleted; references removed; tests updated.
- `ConfigPanel` & label editor appear on the Info page instead of Easel sidebar.
- Only one Render button (in ExportPanel) present; only visible in Manual policy.
- Only one Download button; disabled if no object URL or while rendering.
- Status line (size, policy, debounce) displayed in ExportPanel.
- Build passes; tests updated/added: size control custom input validation still covered; removal of baseline tests.
- Docs (README, AGENTS, specs) updated to reflect new layout.

## Risks & Mitigations
- Removing baseline snapshot may affect existing persisted data: treat old key as ignored; optional migration log message.
- Users relying on dual size control muscle memory: Provide a tooltip or hint near size dropdown about custom entry capability.
- Relocating label editor could reduce discoverability: ensure Info PIP is easy to access; consider adding a small hint in Easel panel.

## Implementation Phases
1. Removal phase: baseline components, toggle, secondary size selector, duplicate render/download buttons, legacy `RenderControls`.
2. Consolidation phase: extend `RenderScaleSection` with custom numeric input & validation (port from `SizeSelector`).
3. Relocation phase: move ConfigPanel + LabelEditor to Info page; adjust SplitLayout for new hierarchy.
4. ExportPanel enhancements: add status line logic; ensure props supply size/policy/debounce; prune other buttons.
5. Persistence & cleanup: remove baseline key usage; confirm size writes unchanged; update tests.
6. Docs update and final pass (README, AGENTS, UX specs); add outcome summary.

## Test Plan
- Unit: size normalization (ported logic), status line formatting, policy select persists value.
- Integration (wasm tests if available): Render button visibility toggles with policy; download disabled until render complete.
- Regression: Activations grid unaffected; history strip still functional.

## Next
- [ ] Phase 1: Remove baseline & toggle & duplicate components.
- [ ] Phase 2: Merge size input into scale dropdown component.
- [ ] Phase 3: Relocate config + label editor to Info page.
- [ ] Phase 4: Enhance ExportPanel with status line; remove other render/download.
- [ ] Phase 5: Update docs & add outcomes file.

