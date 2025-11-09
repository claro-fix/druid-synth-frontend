# 09 — Easel Header and Labels (Outcome)

Date: 2025-11-08

Summary
- Added an Easel header with a label field that supports live sanitization preview and Save/Discard actions. Saving updates the preset label and triggers a render according to the current RenderTriggerPolicy.
- Consolidated render gating to a single cloneable callback (`render_trigger_cb`) and wired it to the header so label changes flow through the orchestrator policy.
- Implemented a deterministic `sanitize_label` function and exposed `sanitize_label_public` for tests.
- Added comprehensive unit tests for the sanitization rules.
- Stabilized wasm-only tests by gating them behind `target_arch = "wasm32"` and added a host-native token-file test to keep native test coverage green.

Scope
- Files:
  - `src/components/easel_header.rs` — EaselHeader component, label sanitize logic, and policy-aware Save/Discard.
  - `src/lib.rs` — Refactored trigger wiring to use `render_trigger_cb`; passed into `EaselHeader` props.
  - `tests/sanitize_label_tests.rs` — Unit tests covering sanitize behavior (trim/collapse, control removal, whitelist, substitution, length clamp, all-invalid→Untitled).
  - wasm tests gated: `tests/*.rs` with DOM interaction gated to `wasm32`; added `tests/design_tokens_native.rs` for host-only static token assertions.

Behavior
- Label input shows a sanitized preview; Save commits the sanitized value to the preset label.
- Render is triggered per policy:
  - Manual: only on ExplicitUserRequest
  - Auto/Hybrid: SettingsChanged or ViewChanged will trigger
- Discard restores the original label without rendering.

Sanitization rules
- Trim and collapse whitespace to single spaces.
- Remove control characters.
- Whitelist: A–Z a–z 0–9 space _ - ( ) . + &
- Substitute all other characters with underscore.
- Clamp length to ≤64 characters.
- If result is empty, use "Untitled".

Acceptance (met)
- Label edits persist in Easel state and render per policy when saved.

Tests
- `tests/sanitize_label_tests.rs` validates all listed rules including edge cases.
- wasm-only integration tests gated under `wasm32`; a host-only CSS token test maintains native coverage.

Quality gates
- Build: PASS (cargo check)
- Tests: PASS (cargo test -p pf-synth-preset-editor)

Rationale
- Keeps export filename generation and on-canvas labeling deterministic and safe.
- Single render gate simplifies policy enforcement and prevents moved-value errors in callbacks.

Follow-ups
- Consider extending the Hybrid policy matrix to classify more triggers.
- Add a small help tooltip near the label input that summarizes allowed characters.
