# Task 61 — Toast & Render Feedback Lifecycle (Macro Group E)
Status: open
Owner: UI/Frontend
Branch: 61-toast-and-render-feedback-lifecycle
Depends on: Render cluster consolidation (Task 57) for status alignment
Next:
- Escape dismissal restore
- Close button alignment
- Auto-dismiss request toast & brief success toast
- Tests for lifecycle

## Purpose
Enhance render feedback clarity and reduce notification noise: restore Escape key dismissal, align toast close button visually to the right, auto-dismiss initial "Render requested" toast upon success, and display a brief (≈600 ms) success toast. Maintains accessibility while improving message ergonomics.

## Scope
- Toast host component behavior adjustments.
- Render lifecycle integration hooking completion event.
- Styling for close button alignment.

## Invariants
- Accessibility: role=status, aria-live=polite, aria-atomic=true retained.
- Determinism: success toast timing fixed (not random; 600 ms constant).

## Contracts
1. Escape Dismissal:
   - Input: user presses Escape while toast visible (and not in an input field context that captures it).
   - Output: active toast removed.
2. Auto-dismiss Initial Toast:
   - Input: render completion event with success status.
   - Output: remove request toast; show success toast; auto-hide after 600 ms.
3. Close Button Alignment:
   - Input: toast render.
   - Output: close button visually right-aligned (flex layout or float replacement).

## Files Expected to Change
- `src/components/toast.rs` (add Escape key handler; tag request toast; implement success auto-dismiss logic).
- `src/render_orchestrator/orchestrator.rs` (invoke success callback after decode completion; differentiate success vs error path).
- New stylesheet: `style/components/toasts.css` (if close button alignment cannot be integrated into existing `buttons.css`; create file explicitly with `.toast`, `.toast--success`, `.toast-close`).
- Tests: new lifecycle test files under `tests/` (`toast_escape_dismiss_wasm.rs`, `toast_success_auto_hide_wasm.rs`).
- CHANGELOG.md (Unreleased entry documenting improved toast lifecycle).

## Style Selectors
Existing: `.toast` (verify presence in current styles—if absent create in `toasts.css`).
New/Updated: `.toast--success` (distinct success accent), `.toast-close` (right alignment using flex container with `margin-left:auto`).

## Detailed Subtasks
1. Inject Escape key listener inside `toast.rs` (check `shortcuts.rs` to avoid collision; stop propagation only when toast focused).
2. Add enum/field to `ToastRequest` for kind `RenderRequest` vs `RenderSuccess`; store current request toast id.
3. On success (orchestrator completion), remove request toast by id and spawn success toast with `duration_ms: Some(600)`.
4. Refactor markup to wrap message + close button with flex; apply `.toast-close { margin-left:auto; }`.
5. Tests validating chain, auto-hide, Escape dismissal.

## Acceptance Criteria
- Pressing Escape dismisses any active toast.
- Render completion removes request toast and shows success toast which auto-hides.
- Close button visually right-aligned.
- Tests PASS; build PASS.

## Tests Plan
Unit:
- `toast_lifecycle_chain.rs` – simulate request->completion transitions.
WASM:
- `toast_escape_dismiss_wasm.rs` – show toast then send Escape; confirm removal.
- `toast_success_auto_hide_wasm.rs` – confirm success toast disappears after ~600 ms (time simulation/fake timer).

## Edge Cases
- Rapid successive renders: only latest success toast visible; previous timers canceled.
- Render failure: request toast replaced with error toast (existing behavior or adjust to suppressed success).

## Risks & Mitigations
- Timer drift: keep 600 ms constant in one place; unit test verifies.

## Rollback
- Restore previous static toast behavior without lifecycle chaining.

## Definition of Done
- Outcome file: `task-outcomes/61-toast-and-render-feedback-lifecycle.md`.
