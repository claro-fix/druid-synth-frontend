# Ideal Animations & Microinteractions – PF Synth Preset Editor

This document defines the ideal, cohesive animation and microinteraction strategy for the application. It covers all major UI components, specifies durations, and prescribes consistent feedback for mouse, keyboard, and focus interactions.

---

## Animation Duration Tokens (Reference)
- `--pfse-anim-instant: 40ms;` – Immediate feedback (tap/click highlight)
- `--pfse-anim-micro: 100ms;` – Quick toggles, ripples, icon pops
- `--pfse-anim-swift: 160ms;` – Snappy microinteractions, selection
- `--pfse-anim-standard: 240ms;` – Menus, overlays, context changes
- `--pfse-anim-deliberate: 375ms;` – Modals, carousels, emphasized UI
- `--pfse-anim-extended: 600ms;` – Onboarding, banners, storytelling

---

## 1. Buttons, Pills, and Controls
- **Hover:**
  - Background and border color transition (`micro`)
- **Active (mousedown):**
  - Scale down slightly (`instant`)
- **Focus-visible:**
  - Show focus ring and subtle shadow (`micro`)
- **Disabled:**
  - Fade to muted color (`standard`)

## 2. Inputs and Value Fields
- **Focus:**
  - Border and shadow highlight (`micro`)
- **Input change:**
  - Subtle background flash (`instant`)
- **Validation error:**
  - Shake or color pulse (`swift`)

## 3. Activations Grid
- **Cell selection:**
  - Selection highlight fade-in (`micro`)
- **Multi-select:**
  - Animate selection border (`micro`)
- **Paging:**
  - Slide or fade grid in/out (`standard`)
- **Undo/redo:**
  - Brief highlight on affected cell (`micro`)

## 4. Trace Editor (Layer Inspector)
- **Tab switch:**
  - Fade or slide active tab (`standard`)
- **Add/duplicate/delete trace:**
  - Animate tab entry/exit (`standard`)
- **Color picker open/close:**
  - Scale and fade (`swift`)
- **Property change:**
  - Subtle highlight or flash (`instant`)

## 5. Menus, Overlays, and Modals
- **Open/close:**
  - Fade and scale (`standard`)
- **Backdrop:**
  - Fade in/out (`deliberate`)

## 6. Toasts and Notifications
- **Appear:**
  - Slide and fade in (`swift`)
- **Dismiss:**
  - Fade out (`micro`)

## 7. Spinners and Loaders
- **Spinner:**
  - Continuous rotation (`0.8s linear infinite`)
- **Progress bar:**
  - Smooth width transition (`standard`)

## 8. Accessibility & Keyboard
- **All focusable elements:**
  - Consistent focus ring and transition (`micro`)
- **ARIA live regions:**
  - Announce changes with minimal delay

---

## General Principles
- **Consistency:** All similar elements use the same timing and easing.
- **Subtlety:** Animations enhance, never distract.
- **Interruptibility:** User input is never blocked by animation.
- **Accessibility:** Focus and state changes are always visually and programmatically clear.

---

This strategy ensures a lifelike, responsive, and accessible experience across the entire application, with all animation durations mapped to design tokens for easy maintenance and theming.
