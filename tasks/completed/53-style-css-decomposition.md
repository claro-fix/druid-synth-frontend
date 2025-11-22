# Task 53 — Style.css Decomposition & Token-First CSS Enforcement
Status: in-progress
Owner: UI/Frontend
Depends on: Task 50 (history strip navigation stable)
Branch: 53-style-css-decomposition
Task file: tasks/53-style-css-decomposition.md
Outcome file (on completion): task-outcomes/53-style-css-decomposition.md
Next:
- Inventory & classify legacy selectors (DONE partial pre-task notes)
- Migrate remaining history strip + overlay/dialog styles into modular files
- Add missing component stylesheets (chips, overlay) and move selectors
- Replace hard-coded hex/sizes with tokens everywhere
- Add guardrail script to prevent reintroduction of `style.css`

## Purpose
Decompose the legacy monolithic `style.css` into modular, single-owner stylesheet files per the Style Guide appendix (tokens/base/utilities/components). Enforce token-first design, eliminate duplicate selectors, and remove unused styles. This increases maintainability, determinism, and accessibility compliance.

## Scope
- In-scope: All selectors currently defined in root `style.css`.
- Out-of-scope: New visual redesigns, theme token changes, component refactors beyond relocating styles.

## Assumptions & constraints
- Assumption: Existing modular CSS under `style/` covers most components (buttons, toolbar, history, canvas, etc.).
- Constraint: No visual regressions; history strip & overlay behavior must remain stable. Accessibility roles/ARIA unaffected.

## Invariants & contracts
- Determinism: CSS variable usage only; no random animations or time-based transitions introduced.
- Performance: No increase in selector specificity depth; avoid `!important`.
- Accessibility: `.sr-only` and focus ring behaviors preserved; contrast targets (≥4.5:1 text, ≥3:1 focus) maintained.
- Public surface: Class names remain unchanged (except if introducing new component file owners).

## Deliverables
- Deleted root `style.css` file (after migration & verification)
- New/updated component files: `style/components/chips.css`, `style/components/overlay.css` (or similar names)
- Updated existing files: cards.css, toolbar.css, buttons.css, history.css, canvas.css, forms.css, a11y.css, spacing.css, typography.css
- Guardrail script (e.g., `scripts/check_legacy_style.sh`) preventing new `style.css` or hard-coded hex values.
- Tests: WASM history strip sizing & active highlight unaffected; optional unit test for CSS variable fallbacks.
- Docs: Update `AGENTS.md` appendix and add README note about legacy removal.

## Acceptance (verifier checklist)
- [ ] No remaining `style.css` in repo
- [ ] All previous selectors mapped to single owners (no duplicates across files)
- [ ] Hard-coded hex colors removed outside token and catalog files
- [ ] History strip styles function identically (size slider, active outline) (data-testid checks pass)
- [ ] Overlay/dialog appear with correct elevation (z-index tokens) and focus styles preserved
- [ ] Spacing utilities align with token rhythm (8/12/16/24/32) only
- [ ] `.sr-only` defined exactly once in `utilities/a11y.css`
- [ ] Guardrail script integrated (CI/local) and passes
- [ ] Build & tests PASS (cargo check/test)

## Tasks
- [ ] Diff `style.css` vs modular CSS; list unmigrated selectors
- [ ] Create `chips.css` & move `.chips`, `.chip` rules (tokenize colors)
- [ ] Create `overlay.css` & move `.overlay`, `.dialog`, `.dialog-titlebar`
- [ ] Move remaining activation state styles to `activations.css` if missing (`.cell--selected`, `.cell--focused` colors tokenized)
- [ ] Migrate history strip sizing (`--pfse-thumb-size`, `.thumb-active`), reconcile with `history.css`
- [ ] Migrate loading pill `.loading-pill` to `canvas.css` or `metrics.css`
- [ ] Normalize headings `.h1`, `.h6` to typography tokens in `utilities/typography.css`
- [ ] Replace raw colors (#000, #66c, #4af, #d33, #999, #ccc) with tokens or add new tokens with rationale
- [ ] Implement guardrail script & document usage in AGENTS.md
- [ ] Remove `style.css` and its `<link>` reference (already absent) & verify no missing styles
- [ ] Add outcome summary file

## Tests
Unit:
- Not applicable (CSS refactor only) — optional script test verifying absence of `style.css` and hex patterns.
WASM:
- History strip: active thumb outline & width at 360 px size
- Overlay: focus trap still functional & visual styles loaded
- Activation grid: selection/focus outline colors from tokens

## Edge cases
- Empty history strip: styles still applied without errors
- Large thumbnail size: horizontal scroll unaffected by refactor
- High-contrast theme overlay stacking unaffected

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Risk: Unintentional selector override changes visual appearance → Mitigate by incremental migration + visual diff.
- Risk: Missed selector causing functional regression (e.g., lost outline) → Mitigate by pre-migration inventory & test hooks verification.

## Rollback / roll-forward
- Rollback: Restore previous `style.css` from commit; re-add `<link>`.
- Roll-forward: Further modularization (e.g., split forms.css into inputs/checkboxes) once stable.

## Docs impact
- Update `AGENTS.md` CSS ownership appendix to reflect removal of monolithic file.
- Add CHANGELOG entry: "Removed legacy style.css; migrated to token-first modular CSS.".

## Definition of Done
- [ ] Quality gates PASS
- [ ] Legacy file removed & selectors migrated
- [ ] Tokens-only color/spacing enforcement verified
- [ ] WASM tests green for affected components
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Guardrail script present and working
