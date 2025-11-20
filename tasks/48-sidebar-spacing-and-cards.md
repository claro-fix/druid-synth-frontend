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
- Min width: 304 px (token-aligned; within 280–320 px guidance). Max width: 48% of shell.
- Keyboard-accessible gutter reflects aria-valuemin/max/now according to clamp.
- Right pane absorbs further squeeze; avoid double scrollbars.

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

### 7) Status and logs clarity
- Status row (render size and debounce): place in a dedicated line with nowrap; muted text; 8 px top/bottom padding.
- Log (postbox) uses monospace; keep 12–16 px padding, minimum height unchanged; do not allow controls to sit inside the log area.

## Implementation notes
- Update `style/splitlayout.css` (or equivalent) to enforce left clamp and gutter ARIA values.
- Add/update a sidebar-specific stylesheet (e.g., `style/sidebar.css`) to hold card/spacing standards without touching unrelated components.
- Prefer adding utility classes (e.g., `.stack-12`, `.row-1fr-auto`, `.nowrap`) if consistent with current codebase conventions.
- Do not hard-code pixels; reference tokens from `style/design_tokens.css`.

## A11y invariants (must remain true)
- Landmarks/roles unchanged; aria-* attributes on grid cells and controls preserved.
- Live regions untouched and deduped.
- Buttons and stepper targets meet ≥ 40 px clickable height where feasible; otherwise ≥ 32 px with clear focus ring.

## Acceptance criteria
- Left pane cannot be resized below 304 px; ARIA valuemin/max/now reflect clamp.
- No visible wrapping of critical labels/buttons in the sidebar at min width (304 px). “Render Now” and “Baseline” never split.
- No nested card borders. Card padding = 16 px; internal gaps = 12 px; inter-card spacing = 24 px.
- Baseline row aligns input and button on one line ≥ 360 px; stacks cleanly below that with proper gaps.
- Grid micro-actions remain on one line and meet minimum hit size; numeric readouts not overlapped or wrapped.
- Status row displays “No render yet — 1400 px • Debounced ≈ 300 ms” (or equivalent) on a single line with truncation if necessary.
- All visuals use tokens; no hard-coded sizes/colors introduced.
 - Baseline panel slated for removal/replacement by new Interactive + Config + Export panel structure (see Task 49). Any current acceptance criteria involving Baseline row considered historical; removal does not violate this task when replaced with standardized panels.

## Risks and mitigations
- Very narrow viewports: enforce clamp to avoid destructive wrapping.
- Long localized labels: ellipsis visual with full accessible name via aria-label/title.
- Regression in layout CSS specificity: scope styles to sidebar container class to avoid leakage.

## Test plan
- Manual: shrink left column to min; verify no wrapping on critical controls.
- WASM tests (follow-up): assert computed styles for `white-space: nowrap` on primary buttons and aria attributes on gutter.
- Visual spot checks in Chromium/Firefox; Safari best-effort.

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
