# 08 — Render trigger policy & user controls
Status: implemented
Milestone: R1 (render reliability + user control)
Owner: single-agent
Related: PLAN.md → Rendering Pipeline; IMPLEMENTATION.md → 08; AGENTS.md → Render orchestration contract
Depends on: 07 (orchestrator), 05 (persistence)

## Purpose
Expose configurable render trigger policies allowing users to tune when automatic renders occur vs explicit manual triggering for performance-sensitive sessions.

## Scope
- Define `RenderTriggerPolicy` enum: `AutoOnChange`, `AutoDebounced`, `Manual`, `Hybrid(ExplicitHeavy, AutoLight)`, (future expansion reserved).
- Persist chosen policy under existing key `render_trigger_policy` (Task 05).
- Provide UI control (dropdown or segmented buttons) in a settings panel enabling selection.
- Adjust orchestrator wiring: determine if triggers from settings/view changes are passed or suppressed depending on policy.
- Provide manual "Render Now" button (wired to explicit trigger) when policy != AutoOnChange.

## Deliverables
- Enum & persistence integration.
- Settings UI component (e.g., `components/render_policy_control.rs`).
- Updated orchestrator call sites to consult policy.
- Visual affordance for policy + manual render button state (disabled/grayed when AutoOnChange).

## Policy Semantics
- AutoOnChange: Every qualifying change calls orchestrator (still debounced from Task 07).
- AutoDebounced: Same as AutoOnChange (alias kept for clarity; may diverge later with dynamic debounce adjustments).  (Simplify initial implementation: it's identical.)
- Manual: No automatic triggers from settings/view changes; only user pressing Render Now triggers.
- Hybrid(ExplicitHeavy, AutoLight): Heavy operations (e.g., preset structural edits) require manual; lightweight view changes auto-trigger. (Document stub + initial classification list; implement minimal mapping.)

## Acceptance
- Policy persists across reload.
- Manual policy yields zero automatic renders from editing until user presses Render Now.
- Hybrid policy: view panning produces renders; changing preset structural data requires manual trigger (document mapping table).
- UI clearly reflects current policy; manual button disabled when not applicable.

## Tasks
- [x] Define enum & string codes; integrate with persistence (auto, debounced, manual, hybrid).
- [x] Implement policy evaluation helper `should_trigger(policy, trigger_kind)` returning bool.
- [x] Add manual render button behavior invoking orchestrator with `RenderTrigger::ExplicitUserRequest` and disable when auto.
- [x] Implement settings UI selection control; updates persistence and re-renders.
- [x] Wire policy evaluation at existing trigger emission points.
- [ ] Update IMPLEMENTATION.md with mapping table heavy vs light triggers for Hybrid (stub present; expand in Task 12).
- [x] Add fallback: unknown persisted value -> default AutoDebounced + log.

## Tests
- [x] Unit: enum code round-trip and fallback.
- [x] Unit: should_trigger matrix for each policy & trigger kind (settings vs view vs explicit).
- [ ] Integration (wasm): set Manual, perform view change + settings change; assert no render executed until manual button click (deferred until metrics overlay in Task 12).
- [ ] Integration: Hybrid classification — ensure view change triggers but structural preset change requires manual (deferred alongside overlay).
- [x] Persistence fallback: inject corrupt/unknown policy string; default applied.

## Edge Cases
- Policy switch while a debounced render pending: pending still executes (document), next triggers follow new policy.
- Hybrid with unclassified trigger kinds: treat as heavy (manual) unless explicitly whitelisted.

## Dependencies
- Orchestrator (07) for actual render calls.
- Persistence (05) for storing policy.

## Rollback
- Remove enum, UI control, restore unconditional triggers.

## Notes
- Keep Hybrid minimal—just enough classification to validate concept; list triggers explicitly in docs.

## Docs impact
- README.md: Add short description of render trigger policies with examples.
- pf_synth_preset_editor_spec.md: Detailed mapping table for Hybrid; lifecycle notes when switching policies.
- AGENTS.md: Extend render orchestration contract referencing policy gating.
- CHANGELOG.md: Unreleased: "Added user-configurable render trigger policy (auto/manual/hybrid)." 
