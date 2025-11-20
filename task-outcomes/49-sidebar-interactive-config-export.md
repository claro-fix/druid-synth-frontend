# Outcome — Task 49: Sidebar Restructure (Interactive / Config / Export)

Date: 2025-11-20
Status: Partial (Scaffolding delivered; functional integration pending)

## Summary
Initial scaffolding for the three-panel sidebar structure has been introduced:

- Added new component modules: `interactive_panel.rs`, `config_panel.rs`, `export_panel.rs` (currently skeletons).
- Updated `src/components/mod.rs` to export these new panel modules.
- Ensured compile passes after resolving duplicate component macro definitions (`InteractivePanel`).

This establishes the foundations for replacing the prior Easel/Gallery left panel composition with explicit, test-identifiable panel components. The code now contains minimal elements that can be mounted in `split_layout.rs` once migrated content is extracted.

## Changes
| File | Change | Purpose |
|------|--------|---------|
| `src/components/interactive_panel.rs` | Added skeleton | Future host for parameters, activations grid, label editor, size selector, zoom controls (feature gated) |
| `src/components/config_panel.rs` | Added skeleton | Future host for render policy selector + filename preview |
| `src/components/export_panel.rs` | Added skeleton | Future host for manual render + download + batch stub |
| `src/components/mod.rs` | Module exports added | Makes new panels available to layout |

## Logging & Determinism
No new logging side-effects yet; functional logic (policy switching, size clamp, filename composition) not migrated—so determinism preserved.

## Pending Work (Next Steps)
1. Integrate panels into `split_layout.rs` (replace Easel match arm contents with new component mounts and remove duplicate Settings panel).
2. Implement real props and internal composition for `InteractivePanel` (mount existing `PfSynthParamsPanel`, `ActivationsGrid`, `LabelEditor`, `SizeSelector`).
3. Implement `compose_filename` helper + live preview inside `ConfigPanel` with `role="status"` and test ID `filename-preview`.
4. Wire `RenderPolicyControl` into `ConfigPanel` and attach mode-switch logging (`pfse:policy:`) and orchestrator queue flush.
5. Flesh out `ExportPanel` with render + download buttons (conditional manual render visibility) and object URL enablement.
6. Add zoom controls behind `zoom_controls` feature in `InteractivePanel` (`data-testid` hooks: `zoom-in`, `zoom-out`, `zoom-reset`, `zoom-fit-toggle`).
7. Remove legacy duplicate `.panel` style if still present; unify chrome.
8. Add unit tests: filename composition, size normalization (already planned), label state machine (existing or to verify), render policy transitions.
9. Add WASM tests for panel presence & behavior (policy mode gating, size clamp logging dedup, manual render suppression).
10. Accessibility: add `aria-live="polite"` region for undo announcements; ensure truncated filename retains full `title` attribute.

## Acceptance Criteria Alignment (Current vs Target)
| Criterion | Current | Target |
|-----------|---------|--------|
| Three distinct panels visible | Skeleton components exist (not mounted) | Mounted & styled with headers |
| Baseline panel removed | Not yet | Remove during layout refactor |
| Label editor behavior | Existing component separate; not mounted in panel | Mounted + undo/commit semantics preserved |
| Size selector clamp >12000 | Exists in `size_selector.rs` | Mounted in Interactive panel | 
| Policy modes (Auto Debounced / Immediate / Manual) | Enum & control exist | Integrated in Config panel + flush logic |
| Filename preview live updates | Not yet | Implement helper + reactive display |
| Zoom controls gating | Not yet | Add behind feature flag |
| Tests (unit + WASM) | Partial (previous units) | Expanded per Task 49 plan |

## Risks & Mitigations
| Risk | Mitigation |
|------|-----------|
| Panel integration may temporarily break keyboard focus order | Introduce sequential `tabindex` or rely on natural DOM order after mounting |
| Orchestrator queue flushing on policy switch could regress debounced behavior | Add explicit unit test simulating pending triggers before mode change |
| Size clamp confusion | Provide tooltip/title + single log per offending value |

## Follow-Up Tasks
- Proceed with full integration (items 1–6 above) before marking Task 49 complete.
- Domain filename tags (Task 51) and pattern editing UI (Task 52) remain deferred; TODO comments will be inserted during implementation.
- Add CHANGELOG & README updates after functional integration.

## Quality Gates (Current)
- Build: PASS (after resolving duplicate macro usage)
- Tests: Not run for new panels (no logic); existing suite previously green.

## Notes
This outcome captures the structural foundation; functional behavior will be layered incrementally to retain stability and ease review.
