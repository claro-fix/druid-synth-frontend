# PF Synth Preset Editor — Future Expansions (append-only)

Purpose
- Track potential future features and design expansions in a single, append-only log.
- Keep entries short, scoped, and dated with stable anchors for cross-referencing.

Rules (lightweight governance)
- Append-only: never rewrite or delete prior entries; add a new dated section instead.
- One idea per entry with: Problem → Proposed direction → Notes/Dependencies → Acceptance cues.
- Use stable anchors `FX-YYYYMMDD-<slug>` for deep links from PRs/issues.
- Determinism: avoid terms that imply non-deterministic behavior unless specified.

Index
- [FX-20251114-cvd-modes](#FX-20251114-cvd-modes)
- (add new entries above this comment using the same format)

---

## FX-20251114-cvd-modes — Color-vision and contrast modes
Date: 2025-11-14

Problem
- Some users may have color-vision deficiencies or need higher contrast; our current tokens are optimized for standard dark/light themes.

Proposed direction
- Provide optional overlay classes stacked over base themes to remap accent/status hues and strengthen focus/contrast without refactoring components.
- Modes: `theme-cvd-protan`, `theme-cvd-deutan`, `theme-cvd-tritan`, `theme-monochrome`, `theme-high-contrast`.

Notes / Dependencies
- Token-based: requires all visuals to reference tokens; no inline colors.
- UI toggle (future): dev-only toggle first; persisted preference second (feature-gated).
- Validation: basic contrast checks (≥4.5:1 text, ≥3:1 focus) and a visual sweep with a CVD simulator.

Acceptance cues (for when implemented)
- Focus ring remains ≥ 3px and ≥ 3:1 contrast in high-contrast/monochrome.
- Accent/success/warning/danger are distinguishable without hue-only cues (icons/borders used where relevant).
- No text-on-surface pairing drops below 4.5:1 in high-contrast mode.

---
