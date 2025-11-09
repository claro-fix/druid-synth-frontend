# 11 — Easel header controls & status
Status: planned
Milestone: R1 (interaction polish)
Owner: single-agent
Related: PLAN.md → UI Shell; IMPLEMENTATION.md → 11
Depends on: 01–04 (UI), 07–09 (orchestrator & view)

## Purpose
Add a compact easel header bar providing quick access to common actions and a small status area for render metrics and hints.

## Scope
- Header layout within SplitLayout canvas pane: left (controls), right (status).
- Controls: Render policy selector (from Task 08), Render Now button, Fit toggle (0), Zoom snap indicators (+/−), Export button stub.
- Status: Last render latency, last trigger kind, executed count, and a transient spinner during in‑flight render.
- Visual: Use component classes (`toolbar`, `btn`, etc.) and tokens.

## Deliverables
- New component `components/easel_header.rs` wired into canvas pane.
- Wiring to orchestrator metrics snapshot (subscriber or polling; choose simple pull every 300ms via gloo timer with cleanup).
- Basic spinner (CSS) during in‑flight renders.

## Acceptance
- Header visible and responsive; buttons wired.
- Status numbers update deterministically after renders; spinner visible only while in‑flight.
- Policy control mirrors settings and persists changes.

## Tasks
- [ ] Create component with controls; wire callbacks.
- [ ] Add metrics polling with cleanup on unmount; avoid memory leaks.
- [ ] Style header using existing CSS utilities.
- [ ] Integrate into SplitLayout with accessible labels and tab order.
- [ ] Update IMPLEMENTATION.md with decisions (poll vs subscribe) and perf note.

## Tests
- [ ] Integration (wasm): simulate a render; assert status shows nonzero latency and executed count increments.
- [ ] Integration: policy change via header persists and affects trigger behavior.
- [ ] Accessibility: tab order reaches controls; buttons have aria-labels.

## Edge Cases
- Rapid renders: status should still reflect the latest values; avoid stale snapshot race by monotonic req id.

## Dependencies
- Orchestrator (07), Policy (08), View (09).

## Rollback
- Remove header component and wiring.

## Notes
- Keep status minimal; detailed overlay will come in Task 12.

## Docs impact
- README.md: Screenshot of header with captions (optional).
- pf_synth_preset_editor_frontend_spec.md: Document control locations and keyboard shortcuts.
- CHANGELOG.md: Unreleased: "Added easel header with render controls and live status." 
