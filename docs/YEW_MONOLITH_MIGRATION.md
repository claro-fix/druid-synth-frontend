# Yew Monolith Migration Guide

This guide provides a practical, step‑by‑step playbook for migrating a large Yew component into smaller function components. It complements the RFC in `YEW_COMPONENT_DESIGN.md`.

## Who is this for?

- Teams and agents refactoring legacy Yew UI into composable parts
- Contributors adding features safely without inflating a single mega component

## Prerequisites

- Read `docs/YEW_COMPONENT_DESIGN.md` (RFC) — principles, contracts, and conventions.
- Ensure you can run `cargo check` and `cargo test` locally.

## High‑level phases

1. Baseline
2. Helpers first
3. Leaf components
4. Toolbar & filters
5. Pager
6. Viewport wrapper
7. Cleanup & docs

Follow “green before advance”: after each phase, build and run tests.

## Phase 1 — Baseline

- Capture current behavior (screenshots/notes). List ARIA roles and keyboard shortcuts.
- Run tests and note status (PASS required before moving on).

Deliverables:
- None (no code changes yet).

## Phase 2 — Helpers first

- Identify pure calculations and formatting (e.g., page windows, selection math, class name builders).
- Extract into `helpers.rs` with unit tests.

Checklist:
- [ ] Functions are pure and deterministic
- [ ] Unit tests for happy path + edge cases
- [ ] No allocations on hot paths beyond necessity

## Phase 3 — Leaf components

- Move per‑item markup to a `leaf_component.rs` with `Props` and `Callback`s.
- Parent remains the orchestrator of state and side effects.

Checklist:
- [ ] Props are minimal and derive `Properties, PartialEq`
- [ ] Callbacks carry only the needed data (index/value)
- [ ] ARIA roles and test hooks unchanged
- [ ] Closures hoisted outside `html!` when possible

## Phase 4 — Toolbar & filters

- Extract a `filters_panel.rs` and optional `batch_actions.rs`.
- Blur handlers parse and sanitize input; children only emit.

Checklist:
- [ ] Inputs clamp/parse deterministically; empty => None
- [ ] Parent updates selection based on derived visible subset

## Phase 5 — Pager

- Build `pager.rs` for prev/next and a 1‑based page input.
- Blur clamps to valid bounds; parent performs announcements/throttling.

Checklist:
- [ ] Callbacks do not mutate global state directly
- [ ] Parent owns throttling/timers

## Phase 6 — Viewport wrapper

- Add `viewport.rs` to set `role="grid"` (or relevant semantics), row/col counts, and child container.
- Keep any virtualization diagnostics feature‑gated.

Checklist:
- [ ] ARIA row/col counts correct
- [ ] Rendered items match derived page/window slice

## Phase 7 — Cleanup & docs

- Remove dead imports and legacy inline markup.
- Add concise Rustdoc to new components and update the design docs.

Checklist:
- [ ] All components derive `Properties, PartialEq`
- [ ] Pure helpers covered by unit tests
- [ ] Docs updated; outcome summary added if task‑governed

## Common pitfalls & fixes

- Type inference on attributes: prefer passing `&'static str` or `AttrValue` explicitly to avoid `.into()` ambiguity.
- Over‑prop drilling: If a child needs more than ~6 unrelated fields, group into a small struct or reconsider boundaries.
- Hidden side effects: Avoid timers in children; keep persistence writes in the orchestrator.
- Selection/filters coupling: Shrink selection when the visible subset changes.

## Rollback plan

- Commit each phase separately. If a regression appears, revert the last phase only.
- Keep a task branch mapped 1:1 with a `tasks/*.md` file and summarize outcomes under `task-outcomes/`.

## Review checklist (before merge)

- [ ] Build: PASS
- [ ] Tests: PASS (unit); wasm tests added or scheduled where applicable
- [ ] A11y: roles and live regions intact; keyboard shortcuts verified
- [ ] Determinism: outputs depend only on props/state; no wall‑clock behavior unless documented
- [ ] Docs: RFC + migration guide updated

## Appendix — Suggested file layout

```
src/components/
  parent_orchestrator.rs
  leaf_component.rs
  filters_panel.rs
  pager.rs
  mode_toggle.rs
  batch_actions.rs
  undo_redo_controls.rs
  viewport.rs
  helpers.rs
```
