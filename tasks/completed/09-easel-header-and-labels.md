# 09 — Easel header and labels
Status: planned
Milestone: R1 (basic Easel ergonomics)
Owner: single-agent
Related: IMPLEMENTATION.md → 09; PLAN.md → Label & export naming
Depends on: 05 (persistence), 07 (orchestrator), 08 (policy gating)

## Scope & files
Add `EaselHeader` with label editing (Save/Discard) and sanitized preview.

Files:
- src/components/easel_header.rs (new component)
- src/components/mod.rs (export)
- src/lib.rs (mount header in Easel region)

## TODOs
- [ ] Implement component with controlled input and preview.
- [ ] Define `sanitize_label(input: &str) -> String` (trim; collapse spaces; remove control chars; whitelist [A-Za-z0-9 _-().+&]; clamp length 64; fallback "Untitled").
- [ ] Apply sanitization on Save; store to preset.label; trigger render via policy gating RenderTrigger::SettingsChanged (or explicit when Manual policy).
- [ ] Discard resets edit buffer from current preset label; no render.
- [ ] Add preview of sanitized + kebab-case variant (for future filename patterns).
- [ ] Accessibility: input aria-label; preview `aria-live="polite"` (optional if stable).
- [ ] Unit tests for sanitize function edge cases.
- [ ] Integration wasm test placeholder: Save triggers one render; Discard triggers none.
- [ ] Documentation: IMPLEMENTATION.md section 09 anchor added with rules; CHANGELOG Unreleased entry.

## Acceptance
- Label edits persist (after Save) in preset state.
- Sanitization deterministic; empty or invalid yields "Untitled".
- Save triggers exactly one orchestrated render (policy permitting); Discard none.
- Manual policy still allows Save to initiate render via explicit trigger path.

## Tests
- Unit: sanitize (spaces, collapse, control removal, whitelist, length clamp, fallback).
- Integration (wasm placeholder): save vs discard render behavior.

## Edge Cases
- All invalid chars → fallback.
- Excessive length (>200) truncated to 64.
- Rapid edits then discard: no render.
- Manual policy: ensure explicit render emitted.

## Rollback
Remove component and references; preset label falls back to previous behavior.

## Notes
- Filename pattern integration (Task 17) will reuse sanitized + kebab-case preview.
