# 86-ux-animation-cohesion — Apply Cohesive Animation & Microinteraction Styles
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm)
Branch: 86-ux-animation-cohesion
Task file: tasks/86-ux-animation-cohesion.md
Outcome file: task-outcomes/86-ux-animation-cohesion.md
Next:
- Refactor all interactive CSS transitions/animations to use the new timing tokens from UI_TOKENS_CATALOG.md.
- Standardize hover, active, and focus-visible states for all interactive elements per ideal_animations.md.
- Add/adjust microinteraction feedback for grid, trace editor, overlays, and toasts as specified.
- Update docs/ux/applied_animations.md and docs/ux/ideal_animations.md to reflect changes.
- Run full test and manual a11y/keyboard pass.

## Purpose
Unify and modernize all animation and microinteraction feedback in the app, ensuring every interactive element uses the same timing tokens, easing, and state feedback as defined in ideal_animations.md. This will deliver a lifelike, accessible, and professional user experience.

## Scope
- In-scope: All CSS/SCSS under style/, all Yew component markup in src/components/ using interactive states, docs/ux/applied_animations.md, docs/ux/ideal_animations.md.
- Out-of-scope: Backend, persistence, or new features not related to animation/microinteraction.

## Assumptions & constraints
- Assumption: All timing tokens are defined in UI_TOKENS_CATALOG.md and available in design_tokens.css.
- Constraint: No hard-coded durations or easings; only tokens and standard cubic-bezier/ease-in-out.

## Invariants & contracts
- Determinism: No wall-clock/random in animation logic; all feedback is state-driven.
- Accessibility: Focus-visible/focus states must remain visually distinct and keyboard-accessible.
- Performance: No animation may block user input or degrade interaction latency.
- Public API: None.

## Deliverables
- Code: All style/ CSS/SCSS, src/components/ markup using interactive states.
- Docs: Update docs/ux/applied_animations.md and docs/ux/ideal_animations.md to match new implementation.
- Tests: Manual a11y/keyboard pass, cargo test (workspace).

## Acceptance (verifier checklist)
- [ ] All interactive transitions/animations use tokens from UI_TOKENS_CATALOG.md.
- [ ] Hover, active, and focus-visible states match ideal_animations.md for all buttons, pills, cards, grid cells, tabs, overlays, and toasts.
- [ ] No hard-coded durations/easings remain in style/.
- [ ] Animations are subtle, non-distracting, and interruptible.
- [ ] Focus and selection states are visually distinct and accessible.
- [ ] Docs/ux/applied_animations.md and docs/ux/ideal_animations.md updated to reflect new status.
- [ ] `cargo check` and `cargo test` pass with no new warnings.

## Tasks
- [ ] Refactor all transition/animation durations in style/ to use tokens.
- [ ] Standardize interactive states (hover, active, focus-visible) per ideal_animations.md.
- [ ] Add/adjust microinteraction feedback for grid, trace editor, overlays, and toasts.
- [ ] Update docs/ux/applied_animations.md and docs/ux/ideal_animations.md.
- [ ] Run cargo check, cargo test, and manual a11y/keyboard pass.

## Tests
- Unit: N/A (CSS/UX only)
- Integration/WASM: Keyboard navigation, focus/selection, and microinteraction feedback for all interactive elements.
- Manual: Visual and a11y check for all states and transitions.

## Edge cases
- All focusable elements must show a visible focus ring.
- Animations must not interfere with rapid user input or accessibility tools.
- No element should animate on load unless user-initiated.

## Quality gates
- Build: cargo check — PASS
- Tests: cargo test — PASS
- Lint: clippy new warnings? no

## Risks & mitigations
- Risk: Missed hard-coded durations → Mitigate by regex/grep for ms/s/ease/cubic-bezier in style/.
- Risk: Animation degrades a11y → Mitigate by manual keyboard/screen reader pass.

## Rollback / roll-forward
- Rollback: revert style/ and docs changes.
- Roll-forward: follow-up task for any missed components or new animation needs.

## Docs impact
- Update docs/ux/applied_animations.md and docs/ux/ideal_animations.md to match new implementation.
- Note changes in CHANGELOG.md if required.

## Definition of Done
- [ ] Quality gates PASS
- [ ] All interactive feedback unified and tokenized
- [ ] Docs updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow-up task(s)
