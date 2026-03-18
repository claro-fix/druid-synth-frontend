# PF Synth Preset Editor — UI Layout Spec (Information Architecture)

A normative specification for how the application looks (appearance), how it behaves (interactive features), and which web components it instantiates (composition). Desktop‑only.

- Audience: Designers, engineers, LLM agents
- Scope: Shell layout, interactions, and layout‑level component usage
- Conformance: MUST / SHOULD / MAY
- Orientation: App (what users see/do) first; Implementation (how/where in code) second; Design (why) linked to the Style Guide

## 0. References
- UI Style Guide (Design System): `docs/UI_STYLE_GUIDE.md`
- Tokens: `style/design_tokens.css`
- Shell code: `src/components/split_layout.rs` and related components

---

# Part 1 — Appearance & Shell Layout (What) [normative]

## L1. Shell overview
Contract
- Desktop‑only three‑column shell: [Left] [Gutter] [Right].
- Deterministic visuals; no wall‑clock.
- Right pane has min‑width: 0; no double scrollbars.

Rules
- Left width resizable; gutter visible/focusable; right fills remainder.
- Surfaces/borders from tokens; spacing per Style Guide.

Acceptance
- [ ] No horizontal overflow in right pane
- [ ] No double scrollbars
- [ ] Landmarks present for main regions

Implementation refs
- Grid and gutter logic live in `split_layout.rs`; surfaces in `style/splitlayout.css`.

## L2. SplitLayout columns
Contract
- Left width MUST clamp to [min 280–320 px, max 45–50%].
- Gutter shows col‑resize on hover and focus ring on tab focus.

Rules
- Grid columns update on resize; scroll model: left content scrolls; right regions scroll per area.

Acceptance
- [ ] Clamp enforced
- [ ] Grid updates live
- [ ] Separator focus and cursor behavior correct

## L3. Left panels (appearance)
Contract
- One card per group: PF Synth Parameters, Render Controls, Settings.

Rules
- Card padding 16 px; gaps 12–16 px; internal grid 8 px; no nested borders; labels/regions labeled.

Acceptance
- [ ] No nested borders
- [ ] Cards aligned and labeled

## L4. Right top toolbar (appearance)
Contract
- Groups: Label/Sanitized; Actions; Render/View.

Rules
- Uniform control height; 8–12 px gaps; wrap to two rows if constrained; tooltips/labels on icon buttons.

Acceptance
- [ ] Groups visually distinct
- [ ] Consistent heights
- [ ] Wrap behavior present when constrained

## L5. Canvas row
Contract
- Primary canvas MUST render; optional Recent canvas MUST match framing and spacing when shown.

Acceptance
- [ ] Parity between canvases
- [ ] Descriptive labels on canvases

## L6. History strip
Contract
- K window (or K‑1 when previous is visible in canvas); placement below canvas; own scrolling if needed.

Acceptance
- [ ] Correct K windowing
- [ ] Selection bounded

## L7. Overlays and toasts placement
Contract
- Toast host non‑blocking; overlays elevated; dev overlays do not occlude critical UI.

Acceptance
- [ ] No occlusion of critical controls
- [ ] Toasts announce via aria‑live

---

# Part 2 — Interactive Features (Behavior) [normative]

## I1. Keyboard model & focus routing
Contract
- Zoom snaps (+/−), fit (0/dbl‑click), history (Alt+[ / Alt+]), render now (Ctrl/Cmd+Enter), gutter resize keys.

Acceptance
- [ ] Shortcuts active and documented
- [ ] Anchors focusable; focus ring visible

## I2. Resizable gutter (behavior)
Contract
- Mouse drag + keyboard resize with ARIA values.

Rules
- ArrowLeft/Right ≈12 px; Shift ≈24 px; Home=min; End=max.
- aria‑orientation/valuemin/valuemax/valuenow reflect clamped state.

Acceptance
- [ ] Mouse drag smooth/clamped
- [ ] Keyboard steps and Home/End work
- [ ] ARIA values updated

## I3. Pan/zoom & idle rounding
Contract
- Ctrl+wheel zoom‑at‑cursor; bounds [0.25, 6.0]; snaps with 3% tolerance; idle rounding 250 ms.

Acceptance
- [ ] Bounds enforced
- [ ] Snaps within tolerance
- [ ] Data attributes updated for tests

## I4. Render triggers (UI perspective)
Contract
- Policies: Manual/Debounced/Hybrid; spinner lifecycle; decode‑before‑swap.

Acceptance
- [ ] Manual disables auto
- [ ] Coalescing within debounce window
- [ ] Spinner start/stop correct

## I5. History selection & restore
Contract
- Selection constrained to current K window; restore previous non‑destructively.

Acceptance
- [ ] Selection bounded
- [ ] Restore does not create a new snapshot

## I6. Download/save interactions
Contract
- Download disabled without image; deterministic filename resolution.

Acceptance
- [ ] Disabled respected
- [ ] Filename pattern matches Style Guide

## I7. Overlays & menus behavior
Contract
- Focus trap; Esc closes; returns focus to trigger; placement avoids occlusion.

Acceptance
- [ ] Focus returns to trigger
- [ ] Esc closes

---

# Part 3 — Web Components Used by Layout (Composition) [normative]

## C1. Buttons (toolbar/actions)
Contract
- Use primary/secondary per Style Guide; maintain sizes/states; provide labels/tooltips.

Acceptance
- [ ] States distinct; accessible names present

## C2. Text field (Label)
Contract
- Label above; sanitized subtext muted; no placeholder‑as‑label.

Acceptance
- [ ] Label readable; sanitized unobtrusive

## C3. Select (Policy/Size)
Contract
- Menu ≥ trigger width; keyboard Up/Down/Enter/Esc; focus trap.

Acceptance
- [ ] Keyboard navigation works; menu sizing respected

## C4. Tabs/Pips (PipNav)
Contract
- Selected state obvious; left/right keys; anchors exist.

Acceptance
- [ ] Selected pip clear; keyboard works

## C5. Card/Panel (Left)
Contract
- Single border; padding 16 px; gaps 12–16 px; no nested ornaments.

Acceptance
- [ ] Visual consistency with Style Guide

## C6. Toast/Overlay Hosts
Contract
- role="status", aria‑live="polite" for toasts; overlays elevated at z=20.

Acceptance
- [ ] Announcements appear/dismiss; overlays layered correctly

## C7. Color Picker (OKLCH)
Contract
- Picker MUST present OKLCH-first controls as the primary authoring surface.
- Primary interaction includes: L/C plane, hue slider, harmony mode selector, harmony preview strip, and global swatch memory grid.
- Numeric editing MUST expose L/C/H fields; HEX/RGB are convenience paste paths only (no primary editable field rows).

Rules
- L/C plane maps X to chroma and Y to lightness; hue is controlled independently.
- Harmony selector supports both classic hue harmonies and OKLCH-native harmonies.
- Swatch memory is global (12 slots) and reflects `ColorStripStore` state.
- All controls provide accessible names and keyboard focus states.

Acceptance
- [ ] Data-testids present for OKLCH inputs, harmony selector/strip, and swatch memory controls
- [ ] Swatch apply/store/remove interactions mutate global swatch state
- [ ] Keyboard and focus behavior are visible and deterministic
- [ ] Layout remains readable in narrow and wide sidebar widths

---

# Part 4 — Governance & Testing Hooks [normative]

## G1. Data‑testids map
- Regions: `splitlayout-root`, `splitlayout-gutter`, `workspace-top`, `workspace-bottom`.
- Panels: `panel-settings`, `panel-creator`, `panel-export`.
- Controls: `render-now`, `toggle-recent`.

## G2. PR review checklist (layout)
- Tokens & spacing align with Style Guide
- Landmarks/ARIA present
- Keyboard model active; conflicts resolved
- Resize behavior & bounds verified
- Test hooks stable/used in wasm tests
- Deterministic behaviors confirmed

## G3. Browser support
- Desktop evergreen (Chromium/Firefox); Safari best‑effort. Non‑goals: mobile/responsive/legacy.

