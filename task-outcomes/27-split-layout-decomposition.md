# Outcome — Task 27: SplitLayout decomposition

Branch: 27-split-layout-decomposition
Status: delivered
Date: 2025-11-18
Owner: claro-fix (agentic execution)

## Summary
We decomposed `SplitLayout` by extracting two focused pieces:
- `use_baseline_api` hook (`src/components/baseline_hook.rs`) encapsulating baseline load/apply/save/restore with toasts and render trigger.
- `PaneDivider` component (`src/components/pane_divider.rs`) encapsulating drag + keyboard resize and ARIA.

`SplitLayout` was refactored to depend on these, removing inlined logic and reducing inline complexity while preserving behavior and accessibility contracts.

## Motivation
SplitLayout had mixed concerns (baseline persistence, gutter interactions, canvas/key handling, orchestrator construction). Extraction improves readability, reuse, and testability without changing behavior.

## Changes
- Added: `src/components/baseline_hook.rs` (custom hook)
- Added: `src/components/pane_divider.rs` (component)
- Updated: `src/components/split_layout.rs` (use hook+component; NodeRef clone fix)
- Updated: `src/components/mod.rs` (exports)
- Updated: `tasks/27-split-layout-decomposition.md` (status and next steps)

## Behavior & A11y
- Baseline behavior unchanged: persisted baseline is applied on mount; Save/Restore exposed via API; restore still triggers SettingsChanged render + toast.
- Divider retains role="separator", aria-orientation, aria-valuemin/max/now, tabindex=0; keyboard arrows/Home/End and Shift-steps unchanged; drag behavior preserved.

## Quality gates
- Build: cargo check — PASS
- Tests: cargo test — PASS
- Lint: no new allows; warnings unchanged (backend has unrelated dead_code warning).

## Risk & Mitigation
- Hook misuse: Ensured `#[hook]` annotation and correct state access.
- NodeRef ownership: Fixed ref cloning to avoid move.

## Follow-ups (optional)
- Wire a Save Baseline control to `baseline_api.save` when parameter panel lands.
- Add small unit tests for PaneDivider keyboard handling and baseline mount-apply.

## Artifacts
- No new assets; code only.
