# 25 — Render Metrics Overlay polish
Status: deferred (see n3-render-metrics-overlay-polish)
Milestone: R1 (observability & clarity)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: IMPLEMENTATION.md → Metrics notes for Hybrid (Task 18); src/components/render_metrics_overlay.rs; src/render_orchestrator.rs; tasks/21-aria-live-and-toasts.md
Depends on: Orchestrator metrics snapshot; StatusAnnouncer (Task 21)

Branch: 25-render-metrics-overlay-polish (superseded by N-series)
Task file: tasks/25-render-metrics-overlay-polish.md
Outcome file (on completion): task-outcomes/25-render-metrics-overlay-polish.md
Superseded by: tasks/n3-render-metrics-overlay-polish.md
Next:
- Normalize overlay data model and visuals
- Add small tests for counters and transitions
- Align a11y with Task 21

## Purpose
Make the render metrics overlay clearer, compact, and accessible while retaining deterministic values useful for debugging Hybrid policy behavior.

## Scope
- In-scope:
  - Visual tidy: compact layout with clear labels for fields in IMPLEMENTATION.md
    - executed, dropped_stale, skipped_hash_match, last_trigger_kind, last_latency_ms
  - Badge coloring: Success/Warning styles when dropped_stale > 0 or latency exceeds thresholds
  - Deterministic thresholds: WARN_LAT_MS=600, SLOW_LAT_MS=1200
  - Poll interval: keep 300 ms; do not add new timers
  - A11y: region role="status" only for updates that matter? No — overlay is visual; announcements handled by Task 21
  - Toggle visibility via small icon button in the canvas toolbar (persist last state in memory only)
  - Developer gating: compile-time feature gate ONLY (no runtime key). Overlay code is not compiled unless Cargo feature `dev_overlay` is enabled. Default features must NOT include `dev_overlay`.
- Out-of-scope:
  - Persisting overlay visibility across sessions
  - Adding new counters; upstream orchestrator changes

## Assumptions & constraints
- Assumption: `metrics_snapshot()` returns a struct with fields listed in IMPLEMENTATION.md
- Constraint: No heavy formatting; numeric formatting is fixed (integers; ms shown as e.g., "123 ms"). Empty or None → show "—" (emdash)
- Constraint: Overlay must not intercept pointer events over the canvas; clicks pass through unless hovering the overlay area
 - Constraint: Z-order: overlay pinned to top-right of canvas region with safe insets; respects prefers-reduced-motion (no animations)
 - Constraint: Shipping safety: release builds MUST fail to compile if `dev_overlay` is enabled (compile-time guard)

## Invariants & contracts
- Determinism: Fixed thresholds and labels; no animation required
- Performance: Read‑only; minimal allocations
- A11y: Provide aria-labels for badges; keyboard reachable toggle button; avoid redundant aria-live usage (Task 21 covers announcements)
 - Internal use clarity: title tooltip “Render metrics (dev)” on hover of the toggle; visually subtle by default

## Deliverables
- Code:
  - `src/components/render_metrics_overlay.rs`: refactor to a small view-model function and tidy view
  - `src/style/components.css`: add `.badge`, `.badge--warn`, `.badge--slow`, compact flex layout
  - Toolbar button to toggle overlay; icon with `aria-pressed`
  - Dev gating: add Cargo feature `dev_overlay` (default off) and guard all overlay code with `#[cfg(feature = "dev_overlay")]`.
    - Add a hard compile-time guard:
      - `#[cfg(all(feature = "dev_overlay", not(debug_assertions)))] compile_error!("dev_overlay must not be enabled for release builds");`
    - Ensure `dev_overlay` is not part of `default` features in `Cargo.toml` and workspace manifests.
- Tests: unit for view-model thresholds; wasm smoke for toggle and labels
- Docs: README (Debugging) and CHANGELOG

## Acceptance (verifier checklist)
- [ ] Overlay shows counters: executed, dropped_stale, skipped_hash_match, last_trigger_kind, last_latency_ms
- [ ] Latency badge colors: normal <600, warn 600–1199, slow ≥1200
- [ ] If dropped_stale > 0, a warning badge is visible
- [ ] Toggle button shows/hides overlay; has `aria-pressed` reflecting state
- [ ] Overlay does not consume pointer events outside its bounds; canvas interactions continue to work
 - [ ] When dev_overlay feature is OFF, overlay UI is not compiled/mounted and no polling occurs
 - [ ] When a metric is unavailable, the overlay shows an em dash (—) and no badge is applied
 - [ ] Tooltip/title conveys “Render metrics (dev)” and counters have aria-labels including the tier
 - [ ] Enabling `--features dev_overlay` with a release build (`--release`) fails compilation with the specified compile_error

## Tasks
- [ ] Extract a `MetricsVm` with fields: executed, dropped_stale, skipped, last_trigger, latency_ms, latency_tier
- [ ] Implement `latency_tier(lat_ms)` returning {Normal, Warn, Slow} using fixed thresholds
- [ ] Render badges with correct classes and aria-labels
- [ ] Add small toggle button in canvas toolbar; keep state in component
- [ ] Update styles for badges and compact layout
 - [ ] Add dev gating (feature flag or runtime key) and ensure no work done when gated off
 - [ ] Add dev gating (Cargo feature only) and ensure no code/work when feature is off; add compile_error guard for release+feature
- [ ] Update README/CHANGELOG
- [ ] Tests as listed

## Tests
- Unit:
  - `latency_tier_thresholds` — exact boundaries 599→Normal, 600→Warn, 1199→Warn, 1200→Slow
- Integration/WASM:
  - `overlay_toggle_button` — toggles visibility; aria-pressed reflects state
  - `badges_present_and_labeled` — expect proper labels for stale and latency tier
  - `dev_gate_off_no_mount` — with feature disabled, overlay elements are absent and no polling occurs
  - `unavailable_metrics_render_dash` — missing fields render as em dash and no badge applied
  - `release_build_with_feature_fails` — compile-check that enabling `--features dev_overlay` under `--release` triggers a compile_error (documented CI step if local test infra lacks compile-fail harness)

## Edge cases
- No renders yet: overlay shows zeros and neutral styling
- Very large counters: formatting remains stable and clipped correctly
 - Small viewport: overlay wraps to two lines and remains clickable; pointer-events: none outside its box
 - Reduced motion: no transitions/animations are applied

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Examples (only when touched): cargo check --examples — PASS/FAIL
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Risk: Visual clutter — Mitigate with compact design and toggle
- Risk: Misleading colors — Keep thresholds documented and adjustable later via constants
 - Risk: Overlay accidentally shipped to end users — Mitigate with compile-time feature gating (default OFF) and a release compile_error guard; add CI check for `cargo build --release --features dev_overlay` failure

## Rollback / roll‑forward
- Rollback: Disable overlay toggle and keep minimal text view
- Roll‑forward: Add per-trigger breakdown and tiny sparkline later

## Docs impact
- README.md — Debugging: metrics overlay
- CHANGELOG.md — Unreleased: “Polish render metrics overlay (badges, thresholds, toggle)”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored
