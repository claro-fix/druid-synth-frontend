# PF Synth UI Design Specification
## Web‑First Visual Instrument Interface

This document defines **hard rules, guiding principles, and explicit no‑gos** for the PF Synth UI.  
It is intended to be consumed by **design systems, human designers, and designer‑focused LLM agents**.

---

## 1. Product Identity

**PF Synth is a visual instrument, not a configuration panel.**

- Users *perform* visual synthesis.
- Controls behave like instrument controls (knobs, faders, modulation).
- Interaction prioritizes exploration, continuity, and safety.

---

## 2. Primary Interaction Model

### 2.1 Web‑First, MIDI‑Second

**Rules**
- Mouse / pointer interaction is the primary design target.
- Touch interaction should be viable where possible.
- MIDI and hardware mappings are future extensions, not first‑order constraints.

**No‑Gos**
- Do not design controls assuming hardware knobs exist.
- Do not expose MIDI‑specific affordances in the UI at this stage.

---

## 3. Exploration‑Safe Design (Hard Requirement)

### 3.1 Exploration Must Be Safe

**Rules**
- Every control change must be reversible.
- No destructive actions without explicit confirmation.
- Users must feel free to “play” without fear.

**No‑Gos**
- No irreversible state changes from a single click.
- No hidden destructive actions.
- No “apply / cancel” gating for normal synthesis parameters.

---

## 4. Feedback and Rendering Model

### 4.1 Immediate UI Feedback, Debounced Rendering

**System Reality**
- Render engine updates are debounced (~400 ms by default).
- UI state updates immediately.
- Changes are pooled and coalesced.

**Rules**
- UI controls MUST respond instantly to user input.
- Value indicators MUST update immediately.
- Render latency must never feel like UI latency.

**No‑Gos**
- No UI freezing while waiting for render.
- No blocking interactions tied to render completion.
- No visual ambiguity about whether input was accepted.

---

## 5. Continuous Control Over Binary States

### 5.1 Prefer Continuous Transformations

**Rules**
- Prefer sliders, knobs, ranges, blends, weights.
- Conceptual “on/off” features should be modeled as intensity or influence when possible.
- Transitions between states must be smooth.

**No‑Gos**
- No harsh binary toggles unless strictly unavoidable.
- No abrupt visual jumps when parameters change.
- No snapping unless it is clearly intentional and communicated.

---

## 6. Motion and Animation (Restrained and Functional)

### 6.1 Motion Is Communicative, Not Decorative

**Rules**
- Motion must communicate state change or interaction.
- Motion should be subtle, short, and purposeful.
- Acceptable motion:
  - Button press compression
  - Knob rotation tracking pointer
  - Smooth value interpolation
  - Panel expand/collapse easing

**No‑Gos**
- No decorative bounce or flair.
- No long or theatrical animations.
- No motion that delays interaction.

---

## 7. Geometry and Visual Language

### 7.1 Soft, Rounded, Instrument‑Like Geometry

**Rules**
- Controls should feel tactile and approachable.
- Rounded corners and soft edges are preferred.
- Panels should read as modular instrument sections.

**No‑Gos**
- No sharp, enterprise‑style form layouts.
- No spreadsheet‑like UI density.
- No visually hostile or brittle geometry.

---

## 8. Controlled Density and Layout

### 8.1 Power With Breathing Room

**Rules**
- Group related controls clearly.
- Use consistent spacing rhythms.
- Maintain clear hierarchy within panels.

**No‑Gos**
- No overcrowded control clusters.
- No inconsistent control sizing.
- No visual noise competing with synthesis output.

---

## 9. Inputs as Instruments

### 9.1 Expressive Inputs Only

**Rules**
- Numeric inputs should support scrubbing.
- Sliders and knobs should feel continuous.
- Color controls should use visible swatches.
- Dropdowns should be minimal and purposeful.

**No‑Gos**
- No raw HTML form aesthetics.
- No tiny click targets.
- No inputs that feel administrative or static.

---

## 10. Micro‑Interactions (Deferred but Planned)

### 10.1 Leave Space for Delight

**Rules**
- Controls must support hover, active, and focus states.
- Visual affordances must clearly signal interactivity.
- Design must allow future micro‑interaction layering.

**No‑Gos**
- No dependency on micro‑interactions for usability.
- No interaction ambiguity without animation.

---

## 11. UI Scope Discipline

### 11.1 Remove Dead or Redundant UI

**Rules**
- UI must reflect active, functional features only.
- Redundant settings must be consolidated.
- Hidden or unused features must be removed or hidden.

**No‑Gos**
- No legacy UI preserved “just in case.”
- No multiple locations for the same control.
- No non‑functional controls exposed.

---

## 12. Mental Model Enforcement

### 12.1 The UI Must Feel Like an Instrument

**Rules**
- Controls map clearly to visual output.
- Parameter changes feel causal and predictable.
- The system encourages experimentation and flow.

**No‑Gos**
- No abstract configuration metaphors.
- No unclear cause‑and‑effect relationships.
- No interaction patterns borrowed from admin dashboards.

---

## Summary Constraint Statement

> **If a control does not feel like something you would want to touch, turn, drag, or perform with, it does not belong in PF Synth.**

