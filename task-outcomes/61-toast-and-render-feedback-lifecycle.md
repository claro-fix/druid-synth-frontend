# Outcome – Task 61: Toast & Render Feedback Lifecycle

Branch: `61-toast-and-render-feedback-lifecycle`
Date: 2025-11-22

## Summary
Implemented lifecycle improvements to rendering feedback to reduce notification noise and clarify progress:
- Added Escape key dismissal for latest toast (ignores when focus is in editable fields).
- Render request / success chaining: "Render requested" toast is replaced by a "Render complete" success toast after a render finishes (no overlap).
- Success toast duration increased to 1400 ms for better visibility.
- Introduced `ToastApi.add_with_id` returning toast id for targeted dismissal and `ToastApi.dismiss_message` for defensive removal by message.
- Right-aligned toast close button via new `.toast-close` class and spacer.
- Ensured only one toast per render cycle (request replaced by success).

## Files Changed
- `src/components/toast.rs`: Added `add_with_id`, `dismiss_message`, Escape key handler, manual `PartialEq` update, close button class.
- `src/components/render_export_cluster.rs`: Wired request toast (tracked id) and success replacement (1400 ms duration, dismiss request by id + message fallback).
- `style/toast.css`: Added spacer and right-aligned close button styling.

## API Additions
`ToastApi` now includes:
- `add_with_id: Rc<dyn Fn(ToastRequest) -> u64>` – adds a toast and returns its id (0 if deduped).
- `dismiss_message: Callback<String>` – dismisses the last toast with the specified message.

## Behavior Changes
- Success toast now persists for 1400 ms (was 600 ms).
- Previous stray persistence of "Render requested" after success removed.
- Escape key can dismiss toasts without interfering with typing contexts.

## Accessibility
- Maintained `role="status"`, `aria-live="polite"`, `aria-atomic="true"` on each toast.
- Close button remains accessible with `aria-label="Dismiss"`.

## Determinism
- Fixed durations: request (no explicit duration) auto-hides per policy; success fixed at 1400 ms. No time-of-day or random components.

## Testing & Verification
- `cargo check` passes for workspace.
- Frontend crate tests pass (`cargo test -p pf-synth-preset-editor`).
- Manual verification: triggering render shows request toast; upon completion it is replaced by success toast that auto-hides after ~1.4 s.

## Edge Cases Considered
- Multiple rapid renders: older request toast dismissed before adding the new one (id tracking + message fallback).
- Deduped request messages: `add_with_id` returns 0, preventing invalid id dismissal.
- Escape press with no toasts: no-op.
- Focus in form elements: Escape does not dismiss toast.

## Follow-ups / Next Steps
- Add WASM tests for Escape dismissal and success auto-hide timing tolerance (~1400 ms slack window) if desired for end-to-end coverage.
- Document new API fields in README or component-level docs if public consumption expands.
- Consider replacing `dismiss_message` with a stronger tag or type-based dismissal if message reuse grows.

## Rationale
Reduces cognitive load from simultaneous toasts and clarifies render completion while keeping interactions accessible and deterministic.
