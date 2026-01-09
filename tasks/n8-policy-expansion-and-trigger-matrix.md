```markdown
# N8 — Policy expansion and trigger matrix

Status: planned
Owner: single-agent
Branch: n8-policy-expansion-and-trigger-matrix
Related: tasks/completed/18-hybrid-render-trigger-policy-and-tests.md, src/render_orchestrator.rs, src/components/{split_layout.rs,render_controls.rs}
Depends on: Hybrid baseline implemented (Task 18)

## Purpose
Eliminate ambiguity as new UI actions are added by defining a single source-of-truth mapping between trigger kinds and execution behavior across policies (Auto, Debounced, Manual, Hybrid). Make this mapping observable (metrics) and testable.

## Scope
- Enumerate trigger taxonomy and define matrix:
  - SettingsChanged
  - ViewChanged (zoom/pan/fit)
  - ExplicitUserRequest (Render Now)
  - PreviewSelectionChanged (history/gallery selection)
  - HistoryRestore (restore previous snapshot to Easel)
  - AutoIntervalTick (currently disabled)
  - Other(String)
- Implement mapping centrally in `should_trigger()` and, where needed, in immediate-path routing within `RenderOrchestrator::request()`.
- Add counters in `OrchestratorMetrics` distinguishing execution modes: immediate, debounced-idle, forced-by-max-wait (without breaking existing fields).
- Surface counters in `Render Metrics Overlay` (counts + last trigger kind) — minimal UI tweak.

Out-of-scope:
- Large overlay redesign; keep existing overlay with small additions.

## Proposed mapping (initial)
| Trigger | Auto/Debounced | Manual | Hybrid |
|---|---|---|---|
| SettingsChanged | Debounced | Block | Debounced |
| ViewChanged | Debounced | Block | Debounced (max-wait forces) |
| ExplicitUserRequest | Immediate | Immediate | Immediate |
| PreviewSelectionChanged | Debounced | Block | Debounced |
| HistoryRestore | Immediate | Immediate | Immediate |
| AutoIntervalTick | Disabled | Disabled | Disabled |
| Other(String) | Debounced | Block | Debounced |

## Deliverables
- Code:
  - `src/render_orchestrator.rs`: update `should_trigger()` and extend metrics with mode counters; set `last_trigger_kind` consistently.
  - `src/components/render_metrics_overlay.rs`: small additions to display new counters.
  - Optional: `src/components/split_layout.rs` emits appropriate triggers for selection/restore actions if not already.
- Tests:
  - Unit tests in orchestrator core simulating idle vs continuous interaction to classify counts (immediate/debounced/forced).
  - WASM tests verifying that Manual policy blocks non-explicit triggers and that Hybrid behaves per the matrix.
- Docs:
  - Add a `docs/policy/trigger_matrix.md` with the table and examples.
  - Update README/CHANGELOG.

## Acceptance
- For each trigger under each policy, orchestrator either fires or blocks per table.
- Counters increment correctly for: immediate, debounced-idle, forced-by-max-wait.
- Overlay shows the three counters and `last_trigger_kind`.
- WASM: Manual blocks SettingsChanged/ViewChanged/PreviewSelectionChanged; Explicit still works.

## Files to touch
- `src/render_orchestrator.rs` (should_trigger, request immediate path, metrics struct)
- `src/components/render_metrics_overlay.rs` (UI)
- `tests/policy.rs` and `tests/policy_wasm.rs` (extend)

## Risks & mitigations
- Overfitting to current UI: keep `Other(String)` as covered by Debounced unless explicitly overridden.
- Metrics drift: add unit tests asserting counters sum to `executed` where applicable.

## Next
- [ ] Create branch `n8-policy-expansion-and-trigger-matrix`.
- [ ] Implement counters + mapping; extend unit tests.
- [ ] Minimal overlay change to display counters.
- [ ] Add docs/policy/trigger_matrix.md.
- [ ] Outcome file and close.
```
