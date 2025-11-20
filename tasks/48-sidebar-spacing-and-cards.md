# Task 48 — Sidebar spacing and cards polish

Status: Open (Quartet Lead: Layout & Spacing)
Owner: UI/Frontend
Scope: pf-synth-preset-editor (frontend only)
Related docs: docs/UI_LAYOUT_SPEC.md, docs/UI_STYLE_GUIDE.md, docs/a11y/*.md

## Problem statement
The left sidebar (panels: Presets, Render Controls, Settings) becomes cramped when the SplitLayout is narrowed. Buttons and labels wrap (e.g., "Render Now" -> "Rende r"), inline controls collide, and nested borders add noise. Vertical rhythm is inconsistent. This violates the Layout Spec (L2 clamp, A4 spacing, A5 card rules) and hinders readability and keyboard scanning.

## Goals
- Enforce min/max width clamp on the left column to prevent destructive wrapping.
- Normalize inner container/card structure to use a single border per section and consistent spacing.
- Establish a deterministic spacing standard (margins, padding, gaps) for sidebar content.
- Prevent critical labels/buttons from wrapping; use ellipsis where appropriate.
- Preserve A11y roles/ARIA; maintain ≥40 px hit targets.

## Non-goals
- No API or data model changes. No icon introduction beyond existing assets (phase 2 may consider icons).
- No behavior changes to orchestration or persistence.

## Proposed solutions

### 1) SplitLayout left pane clamp (L2)
Clamp semantics refined (no fixed set of intermediate breakpoints; continuous resizing allowed within bounds):
- Min width: 304 px (chosen inside 280–320 guidance band; deterministic constant).
- Max width: 50% of container (fractional; recomputed on resize; never exceeds half viewport width).
- Keyboard-accessible gutter reflects aria-valuemin (304), aria-valuemax (dynamic half viewport), aria-valuenow (current px).
- Right pane absorbs further squeeze; avoid double scrollbars.
Implementation modules: `src/components/split_layout.rs` (resize logic), `style/splitlayout.css` (clamp visualization).

### 2) Card normalization (A5)
- One visual border per card (section). Remove nested card borders inside cards.
- Card chrome:
  - border: 1px solid var(--pfse-border-primary)
  - border-radius: var(--pfse-radius-md)
  - background: var(--pfse-surface-primary)
  - padding: var(--pfse-spacing-4) (16 px)
  - internal gap: var(--pfse-spacing-3) (12 px)
- Card header (H3):
  - font-size: var(--pfse-font-size-h3) (16 px)
  - margin-bottom: var(--pfse-spacing-3) (12 px)

### 3) Sidebar spacing standard (A4)
Define a clear, token-first spacing map for stacked content:
- Section spacing (between cards): var(--pfse-spacing-5) (24 px)
- Stack spacing (between label and control): var(--pfse-spacing-3) (12 px)
- Tight spacing (inside control groups): var(--pfse-spacing-2) (8 px)
- Dense micro spacing (rare; counters/steppers): var(--pfse-spacing-1) (4 px)
- Do not go below 4 px; prefer 8/12/16 rhythm.

Apply to:
- Headings → first control: 12 px
- Control → helper text: 8 px
- Helper text → next control: 12 px

### 4) No-wrap + min-width rules for critical UI
- Buttons with text (e.g., "Render Now", "Baseline"):
  - white-space: nowrap; min-height: var(--pfse-control-height-md) (36 px); min-width: 140 px; flex: 0 0 auto.
- Selects and inputs in horizontal rows use min-width: 120–160 px depending on label length; allow the input to grow, keep buttons fixed.
- Truncate long labels with text-overflow: ellipsis; keep full accessible name.

### 5) Inline rows and two-column layout patterns
- For input+button rows (e.g., Baseline):
  - Use CSS grid: grid-template-columns: 1fr auto; column-gap: var(--pfse-spacing-3) (12 px).
  - On very narrow widths (< 340 px), stack to two rows with the button full-width below; maintain ≥8 px vertical gap; no text wrapping inside the button.

### 6) Micro-actions in compact cells (phase 1 minimal)
- Keep "+"/"−" as a compact stepper next to the numeric readout (nowrap, 8 px gap). Ensure hit area ≥ 32–40 px height.
- Keep "Mute" / "Clear" as short labels (nowrap) arranged horizontally; min-width group 160 px to avoid wrapping; revisit icons in a follow-up task.

### 7) Logs clarity (status row removed)
- No dedicated persistent status row (confirmed). Toasts + optional audio cues handle render notifications.
- Render args log (postbox) remains monospace; keep 12–16 px padding, minimum height unchanged; controls stay outside log area.
Modules: `src/components/render_controls.rs`, `status_strings.rs` (if reused) — ensure no new status strip introduced.

## Implementation notes
Utility class introduction (new work to enable downstream tasks):
- Add or extend `style/utilities/spacing.css` for stack spacing helpers: `.stack-4` `.stack-8` `.stack-12` `.stack-16` `.stack-24` mapping to spacing tokens.
- Add `style/utilities/grid.css` for row patterns: `.row-1fr-auto` (grid template columns `1fr auto` with gap token), `.row-auto-1fr` if needed later.
- Add text helpers in `style/utilities/typography.css`: `.nowrap` (white-space:nowrap), `.truncate` (overflow hidden, ellipsis, min-width logic) — accessible name retained via title/aria-label where needed.
- Add `.btn-critical` composing `.btn` + nowrap enforcement + min-width (140px) using tokens; avoid inline styles.
Module references: `src/components/split_layout.rs` (clamp), `src/components/*_panel.rs` (card spacing), `style/splitlayout.css`, new/updated utility CSS files under `style/utilities/`.
Do not hard-code pixels other than the single authoritative 304 px min clamp constant; all other spacing via tokens.

## A11y invariants (must remain true)
- Landmarks/roles unchanged; aria-* attributes on grid cells and controls preserved.
- Live regions untouched and deduped.
- Buttons and stepper targets meet ≥ 40 px clickable height where feasible; otherwise ≥ 32 px with clear focus ring.

## Acceptance criteria
- Left pane cannot be resized below 304 px; ARIA valuemin/max (dynamic) and valuenow reflect clamp logic.
- No visible wrapping of critical labels/buttons at min width (304 px). “Render Now” (and future critical buttons) never split.
- No nested card borders. Card padding = 16 px; internal gaps = 12 px; inter-card spacing = 24 px.
- Baseline row criteria considered historical; removal acceptable when replaced by Interactive/Config/Export panels (Task 49).
- Grid micro-actions remain on one line; meet ≥32 px height; numeric readouts not overlapped or wrapped.
- All visuals use tokens; no hard-coded colors/sizes except min clamp constant.
- Utility classes (`.stack-*`, `.row-1fr-auto`, `.nowrap`, `.truncate`) present and referenced by panels.

## Risks and mitigations
- Very narrow viewports: enforce clamp to avoid destructive wrapping.
- Long localized labels: ellipsis visual with full accessible name via aria-label/title.
- Regression in layout CSS specificity: scope styles to sidebar container class to avoid leakage.

## Test plan
Manual:
- Resize left pane to <304 attempt: verify clamp stops at 304.
- At 304 px: confirm no wrapping on critical buttons (.btn-critical uses nowrap & ellipsis if overflow).
Automated (WASM follow-up):
- Assert gutter aria-valuemin=304 and valuemax≈(viewport_width/2 rounded) within tolerance.
- Assert `.btn-critical` has computed white-space:nowrap.
- Assert panels use single border (DOM queries for `.panel` count vs nested borders absence).
Visual spot checks: Chromium/Firefox; Safari best-effort (contrast & clamp parity).

### Expanded test plan (added)
Unit tests:
- Clamp constant exposure: a pure helper returning `MIN_LEFT_PX` (304) to assert no accidental drift.
- Width clamp logic: given viewport widths (800, 1200, 3000) compute max-left = floor(vw * 0.5); ensure never < MIN_LEFT_PX; ensure arithmetic stable.

WASM tests:
- Gutter ARIA attributes update after resize attempts: valuemin stays 304; valuemax recomputes on window resize event.
- Critical buttons at min width: query `.btn-critical` and verify `offsetWidth >= 140` and `white-space: nowrap` computed style.
- Ellipsis application: artificially inject a long label (test fixture) and verify visual truncation with accessible full name via `aria-label`.
- No nested borders: enumerate `.panel` descendants for additional `border` styles (ensure count == number of cards only).
- Token usage enforcement heuristic: ensure inline styles absence for hard-coded pixel spacings other than the clamp constant (regex scan of style attributes in panel subtree).

Edge cases:
- Ultra-narrow attempt (<280 px) via keyboard gutter controls: ensure clamp still stops at 304.
- Large viewport > 4000 px: valuemax correct (half viewport); no overflow scrollbars appear.

Accessibility checks:
- Focus ring visibility on gutter when tab-focused.
- Hit target measurement: `.btn-critical` height ≥32 px; stepper micro-actions ≥32 px.

Performance sanity:
- Resize thrash (simulate rapid drag events) does not cause layout jank (optional performance marker measurement later, TODO).

### Implementation strategy (governance compliant)
Contract (Task 48):
- Inputs: viewport width, user resize events (drag/keyboard) on gutter.
- Outputs: clamped left sidebar width (px), updated ARIA attributes; standardized card spacing classes.
- Errors: none (clamps, never panic); invalid resize below min silently clamped.
- Success: Acceptance criteria satisfied; tests green; no wrapping; deterministic spacing.

Files to change/add:
- `src/components/split_layout.rs`: enforce clamp logic (introduce constant `MIN_LEFT_PX: u32 = 304; MAX_LEFT_FRAC: f32 = 0.5;`).
- `style/splitlayout.css`: add styles for clamped state (ensure no double scrollbars) and card chrome normalization if not already present.
- New utility CSS: `style/utilities/spacing.css`, `style/utilities/grid.css`, `style/utilities/typography.css` (stack classes, row patterns, nowrap/truncate).
- Potential panel CSS (if a `.panel` class not standardized) in existing stylesheet or a new `style/components/panel.css`.
- Optional helper module `src/ui_constants.rs` exporting clamp constants for future tasks.
- Tests: WASM tests under `tests_wasm/` (new file `tests_wasm/task48_sidebar.rs`), unit tests under `tests/` for clamp logic.

Tests-first plan:
1. Add unit test for clamp width computation.
2. Add WASM test skeleton verifying ARIA attributes and nowrap at min width (may initially skip actual resize if harness limited, then refine).
3. Implement clamp logic & CSS utilities.
4. Fill remaining WASM tests for panel border normalization.

Risks:
- CSS specificity clashes with existing panel styles (Mitigation: use low-specificity utility classes; avoid `!important`).
- Missing test harness capability for resize events (Mitigation: fallback to programmatic style assertion; note TODO if interactive drag simulation not feasible).

Rollback plan:
- Single commit per logical addition allows revert: if clamp causes regression, revert clamp constant change only.
- Keep previous styles commented (temporary) for quick restore during review (remove before merge).

Follow-up hooks:
- Mark TODO for performance micro-benchmark on resize jank (likely out of scope now).
- Provide constants for domain tasks (49+ reuse MIN_LEFT_PX, MAX_LEFT_FRAC) to avoid duplication.

## Next (if follow-up needed)
Quartet Alignment (Tasks 48–52)
-------------------------------------------------
This task (48) establishes spacing + card rules consumed by:
- Task 49 — Sidebar restructure: Interactive + Config + Export panels; remove Baseline; integrate label undo, size selector (cap 12000 px), zoom_controls gating, filename preview.
- Task 50 — History strip & navigation: thumbnail size slider (32/48/72/128/360), Alt+[ / Alt+] shortcuts, selection highlight.
- Task 51 — Domain & Policy controls: Domain mode panel (presets + custom), render policy modes (Auto Debounced / Auto Immediate / Manual Only) enforcement, activations grid permanence.
- Task 52 — Deferred refinements: icon micro-actions, activation grid visual redesign, export pattern editing clarification, density mode.

Spacing tokens and card chrome defined here are authoritative for 49–52; those tasks must reference this file instead of redefining.

Follow-ups moved:
- Icon micro-actions + density mode → Task 52.
- Ultra-narrow (<320 px) responsive exceptions → Task 52.
