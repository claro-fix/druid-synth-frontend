# Outcome — Task 60: Domain & Range Styling & Validation

## Summary
Implemented theta domain validation and styling inside the PF Synth Controls panel:
- Added `src/validation.rs` with `ValidationError` enum and `validate_theta_domain(min: Option<f32>, max: Option<f32>)` enforcing strict min < max and parse correctness.
- Enhanced `ThetaWindowSection` to:
  - Maintain raw input strings for min/max allowing temporary invalid text.
  - Perform live soft validation on input, hard validation on blur before commit.
  - Suppress render trigger (`SettingsChanged`) when invalid.
  - Display inline error (`.field-error`) and danger border (`.input-invalid`) when invalid.
- Normalization (swap + clamp) still handled by existing `theta::normalize_custom_bounds` producing a period-aligned range within [-SD, SD].
- Renamed panel component file from `interactive_panel.rs` to `pf_synth_controls_panel.rs` and updated module export & references.
- Added CSS classes `.field-error` and `.input-invalid` to global `style.css` using tokenized `var(--danger)` color (no raw hex).
- Updated `README.md` (panel test id table & new Theta Domain Validation section) and `CHANGELOG.md` (Task 60 entry).
- Added unit tests (`tests/theta_domain_validation.rs` + inline module tests) and wasm tests (`tests_wasm/theta_domain_invalid_no_render_wasm.rs`, `tests_wasm/theta_domain_valid_triggers_render_wasm.rs`).

## Rationale
Ensures deterministic gating of render operations on structurally valid theta bounds, improving user feedback and reducing unnecessary render churn from transient invalid states.

## Invariants Preserved
- Render math unchanged; only gating triggers based on validation.
- Persistence semantics intact; only committed on successful validation + normalization.
- No timers added; parent orchestrator remains the source of debounce logic.

## Files Changed / Added
- Added: `src/validation.rs`
- Updated: `src/components/theta_window_section.rs`, `style.css`, `README.md`, `CHANGELOG.md`, `src/components/mod.rs`, `src/components/split_layout.rs`
- Renamed: `interactive_panel.rs` → `pf_synth_controls_panel.rs`
- Added tests: `tests/theta_domain_validation.rs`, `tests_wasm/theta_domain_invalid_no_render_wasm.rs`, `tests_wasm/theta_domain_valid_triggers_render_wasm.rs`

## Acceptance Criteria Met
- Invalid domain shows inline error and suppresses render trigger.
- Valid domain triggers exactly one SettingsChanged render on commit.
- Styling integrated with existing panel tokens; no hex literals.
- Build and all tests pass (`cargo check`, `cargo test`).

## Edge Cases
- Equal min/max treated invalid (error message).
- Non-numeric interim inputs produce ParseError until corrected.
- Rapid invalid edits produce no queued triggers; valid commit only after correction.

## Future Considerations
- Potential enhancement: real-time preview of normalized range before commit.
- Consider exposing effective range via context for downstream consumers.
- Add toast feedback for repeated invalid attempts (optional).

## Verification
Executed `cargo check` and full `cargo test` including wasm tests; all passed with no new warnings.
