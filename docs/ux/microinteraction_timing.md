# Microinteraction Timing Strategy for PF Synth Preset Editor

## Overview
This document outlines our design strategy for microinteraction and animation timing, drawing on best practices from leading technology companies (Google, Apple, Microsoft, Meta, Amazon, Netflix) and mapping them to a clear, reusable set of timing categories. These values are now part of our design token system for consistent, natural-feeling UX across the app.

## Rationale
- **Industry research** shows that microinteraction durations between 90–200ms and standard transitions between 200–400ms are widely used for a responsive, non-distracting experience.
- **Categories** are defined to cover the full spectrum of UI feedback, from instant tap highlights to extended onboarding cues.
- **Single optimal values** are chosen for each category, balancing speed and perceptual smoothness.

## Timing Categories and Values
| Label       | Duration | Use Case Example                  |
|-------------|----------|-----------------------------------|
| instant     | 40ms     | Tap/click feedback, highlight     |
| micro       | 100ms    | Quick toggle, ripple, icon pop    |
| swift       | 160ms    | Snappy microinteractions, toggles |
| standard    | 240ms    | Menus, overlays, context changes  |
| deliberate  | 375ms    | Modals, carousels, emphasized UI  |
| extended    | 600ms    | Onboarding, storytelling, banners |

These values are chosen to feel natural and integrated, supporting both rapid feedback and smooth transitions.

## Implementation
The following CSS custom properties (tokens) are added to our catalog for use throughout the app:

```
--pfse-anim-instant: 40ms;
--pfse-anim-micro: 100ms;
--pfse-anim-swift: 160ms;
--pfse-anim-standard: 240ms;
--pfse-anim-deliberate: 375ms;
--pfse-anim-extended: 600ms;
```

These tokens should be referenced in all animation and transition CSS for consistency and easy future adjustment.

## References
- Google Material Design, Apple HIG, Microsoft Fluent, Meta, Amazon, Netflix public guidelines
- Internal discussion and consensus (see project chat Jan 2026)

---

**Authoritative source:** See `style/design_tokens.css` and `docs/UI_TOKENS_CATALOG.md` for the latest values.
