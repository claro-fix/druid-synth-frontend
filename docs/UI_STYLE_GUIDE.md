# PF Synth Preset Editor — UI Style Guide (Design System, Dark‑first)

This is the normative design system for PFSE. It defines the visual “laws” used across the app. Desktop‑only; dark theme is default (light via tokens).

- Audience: designers, engineers, LLM agents
- Scope: tokens, colors, typography, spacing/grid, elevation, states, motion, iconography, accessibility, content rules
- Conformance: MUST (binding) / SHOULD (recommended) / MAY (optional)

## TL;DR (one‑screen summary) (SG-TLDR)
- Use tokens for all colors/spacing/radii/type/shadows. No hard‑coded hex or arbitrary px.
- Dark is default; toggle theme via body class only.
- Text contrast ≥ 4.5:1 (muted ≥ 3:1); focus rings ≥ 3:1.
- States are tokenized and visually distinct; motion is subtle and respects reduced‑motion.
- Accessibility: focus visible, keyboard parity, ARIA roles/regions/live regions; hit targets ≥ 40–44 px.
- Test hooks: kebab‑case, stable; prefer data‑testids over text selectors.

## Table of contents (SG-TOC)
- Part 1 — Foundations (A1–A10)
  - A1 Design Tokens and Theming (SG-A1)
  - A2 Color System and Contrast (SG-A2)
  - A3 Typography Hierarchy (SG-A3)
  - A4 Spacing and Grid (SG-A4)
  - A5 Elevation and Surfaces (SG-A5)
  - A6 States (SG-A6)
  - A7 Motion (SG-A7)
  - A8 Iconography (SG-A8)
  - A9 Accessibility Baseline (SG-A9)
  - A10 Content Rules (SG-A10)
- Part 2 — UI Kit (components) (SG-UIK)
  - Buttons (SG-C1)
  - Text Field (SG-C2)
  - Number Input (SG-C3)
  - Select (SG-C4)
  - Checkbox/Toggle (SG-C5)
  - Toast (SG-C6)
  - Tabs/Pips (SG-C7)
  - Card/Panel (SG-C8)
- Part 3 — Reference (non‑normative) (SG-REF)
  - Token swatches
  - Test hooks naming scheme
  - Browser support & non‑goals
  - Regions: `splitlayout-root`, `splitlayout-gutter`, `workspace-top`, `workspace-bottom`.
  - Panels: `panel-settings`, `panel-creator`, `panel-export`.
# Part 1 — Foundations (normative)

## A1. Design Tokens and Theming (SG-A1)
Contract
- All visuals use tokens from `style/design_tokens.css` (colors, spacing, radii, type, shadows).
- Theme toggles via `.theme-dark` / `.theme-light` on `<body>` only.

Rules
- Do not use inline colors; extend tokens with rationale when needed.

Tokens
- Theme roots: `.theme-dark`, `.theme-light`
- Color/space/radius/type/shadow variables under `--pfse-*`

'- Module-scoped CSS variables:
  - Components may define local, module-scoped CSS variables (for example via CSS Modules or component-scoped styles) to avoid magic numbers being hard-coded in component styles.
  - Naming convention: `--pfse-mod-<component>-<name>` (example: `--pfse-mod-layer-inspector-gap`).
  - Rules: keep these variables confined to the component's stylesheet and document them in a brief header comment in that file. Do not add module-scoped variables to the central token file (`style/design_tokens.css`) unless they are promoted for reuse across multiple components.
  - Acceptance: prefer module-scoped variables for component-only constants; only promote to global tokens when multiple components legitimately share the same semantic value.

Acceptance
- [ ] No hard‑coded colors/sizes
- [ ] Theme toggle maintains contrast targets

Examples
- Do: `background: var(--pfse-surface-primary)`
- Don’t: `background: #0f1113`

## A2. Color System and Contrast (SG-A2)
Contract
- Roles: Surfaces (primary/elevated), Text (high/muted), Borders (primary/weak), Accent, Status (info/success/warn/error).
- Contrast: text ≥ 4.5:1 (muted ≥ 3:1); focus rings ≥ 3:1.

Rules
- Elevated surfaces are reserved for overlays/menus.
- Do not introduce new colors outside tokens.

Tokens
- Surfaces: `--pfse-surface-primary`, `--pfse-surface-elevated`
- Text: `--pfse-text-high`, `--pfse-text-muted`
- Borders: `--pfse-border-primary`, `--pfse-border-weak`
- Accent/Status: `--pfse-accent-primary`, status tokens

Acceptance
- [ ] No hard‑coded hex
- [ ] Text and focus ring contrast targets met

Examples
- Do: use `--pfse-surface-elevated` for dropdown panel
- Don’t: add drop shadow to cards to simulate elevation

## A3. Typography Hierarchy (SG-A3)
Contract
- H1 20–22 px; H2 18 px; H3 16 px; Body 14–15 px (line‑height 1.4–1.5).
- Monospace for logs/metrics.

Rules
- Keep headings concise; avoid all‑caps styling for body.

Tokens
- Type scale variables (size/weight/line‑height)

Acceptance
- [ ] Sizes match scale; monospace applied to logs/metrics

## A4. Spacing and Grid (SG-A4)
Contract
- 8 px rhythm; control heights 32–40 px; intrinsic desktop grid; no breakpoints.

Rules
- Use spacing tokens (8/16/24/32); avoid implicit magic numbers.

Tokens
- Spacing variables and control height tokens

Acceptance
- [ ] 8 px rhythm observed
- [ ] Control heights consistent

## A5. Elevation and Surfaces (SG-A5)
Contract
- Cards: single 1 px border; shadows reserved for overlays.
- Z map: 0/1/2/20/30.

Rules
- One visual border only; avoid nested borders.

Tokens
- Border color tokens; shadow tokens for overlays

Acceptance
- [ ] Cards use border, not shadow
- [ ] Overlays use elevation/shadow tokens

## A6. States (SG-A6)
Contract
- default/hover/active/focus/disabled/error are tokenized and visually distinct.

Rules
- Disabled must not rely on color alone; reduce contrast and disable pointer events.

Tokens
- State color/opacity tokens per component

Acceptance
- [ ] All interactive states visible and distinct

## A7. Motion (SG-A7)
Contract
- Subtle motion only; respect `prefers-reduced-motion`.

Acceptance
- [ ] Animations scale down/off with reduced motion

## A8. Iconography (SG-A8)
Contract
- 16 px grid; consistent stroke/weight; minimal set.

Acceptance
- [ ] Icons align to 16 px grid and look consistent

## A9. Accessibility Baseline (SG-A9)
Contract
- Focus visible; ARIA roles/regions present; keyboard parity; live regions; hit targets ≥ 40–44 px.

Acceptance
- [ ] Focus rings visible
- [ ] Keyboard access for critical flows
- [ ] Live regions present where needed

### A9.1 Accessibility modes (color & contrast) (SG-A9-ACC)
Contract
- Provide optional visual modes for common color-vision deficiencies and contrast needs.

Impairments covered
- Protanopia/Prot-anomaly (red-weak), Deuteranopia/Deuter-anomaly (green-weak), Tritanopia (blue/yellow-weak)
- Monochrome (achromatopsia/gray preference)
- High Contrast (low-vision contrast aid)

Strategy (scaffolding)
- Overlay classes stack with base theme: add one of
  - `theme-cvd-protan`, `theme-cvd-deutan`, `theme-cvd-tritan`
  - `theme-monochrome`, `theme-high-contrast`
- Overlays remap accent/status tokens and/or text/border to non-conflicting hues and higher luminance deltas.

How to enable
- Apply to `<body>`: e.g., `class="theme-dark theme-cvd-deutan"`.

Acceptance
- [ ] Focus ring remains ≥ 3px and ≥ 3:1 contrast in high-contrast/monochrome modes
- [ ] Accent vs danger vs success are distinguishable without relying on hue only (shape/iconography where applicable)
- [ ] No token results in < 4.5:1 text contrast against surfaces in high-contrast mode

## A10. Content Rules (Units & Labels) (SG-A10)
Contract
- Pixels printed as `#### px`; floats ≤ 2 decimals; Greek letters allowed visually with accessible‑name expansions.

Rules
- Labels are persistent; placeholders are hints only.
- Logs/metrics use monospace; align numbers when practical.

Tokens
- Text colors (`--pfse-text-high/muted`), spacing tokens for inline gaps

Acceptance
- [ ] Units formatted correctly (px)
- [ ] Accessible names include Latin expansions
- [ ] Labels not replaced by placeholders

Examples
- Do: “Evolution α (aria‑label: Evolution alpha)”
- Don’t: “1.23456789” (too many decimals)

---

# Part 2 — UI Kit (components) (normative) (SG-UIK)

Each component uses the same mini‑spec. Keep implementations token‑first and deterministic.

## Buttons (SG-C1)
Purpose
- Primary actions; secondary/ghost for less prominent actions.

Tokens
- Surfaces/text/border, accent, state tokens; control height 32–36 px

States
- default/hover/active/focus/disabled/error

Interactions
- Click/Enter/Space; disabled blocks pointer and keyboard

Accessibility
- Accessible name via text/aria‑label

Metrics
- Height 32–36 px; min width 40 px; gaps 8–12 px

Test hooks
- `data-testid="btn-<name>"`

Acceptance
- [ ] States distinct; accessible names present; sizes within bounds

## Text Field (SG-C2)
Purpose
- Free‑form text input with label and helper text.

Tokens
- Text, border, surface, state tokens

States
- default/focus/error/disabled

Interactions
- Typing; focus ring; clear semantics if provided

Accessibility
- Label above; helper text; aria‑describedby for errors

Metrics
- 32–40 px height; 16 px vertical padding inside card

Test hooks
- `data-testid="text-<name>"`

Acceptance
- [ ] Persistent label; error state uses tokens; focus ring visible

## Number Input (SG-C3)
Purpose
- Numeric edits (e.g., evolution/yarn); keyboard step with Shift acceleration.

Tokens
- Same as Text Field

Interactions
- Up/Down adjust; Shift accelerates; clamp externally as needed

Accessibility
- `role="spinbutton"` semantics when applicable

Acceptance
- [ ] Stepper visible on hover/focus; keyboard up/down work

## Select (SG-C4)
Purpose
- Choose from a finite list.

Tokens
- Surface elevated for menu; border; text; focus

Interactions
- Up/Down/Enter/Esc; click outside closes; menu ≥ trigger width

Accessibility
- Focus trap; active descendant semantics

Acceptance
- [ ] Keyboard navigation; menu sizing respected

## Checkbox/Toggle (SG-C5)
Purpose
- Binary on/off.

Tokens
- Control, state, focus ring tokens

Accessibility
- `aria-checked`; label association

Acceptance
- [ ] 16 px box; visible checked/unchecked/focus/disabled

## Toast (SG-C6)
Purpose
- Non‑blocking notifications.

Tokens
- Surface/text/accent by variant

Accessibility
- `role="status"`, `aria-live="polite"`; dedupe within short window

Acceptance
- [ ] Announce politely; auto‑dismiss defaults respected

## Tabs/Pips (SG-C7)
Purpose
- Switch content sections (e.g., Gallery/Easel/Info).

Tokens
- Selected/hover/focus tokens

Interactions
- Left/Right keys; click to select

Accessibility
- `aria-controls`; selected state conveyed

Acceptance
- [ ] Selected state obvious; keyboard works
- [ ] Active tabs use accent border/tint; hover is lighter; focus-visible shows focus ring
- [ ] Ghost/add tabs stay dashed/neutral and never look selected

## Card/Panel (SG-C8)
Purpose
- Group related inputs/content in the left sidebar.

Tokens
- Border (single), surface, spacing

Rules
- 16 px padding; 12–16 px gaps; no nested borders

Acceptance
- [ ] Visual consistency with tokens; no nested borders

---

# Part 3 — Reference (non‑normative) (SG-REF)

## Tokens catalog

Authoritative literal values live in the token store:
- CSS: `style/design_tokens.css`
- Markdown: `docs/UI_TOKENS_CATALOG.md`

Rules
- Use tokens, not raw literals, in application code. Update the token store for changes.
- Ensure contrast targets are met when combining tokens.

## Test hooks naming scheme

- Regions: `splitlayout-root`, `splitlayout-gutter`, `workspace-top`, `workspace-bottom`.
- Controls: kebab-case ids reflecting action (e.g., `render-now`, `toggle-recent`).
- Panels: `panel-settings`, `panel-creator`, `panel-export`.
- Naming rules: kebab-case, stable across refactors; avoid including visual text in test hooks.

## Browser support & non-goals

- Target: desktop, modern evergreen browsers (Chromium, Firefox). Safari is best-effort.
- Non-goals: mobile, tablet, responsive breakpoints, legacy browsers.

## Versioning & change control

- The style guide is versioned via git. Material changes should be noted in a short changelog entry at the top of this file.
- Contributors proposing token or pattern changes should include before/after screenshots and rationale in the PR.


---

## Appendix — CSS ownership & DRY rules (SG-APP-CSS-OWNERSHIP)

Purpose
- Make stylesheet ownership deterministic and prevent cascade fights. This appendix is binding for where selectors live and how utilities are applied.

File ownership (single source of truth)
- `style/base.css` (root/base only)
  - Resets, global element defaults, page/root helpers.
  - MUST NOT contain component classes (e.g., `.panel`, `.toolbar`) or utility shorthands.
- `style/components/*.css` (components only)
  - Owners of component classes: `.panel`, `.toolbar`, `.stack-col`, and other component-specific classes (buttons, cards, inputs, selects, tabs/pips, history, canvas, toast).
- `style/utilities/*.css` (utilities only)
  - Owners of layout utilities: `.row`, `.column` (grid primitives).
  - Owners of spacing utilities: `.gap-*`.
  - Owner of accessibility utility: `.sr-only` (standard visually-hidden pattern; no `!important`).
  - Owners of shared helpers: forms (e.g., `.scale-input`), typography, theme.
- `style/splitlayout.css` (shell/grid contract)
  - Shell grid, gutters, and scroll contracts only.
  - Uses `minmax(0, 1fr)` and `min-height: 0` to enable scrolling of left pane and right regions.

Rules
- Single-owner selectors: each class is defined exactly once across stylesheets.
- No `!important`: avoid specificity escalation; refactor selectors instead.
- Utilities are explicit: spacing comes from `.gap-*` utilities, not hidden inside `.row`/`.column`.
- Overflow contracts: scrolling should be enabled by structure (`minmax(0,1fr)` + `min-height: 0`) rather than ad-hoc `overflow` on arbitrary descendants.
- Tokens first: use `--pfse-*` custom properties for colors, spacing, radii, sizes.

Acceptance checklist
- [ ] No duplicate selector blocks across stylesheets.
- [ ] `.panel`, `.toolbar`, `.stack-col` exist only under `style/components/`.
- [ ] `.sr-only` exists only once under `style/utilities/` (no `!important`).
- [ ] Left sidebar scrolls independently; right top/bottom regions scroll independently (SplitLayout contract).
- [ ] No inline styles are used for persistent layout/spacing.
 - [ ] index.html loads utilities before components via multiple `<link>` tags (no CSS tooling; avoid `@import` in production).

Examples
- Do: add a new utility `.gap-12` (owner: `style/utilities/spacing.css`) and apply it to a `.row` for spacing.
- Don’t: re-declare `.toolbar` in `base.css` to tweak padding.
- Do: ensure scroll via container grid using `minmax(0,1fr)` and apply `min-height: 0` to flex/grid children where needed.
- Don’t: sprinkle `overflow-y: auto` on grandchildren to force scroll.
