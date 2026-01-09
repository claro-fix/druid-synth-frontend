# Task: render-params-domain-bias-and-theta-ui

Status: Mostly Complete (awaiting optional review)
Owner: agent
Created: 2025-11-19

## Goal
Align frontend PF Synth preset editor render parameter handling with canonical backend example (`render_halves.rs`) to eliminate mismatches causing incorrect (black dot) renders. Implement deterministic UI domain selection and remove temporary debug divergence.

## Scope (Frontend only; read-only for backend/south_north)
- Remove temporary hardcoded `r_bias_px = 1.0` override inside orchestrator logic and replace with a single static constant (value confirmed: 1.0). User must not edit r_bias. Implementation: introduce `pub const R_BIAS_PX: f64 = 1.0;` near other param helpers in `src/core.rs` and reference it in `render_orchestrator/orchestrator.rs` instead of the local inline override (do not add a new component or settings input).
- Change default domain mode initializer in `src/app_provider.rs` from `DomainMode::HalfSdFull` to `DomainMode::FullSdFull` ([-SD, SD]). Existing hashes will shift naturally—no changelog or migration logic.
- Reuse existing theta dropdown in `ThetaSection` (`src/components/settings/theta_section.rs`). It already lists variants: `HalfSdLeft`, `HalfSdFull`, `HalfSdRight`, `FullSdLeft`, `FullSdFull`, `FullSdRight`, `Custom`. No new Yew component abstraction—retain raw `<select>` pattern.
  - Keep variant labels exactly as current; task list here mirrors those names for clarity.
  - Custom min/max inputs already present; no structural changes—only ensure default persistence key matches new default.
- Update help text in scale section (`render_scale_section.rs`) which currently states: "Bias fixed at 0 px" → change to "Bias fixed at 1 px" to reflect canonical static value. No other UI for bias.
- Deterministic r distribution diagnostics (client-side only): add a pure helper `compute_r_stats(v: &[f32], theta_min: f64, theta_max: f64, r_scale_px: f64) -> RStats` (struct with fields: `n_samples`, `nonzero_count`, `min_positive`, `max`, `mean`). Use exactly 13 uniformly spaced samples over [theta_min, theta_max]. Negative radius mapping: if r < 0, use -r (consistent with render path). Logging insertion point: just before hashing/payload dispatch in `RenderOrchestrator::execute()` guarded by a constant `DEBUG_R_STATS: bool` (default false). Output via `crate::log` with a single line: `r-stats n=13 nz=<nonzero_count> min_pos=<..> max=<..> mean=<..>`.
  - No environment variable wiring required initially; keep constant-based guard simple.
  - Avoid allocating large buffers; use a fixed-size array or small Vec.
- Snapshot sanity tests (add in `core.rs` tests module or a new `tests/snapshot_params.rs`): construct params via `build_params_from_v` for each:
  - V = [1.0]
  - V = [0.0, 1.0, 1.0]
  - V = [0.0, 1.0, 0.0, 1.0]
  Assertions:
    - `params.r_bias_px == R_BIAS_PX`
    - Domain window when using `DomainMode::FullSdFull` matches (-SD, SD)
    - Hash changes when theta window artificially narrowed (e.g., [-SD/2, SD/2]) vs full.
  - Avoid rendering or network calls; pure hashing and payload shape only.

## Non-Goals
- No modifications to backend render logic, south_north crate, or PNG encoding.
- No persistence changes beyond natural hash/key shifts.
- No random sampling or performance micro-optimizations yet.

## Implementation Notes
- Introduce `pub const R_BIAS_PX: f64 = 1.0;` in `src/core.rs` next to `SD` constant for discoverability; replace inline `let r_bias_val = 1.0f64` in orchestrator with reference to constant (no state handle for bias).
- Update `AppProvider` domain initializer to `DomainMode::FullSdFull` and confirm settings persistence defaults already use "FullSdFull".
- Do NOT create new components: modify only existing files (`app_provider.rs`, `render_orchestrator/orchestrator.rs`, `render_scale_section.rs`, optionally `core.rs` for the constant).
- R stats helper placed in `src/core.rs` or `src/render_orchestrator/core.rs`; prefer `core.rs` for test visibility. Name: `pub fn compute_r_stats(v: &[f32], theta_min: f64, theta_max: f64, r_scale_px: f64) -> RStats` with `#[derive(Debug, Clone, PartialEq)] pub struct RStats { ... }`.
- Guard logging with `const DEBUG_R_STATS: bool = false;` defined near helper. Future toggle can be a persistence flag; out-of-scope now.
- Hash tests extend existing `tests` in `core.rs` rather than adding new orchestrator tests.

## Validation Checklist
- [x] Orchestrator no longer writes a temporary r_bias override; uses constant.
- [x] Default domain mode is FullSdFull.
- [x] Existing theta dropdown remains unchanged visually and still lists all variants + Custom; selection updates hash & payload.
- [x] Custom mode preserves entered min/max exactly (no clamping).
- [x] R stats helper integrated (placeholder deterministic) guarded by flag.
- [x] Snapshot tests (hash differences, constant bias) pass.
- [x] Build: `cargo check --quiet` passes.
- [x] Tests: `cargo test --quiet` pass (editor crate).

## Risks & Mitigations
- Cache key churn: Acceptable; user expects new renders on domain change.
- Over-logging: Gate stats behind flag.
- UI complexity: Keep dropdown minimal and reuse existing domain enum mapping.

## Next
- Optional: refine `compute_r_stats` to real geometry once path math exposed.
- Optional: expose flag via persistence or debug panel.
- Prepare outcome summary file if task considered done.

