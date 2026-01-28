# 85-task-group — Web App Issues and Required Fixes
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm)
Branch: 85-task-group
Task file: tasks/85-task-group.md
Outcome file: task-outcomes/85-task-group.md
Next:
- Implement backend validation for activation values.
- Add retry logic and toast notifications for server errors in the frontend.
- Add controls for `c` parameter and sample point density in the frontend.
- Update tests and documentation.

## Purpose
Address validation issues, error handling, and missing controls in the PF Synth Preset Editor to improve robustness and user experience.

## Scope
- **In-scope**:
  - Backend validation for activation values.
  - Frontend retry behavior and toast notifications.
  - Adding controls for `c` parameter and sample point density.
- **Out-of-scope**:
  - Backend persistence changes.
  - New features unrelated to the listed issues.

## Assumptions & constraints
- **Assumption**: The backend API is internal and trusted, so no authentication is required.
- **Constraint**: Changes must not introduce breaking changes to existing API contracts.

## Invariants & contracts
- **Determinism**: Backend responses must be consistent for the same inputs.
- **Performance budget**: Frontend retries must not exceed one attempt.
- **Error handling**: All invalid inputs must return appropriate 4xx errors.
- **Public API surface**: No changes to public API endpoints.

## Deliverables
- **Code**:
  - Backend: `src/errors.rs`, `src/app_provider.rs`.
  - Frontend: `src/core.rs`, `src/components/toast.rs`, `src/components/split_layout.rs`, `src/components/layer_inspector.rs`.
- **Tests**: Unit and integration tests for backend validation and frontend controls.
- **Docs**: Update README and relevant specs.

## Acceptance (verifier checklist)
- [ ] Backend returns 400 errors for invalid activation sets.
- [ ] Frontend retries once on 500 errors and shows a toast notification on failure.
- [ ] `c` parameter control added to the "Active Layer" panel.
- [ ] Sample point density control added to the "Traces & Shading" panel.
- [ ] All tests pass without new warnings.

## Tasks
- [ ] **Backend: Implement activation value validation rules**
  - **File**: [src/app_provider.rs](src/app_provider.rs#L117).
  - **Details**:
    - Ensure negative integers pass through without error.
    - Reject floating-point activation values with a 400 error using `ApiError::UnsupportedValue`.
    - Reject activation sets that are empty or consist entirely of zeros with a 400 error using `ApiError::InvalidActivationSet`.
    - Map errors to `StatusCode::BAD_REQUEST` in [src/errors.rs](src/errors.rs#L37-L69).

- [ ] **Backend: Graceful handling of invalid activation sets**
  - **File**: [src/errors.rs](src/errors.rs#L37-L69).
  - **Details**:
    - Ensure no 500 errors are emitted for client-input validation failures.
    - Add logging for invalid activation sets to aid debugging.

- [ ] **Frontend: Add retry logic for server errors**
  - **File**: [src/core.rs](src/core.rs#L557).
  - **Details**:
    - Implement retry logic to attempt one retry after a 1-second delay when a 500 error is received.
    - If the retry fails, stop further retries and use the `ToastApi` to display an error notification.
  - **Toast Notifications**:
    - **File**: [src/components/toast.rs](src/components/toast.rs).
    - Use `ToastApi::add` to emit a toast with `ToastKind::Error` and a message indicating the server is unavailable.

- [ ] **Frontend: Add redraw logic for mute/unmute actions**
  - **File**: [src/render_dispatcher.rs](src/render_dispatcher.rs#L18).
  - **Details**:
    - Add a new entry to the `RenderCause` enum for mute/unmute actions.
    - Ensure mute/unmute actions trigger redraws via the existing render-cause–based redraw mechanism.
    - Update [src/components/split_layout.rs](src/components/split_layout.rs#L293) to emit the new `RenderCause`.

- [ ] **Frontend: Add control for `c` parameter in the "Active Layer" panel**
  - **File**: [src/components/split_layout.rs](src/components/split_layout.rs#L537).
  - **Details**:
    - Add an integer numeric input for the `c` parameter with the following constraints:
      - Minimum: 1
      - Maximum: 12
      - Default: 1
    - Place the control in the "Active Layer" panel above pagination and adjacent to the activation grid.

- [ ] **Frontend: Add control for sample point density in the "Traces & Shading" panel**
  - **File**: [src/components/layer_inspector.rs](src/components/layer_inspector.rs#L833).
  - **Details**:
    - Add an integer numeric input for sample point density with the following constraints:
      - Value must be greater than zero.
    - Conditional visibility:
      - Show the input only when the render mode is "Points".
      - Replace the Fill menu with the sample point density input in "Points" mode.
      - Hide the input and restore the Fill menu in "Contour" mode.

- [ ] **Update tests and documentation**
  - **Tests**:
    - Add unit tests for backend validation logic.
    - Add integration tests for frontend retry logic and new controls.
    - Verify edge cases, such as empty activation sets and retry limits.
  - **Docs**:
    - Update README to reflect new controls and validation rules.
    - Document error codes in `src/errors.rs`.

## Tests
- **Unit**:
  - Validate activation values in the backend.
  - Ensure frontend retry logic works as expected.
- **Integration/WASM**:
  - Verify new controls render correctly and trigger appropriate actions.
- **Edge cases**:
  - Backend handles empty and all-zero activation sets gracefully.
  - Frontend does not retry more than once.

## Risks & mitigations
- **Risk**: Backend validation may reject valid inputs → Mitigate by thorough testing.
- **Risk**: Frontend retry logic may cause duplicate requests → Mitigate by limiting retries to one.

## Rollback / roll-forward
- **Rollback**: Revert changes to backend validation and frontend retry logic.
- **Roll-forward**: Address issues in follow-up tasks.

## Docs impact
- Update README to reflect new controls and validation rules.
- Document error codes in `src/errors.rs`.

## Definition of Done
- [ ] Quality gates PASS.
- [ ] Tests added/updated and green.
- [ ] Docs/CHANGELOG updated.
- [ ] Outcome file authored with summary/rationale.
- [ ] Task "Next" cleared or converted to follow-up task(s).