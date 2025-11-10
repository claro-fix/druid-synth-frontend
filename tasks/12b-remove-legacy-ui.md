# Task 12b – Remove Legacy UI & Enable New UI Only

## Purpose
Eliminate the legacy (pre-SplitLayout) UI code paths, transitional refresh helper, and feature flag / localStorage gate so the application boots directly into the new SplitLayout shell with runtime header + metrics overlay.

## Current Legacy Elements (to remove or refactor)
- Conditional early return in `src/lib.rs` that mounts the legacy monolithic toolbar + panels when new UI flag is absent (search for early return to `SplitLayout`).
- Transitional comments referencing "legacy" or "new UI not yet driving legacy orchestrator" in:
  - `src/components/split_layout.rs`
  - `src/render_orchestrator.rs` (stale-drop guard comment referencing legacy state)
- Legacy toolbar block and associated handler code in `src/lib.rs` (large sequence of callbacks: size change, theta window radio group, label toggle, activations controls, evolution/yarn sliders, preset CRUD, etc.)
- Transitional helper `make_refresh` in `src/render_orchestrator.rs` (doc comment says it will be removed after full UI wiring).
- Unused or duplicate state variables cloned for legacy triggers: `refresh`, `refresh_len`, `refresh_bias`, `refresh_scale`, etc. (multiple warnings during build).
- Legacy keyboard listener blocks in `src/lib.rs` that are specific to the old layout (help overlay toggles if duplicated in new UI).
- Legacy help overlay component / logic (if not part of the new UI design scope) – confirm before removal.

## Assets / Files Impacted
- `src/lib.rs` – remove legacy render toolbar / input handlers / preset management UI section; keep only bootstrap and provide orchestrator/context suitable for new UI.
- `src/render_orchestrator.rs` – remove `make_refresh` function and any comments referencing legacy path; ensure metrics & orchestrator construction move to a new setup module or remain accessible to new UI.
- `src/components/easel_header.rs` – verify if still needed within new runtime header; keep if reused, otherwise consolidate into `easel_runtime_header.rs`.
- `src/components/easel_runtime_header.rs` – may absorb label editing & preset actions from `easel_header` if consolidation chosen.
- `src/components/render_metrics_overlay.rs` – unchanged (part of new UI).
- CSS (`style/components.css`) – remove styles only used by legacy toolbar blocks (audit class usage first).
- `PLAN.md` – remove the in-doc "Legacy UI Removal Plan" and replace with a pointer to this task and its outcome to avoid duplication.
- `README.md`, `AGENTS.md` – update any references to legacy/toolbar flow or `ui:new` toggle.
- `src/pages/mod.rs` – audit unused exports (GalleryPage/EaselPage/InfoPage) and remove if superseded by `SplitLayout`.
- `src/components/activations_grid.rs` – remove inner test fns that trigger "cannot test inner items" warnings if they are legacy scaffolding.
- Persistence keys – audit and document which remain: `VIEW_STATE`, `ACTIVATIONS_RES`, `ACTIVATIONS_VALUES`, `ACTIVATIONS_MUTED`, `ACTIVATIONS_EDIT`, `pfse:view`. Remove legacy-only keys.

## Functional Requirements Post-Cleanup
- App starts directly in `SplitLayout` without querying or reading any new-ui flag (remove localStorage reads for `ui:new`).
- All render triggers, preset CRUD, view manipulation, and metrics polling are available (or intentionally deferred) via new components only.
- No dead code warnings for legacy variables (`refresh_*`).
- No references to `make_refresh`; orchestrator instantiated once in a context/provider or via new UI initialization path.

## Planned Work Steps
1. Extract orchestrator + state initialization needed by new UI into a dedicated setup function or module (e.g. `app_init.rs`) to replace legacy in-place code in `lib.rs`.
2. Delete the conditional gate (feature flag or localStorage check) and always mount `<SplitLayout />` root.
3. Remove legacy toolbar HTML and all associated callbacks / state clones from `lib.rs`.
4. Remove `make_refresh` from `render_orchestrator.rs`; adjust any imports or callers (verify none remain).
5. Consolidate `easel_header.rs` into `easel_runtime_header.rs` if duplication outweighs modularity (document decision). Otherwise, ensure only new UI uses it.
6. Clean up unused variables (delete rather than underscore-prefix when safe).
7. Run `cargo test` and ensure no new warnings other than unavoidable external ones.
8. Update docs:
   - `AGENTS.md` – remove mention of legacy UI gating and feature flag `localStorage['ui:new']`.
   - `README.md` – showcase new layout screenshot / description, remove legacy usage notes.
9. Add outcome file summarizing legacy removal (`task-outcomes/12b-remove-legacy-ui.md`).

## Validation Checklist
- Build passes (`cargo check --quiet`).
- Tests pass (`cargo test --quiet`).
- Grep for `make_refresh` returns no hits.
- Grep for `ui:new` returns no hits.
- No warnings for unused legacy refresh variables.
- New UI metrics overlay and runtime header operate as before.
- Grep for `legacy|deprecated` returns no actionable code hits (allowed only in historical outcome docs).
- No "cannot test inner items" warnings from `activations_grid.rs`.
- Pages module has no unused exports after cleanup or is removed if obsolete.

## Risks & Mitigations
- Risk: Removing legacy code may accidentally drop functionality not yet ported (preset CRUD, activations edits). Mitigation: confirm each required interaction is reachable in new UI or list follow-up tasks.
- Risk: Orchestrator initialization might rely on legacy state ordering. Mitigation: isolate orchestration setup early and add a small test (or integration harness) to verify metrics snapshot increments on a simulated request.
- Risk: Docs drift. Mitigation: update `AGENTS.md` & `README.md` in same branch; search for "legacy" and "ui:new" before merge.

## Follow-up Tasks (Potential)
- 12c – Introduce context/provider for orchestrator metrics instead of thread-local.
- 12d – Preset CRUD panel refactor into left gallery panel.
- 12e – Activation editing UI modernization (undo/redo history integration).

## Next Steps Before Implementation
- Confirm which preset CRUD actions must be visible in the new layout (add minimal buttons to left panel if absent).
- Decide on consolidation vs keeping `easel_header.rs` separate.
- Inventory which CSS classes are now orphaned.

## Status
Prepared; ready to implement removal steps on feature branch.
