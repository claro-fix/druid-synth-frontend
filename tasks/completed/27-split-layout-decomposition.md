# Task 27 — SplitLayout decomposition (parent shell)

Status: in-progress
Branch: 27-split-layout-decomposition
Related: docs/YEW_COMPONENT_DESIGN.md (RFC), docs/YEW_MONOLITH_MIGRATION.md (guide), docs/UI_STYLE_GUIDE.md
Target file: `src/components/split_layout.rs` (~1031 LOC)
Depends on: Task 31 — AppProvider & OrchestratorService (for context wiring)

## Motivation
`SplitLayout` mixes shell layout sizing (pane divider), page switching, baseline snapshot save/apply, canvas area wiring, and render orchestrator construction. Size and responsibility breadth increase maintenance risk and hinder testing.

## Goals
- Decompose into focused function components and hooks, keeping behavior and ARIA intact.
- Centralize side effects (baseline persistence, orchestrator) behind hooks.
- Improve testability of shell gutter and pane sizing.

## Non-goals
- Visual redesign; persistence key changes; altering public behaviors.

## Plan (phased; green-between-steps)
1) Helpers/hooks
- Extract `use_render_orchestrator()` hook to encapsulate Rc/Weak setup and metrics install.
- Extract `use_baseline_snapshot()` hook to load/apply/save baseline.

2) Providers & hooks (after Task 31)
- Introduce `AppProvider` composing `SettingsContext` (existing) and `OrchestratorContext` (service + snapshot).
- Use `use_render_orchestrator()` to acquire the service/snapshot in children.

3) Leaf components
- `LayoutPaneDivider` (gutter + drag/resizing, clamps MIN_LEFT_PX..=MAX_LEFT_FRACTION).
- `HeaderHost` (runtime header and callbacks wiring only).
- `LeftPane` (hosts PresetsPanel + SettingsPanel via slots/children).
- `CanvasArea` (wraps PrimaryCanvasRow and image area binding).
- `BaselineControls` (Save baseline button w/ Toast).

4) Orchestration
- Keep `SplitLayout` as a thin orchestrator composing the above; move closures outside html! blocks; maintain ARIA/test hooks.

## Acceptance criteria
- Build/tests PASS after each phase.
- No behavior drift: pane width clamps, page switching, baseline save/apply, orchestrator debounce policy.
- ARIA/test hooks preserved; keyboard contracts unchanged.
- `split_layout.rs` LOC reduced by ≥40%.
- No direct calls to thread_local orchestrator globals; all access via `OrchestratorContext`.

## References
- RFC: `docs/YEW_COMPONENT_DESIGN.md`
- Migration: `docs/YEW_MONOLITH_MIGRATION.md`
- Style: `docs/UI_STYLE_GUIDE.md`

## Next steps
- Extract baseline hook (load/apply/save/restore) and wire into SplitLayout. [DONE]
- Extract pane divider component for drag/keyboard resize and ARIA. [DONE]
- Run cargo check/test; keep behavior unchanged.
 - Run cargo check/test; keep behavior unchanged. [DONE]
- Author outcome and merge when green.
 - Author outcome and merge when green. [OUTCOME AUTHORED]
