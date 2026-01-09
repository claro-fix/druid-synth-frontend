# 12 — Render metrics overlay & diagnostics
Status: planned
Milestone: R1 (observability)
Owner: single-agent
Related: PLAN.md → Rendering Pipeline & Metrics; IMPLEMENTATION.md → 12; AGENTS.md → Render orchestration contract
Depends on: 07 orchestrator, 11 header (for metrics), 08 policy

## Purpose
Provide an on‑canvas overlay panel visualizing render performance & trigger dynamics to aid tuning and debugging.

## Scope
- Overlay toggle (button in header or keyboard shortcut `M`).
- Display fields: total_requests, executed, dropped_stale, skipped_hash_match, last_latency_ms, avg_latency_ms (rolling window), last_trigger_kind, debounce_ms, max_wait_ms, in_flight (bool), hash of last render (truncated), policy name.
- Visual: semi‑transparent panel anchored top‑right inside canvas with monospace list.
- Rolling window for average: fixed size (e.g., last 20 latencies) maintained by orchestrator or overlay component.

## Deliverables
- `components/render_metrics_overlay.rs` component.
- Extensions to orchestrator: expose rolling latency window or push latency values to overlay (choose snapshot with vector clone capped at N).
- Keyboard handler for `M` toggle.

## Acceptance
- Overlay toggles on/off deterministically; persists off state only (no need to persist on for next load yet).
- Rolling average updates after each render; trimming at window size.
- Hash changes only when inputs differ; visible to aid redundant skip reasoning.
- No performance regression (overlay updates O(1) per render aside from vector push/pop).

## Tasks
- [ ] Extend orchestrator metrics to include rolling latencies vector (cap 20).
- [ ] Implement overlay component reading snapshot periodically (same poll cadence as header or shared timer).
- [ ] Add keyboard shortcut & header button toggle.
- [ ] Format numbers & units (ms) consistently.
- [ ] Truncate hash to first 8 chars for display.
- [ ] Update IMPLEMENTATION.md with overlay purpose and potential future subscription optimization.

## Tests
- [ ] Integration (wasm): trigger multiple renders; assert rolling average matches manual calculation within tolerance.
- [ ] Integration: toggling overlay does not affect render counts.
- [ ] Unit: latency window trimming logic.

## Edge Cases
- Zero renders yet: overlay shows placeholders (e.g., "—" for latency fields).
- Fast successive renders: ensure average includes all executed latencies.

## Dependencies
- Orchestrator (07) for metrics.
- Policy (08) to show current policy.

## Rollback
- Remove overlay component & orchestrator rolling window extension.

## Notes
- Could consider switching to event subscription later; current poll approach acceptable for R1.

## Docs impact
- README.md: Mention overlay purpose & screenshot (optional later).
- pf_synth_preset_editor_spec.md: Document overlay fields & formula for rolling average.
- CHANGELOG.md: Unreleased: "Added on‑canvas render metrics overlay for performance diagnostics." 
