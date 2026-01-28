# Applied Animations & Transitions – Status Quo (Jan 2026)

This document summarizes all currently applied CSS animations, transitions, and interactive states in the PF Synth Preset Editor webapp, based on a full review of the source code and styles.

---

## 1. Transitions (Most Common)
- **Where:** Buttons, pills, cards, inputs, grid cells, tabs, navigation pips, color pickers, swatches, strips, layer list, and trace editor.
- **Properties transitioned:**
  - `background`, `color`, `border`, `border-color`, `box-shadow`, `outline`, `transform`
- **Durations:** 80ms–160ms, all with `ease` timing function.
- **Examples:**
  - `.activation-btn`, `.btn`, `.btn-activ`: `transition: background 140ms ease, transform 80ms ease, box-shadow 120ms ease;`
  - `.cell` (activations grid): `transition: background 160ms ease, outline 80ms ease, box-shadow 160ms ease;`
  - `.layer-pill`, `.layer-item`: `transition: border-color 120ms ease, background-color 120ms ease, color 120ms ease, box-shadow 120ms ease;`
  - `.pip-nav .pip`: `transition: background 120ms ease, color 120ms ease;`
  - `.coeff-input--editable`, `.prime-banner`, `.color-strip__swatch`, `.swatch-view__item`, etc.

## 2. Hover, Active, and Focus States
- **:hover:** Changes background or border color for most interactive elements (buttons, pills, cards, swatches, tabs, etc.).
- **:active:** Applies a slight scale transform (e.g., `transform: scale(.98)`) for tactile feedback.
- **:focus-visible / :focus:** Uses custom outlines or box-shadows for accessibility, with theme tokens for color and width.
- **All major interactive elements** have visually distinct and accessible focus states.

## 3. Animations
- **Spinner:**
  - `.spinner { animation: spin 0.8s linear infinite; }`
  - `@keyframes spin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }`
- **No other keyframe-based or large-scale CSS animations** are present.

## 4. Color Pickers, Swatches, and Strips
- **Transitions for:** `transform`, `border-color`, and `background` on hover/focus.
- **Examples:** `.swatch-view__item:hover`, `.color-strip__swatch:hover`, `.picker-plane:focus-visible`, `.picker-hue input[type="range"]:focus-visible`

## 5. Tabs and Navigation
- **Tabs (`.pip-nav .pip`):**
  - `transition: background 120ms ease, color 120ms ease;`
  - Interactive states for hover and focus.

## 6. Layer List and Trace Editor
- **Layer list items, pills, and icon buttons:**
  - Use transitions for border, background, color, and box-shadow.
  - Interactive states for hover, focus, and active.

---

## Summary
- **All interactive feedback is micro and context-specific.**
- **No page-level or large-scale animations** are present; all feedback is subtle and supports usability.
- **Durations and easing** are consistent with modern UX best practices (80–160ms, `ease`).
- **Accessibility:** Focus states are visually distinct and use theme tokens.

This status quo provides a solid, non-distracting foundation for future microinteraction and animation enhancements.
