yes# Task 61 — Toast & Render Feedback Lifecycle (Macro Group E)
Status: open
Owner: UI/Frontend
Branch: 61-toast-and-render-feedback-lifecycle
Depends on: Render cluster consolidation (Task 57) for status alignment
Next:
- Escape dismissal restore (toast host listens for Escape; ignores when typing in inputs)
- Close button alignment (right aligned via flex + utility class)
- Auto-dismiss initial request toast on render success; show brief success toast (600 ms)
- Tests for lifecycle (WASM)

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
- `src/components/toast.rs` — add Escape key handler; extend API with `add_with_id` returning a toast id; update close button class for right alignment.
- `src/components/render_export_cluster.rs` — wire request/success toasts without touching orchestrator: on click, post an Info toast and retain id; on success, dismiss it and show a 600 ms Success toast.
- `style/toast.css` — add `.toast .spacer` and `.toast .toast-close` rules to right-align close button; keep existing variants.
- Tests: new lifecycle test files under `tests/`: `toast_escape_dismiss_wasm.rs`, `toast_success_auto_hide_wasm.rs`.
- `CHANGELOG.md` (Unreleased) — note the improved toast lifecycle.

## Style Selectors
Existing: `.toast` (verify presence in current styles—if absent create in `toasts.css`).
New/Updated: `.toast--success` (distinct success accent), `.toast-close` (right alignment using flex container with `margin-left:auto`).

## Detailed Subtasks (with concrete callouts)

1) `src/components/toast.rs`

- Extend API to allow returning ids when adding a toast (non-breaking).
   - Around ToastApi (near existing struct at ~line 52), add a new field:
      - `pub add_with_id: std::rc::Rc<dyn Fn(ToastRequest) -> u64>,`
   - After the existing `let add = { ... };` closure (~lines 90–130), add a sibling `add_with_id` closure that mirrors `add` but returns `id: u64`:
      - Captures: `toasts`, `next_id`, `cooldown_ref`, `timers_ref`.
      - Performs the same cooldown+dedupe and push, then returns the `id`.
   - Replace API construction (~line 130):
      - From: `let api = ToastApi { add, dismiss: dismiss.clone(), clear };`
      - To:   `let api = ToastApi { add, dismiss: dismiss.clone(), clear, add_with_id: std::rc::Rc::new(add_with_id) };`

- Add Escape key dismissal (ignores when focus is in inputs/textareas/selects or contentEditable).
   - Insert after `let api = ...;` (~line 135):
      - `use_effect_with((), {`
      - On mount: add `keydown` listener on `window` that checks `event.key() == "Escape"` and, if any toasts present, dismisses the last by id.
      - On unmount: remove the listener.
      - `});`

- Align close button to the right using a class.
   - In the toast render mapping (~lines 150–185), change the close button:
      - From: `<button class="btn btn--ghost" aria-label="Dismiss" ...>`
      - To:   `<button class="btn btn--ghost toast-close" aria-label="Dismiss" ...>`

2) `src/components/render_export_cluster.rs`

- Obtain Toast API and keep the id of the request toast.
   - Near the top of `render_export_cluster` body, add:
      - `let toast_api = use_context::<crate::components::toast::ToastApi>().expect("toast api context");`
      - `let request_toast_id = use_state(|| None::<u64>);`

- Wrap Render button to post a request toast and then invoke existing handler.
   - Add a new local handler:
      - `let on_render_click = {`
         - capture `toast_api`, `request_toast_id`, and `props.on_render_now.clone()`
         - `Callback::from(move |e: web_sys::MouseEvent| {`
            - if `(*request_toast_id).is_some()`, optionally dismiss existing (defensive)
            - `let id = (toast_api.add_with_id)(crate::components::toast::ToastRequest { message: "Render requested".into(), action_label: None, on_action: None, kind: Some(crate::components::toast::ToastKind::Info), duration_ms: None });`
            - `request_toast_id.set(Some(id));`
            - `props.on_render_now.emit(e);`
         - `})`
      - `};`
   - In the HTML, update the Render button `onclick` from `props.on_render_now.clone()` to `on_render_click`.

- Detect success and swap toasts.
   - Add an effect that watches `(props.loading, props.last_object_url.clone())`:
      - If `!props.loading && props.last_object_url.is_some()`, then:
         - If `let Some(id) = *request_toast_id`, `toast_api.dismiss.emit(id); request_toast_id.set(None);`
         - Post a success toast: `toast_api.add.emit(ToastRequest { message: "Render complete".into(), kind: Some(ToastKind::Success), duration_ms: Some(600), action_label: None, on_action: None });`

3) `style/toast.css`

- Append alignment utilities after existing rules:
   - `.toast .spacer { flex: 1 1 auto; }`
   - `.toast .toast-close { margin-left: auto; }`

4) Tests

- `tests/toast_escape_dismiss_wasm.rs`
   - Mount: `<PublicSettingsProvider><PublicToastHost><Child/></PublicToastHost></PublicSettingsProvider>`.
   - In Child effect: use `PublicToastApi` to add a toast.
   - Synthesize Escape keydown on `window`; assert no `div.toast` remains.

- `tests/toast_success_auto_hide_wasm.rs`
   - Render `PublicRenderExportCluster` (or the private component via a small test harness) with props state managed by the test component.
   - Click Render to enqueue the request toast; then flip props to `loading=false` and `last_object_url=Some(...)`.
   - Assert request toast disappears; a `.toast.toast--success` appears and disappears after ~600 ms (allow slack, e.g., 800 ms).

## Acceptance Criteria
- Pressing Escape dismisses any active toast.
- Render completion removes request toast and shows success toast which auto-hides.
- Close button visually right-aligned.
- Tests PASS; build PASS.

## Version linkage notes
- This plan targets the current app structure where:
   - Toast host lives at `src/components/toast.rs` and is mounted in `src/lib.rs`.
   - Consolidated render UI is `src/components/render_export_cluster.rs` with props `{ loading, last_object_url, on_render_now }` we can use to infer request/success without modifying the orchestrator.
   - Styles for toasts reside in `style/toast.css`.

## Rollout
- Implement in the listed files only; avoid orchestrator changes unless broader completion callbacks are needed later.
- Run `cargo check` (workspace) and WASM tests.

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
