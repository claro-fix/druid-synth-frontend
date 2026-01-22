# 78-dead-ui-removal — Remove Deprecated UI Surfaces
Status: planned
Milestone: R0
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Branch: 78-dead-ui-removal
Task file: tasks/78-dead-ui-removal.md
Outcome file: task-outcomes/78-dead-ui-removal.md
Next:
- Continue deletions in Settings/Export/Header batches; strip code + styles + docs references.
- Remove associated data-testids/ARIA tied to deleted elements; clean imports/props/styles; keep surviving flows intact.
- Run fmt/check/tests after removals and record per-pass deletions + impacted tests in outcome.

### Progress (Batch 1)
- Removed PF Synth rail chip + stroke-style toggle block and placement output-size input from Creator Layer inspector.
- Removed Info page Keyboard Shortcuts and Configuration & Naming sections (panel now placeholder only).
- Verified testids/labels removed via `rg`: no remaining matches for `args-stroke-style-contour`, `Output size (px)`, or Info section headings.

### Progress (Batch 2)
- Removed Settings render-policy/default-render-size section, canvas/navigation zoom snaps section, theta defaults hint/reset, and export metadata/DPI controls.
- Pruned related reset handlers/imports; dropped RenderPolicySection/ZoomSnapsSection modules. Export reset now only restores label/format/pattern.
- Confirmed `rg` shows no remaining references to `RenderPolicySection`, `ZoomSnapsSection`, `export-embed-meta`, or `export-dpi` in code paths.

### Audit map (source refs)
- Creator PF Synth rail chip + stroke style buttons (removed): [src/components/layer_inspector.rs](src/components/layer_inspector.rs)
- Creator placement output size input (removed): [src/components/layer_inspector.rs](src/components/layer_inspector.rs)
- Info page keyboard shortcuts + Configuration/Naming (removed): [src/components/split_layout.rs](src/components/split_layout.rs)
- Settings removals: render policy/default render size & canvas/nav/theta wrappers removed from [src/components/settings_panel.rs](src/components/settings_panel.rs); modules removed from settings/.
- Export metadata + DPI controls (removed): [src/components/settings/export_section.rs](src/components/settings/export_section.rs)
- Export header/toolbars: label editor toolbar [src/components/easel_header.rs#L101-L109](src/components/easel_header.rs#L101-L109); runtime toolbar with render policy, zoom, download/save/render [src/components/easel_runtime_header.rs#L64-L78](src/components/easel_runtime_header.rs#L64-L78)
- Rail chip accent styles: [style/components/gallery_rail.css#L3-L128](style/components/gallery_rail.css#L3-L128); toolbar styles: [style/components/toolbar.css#L1-L2](style/components/toolbar.css#L1-L2)

## Purpose
Purge deprecated/non-functional UI elements from the frontend to reduce clutter and maintenance. No new features; only deletions and cleanup.

## Scope
- In-scope: Yew frontend and CSS under this crate (`src/`, `style/`), sidebar panes (Creator, Gallery→Settings, Export, Info), export header toolbar, associated docs refs.
- Out-of-scope: backend/shared crates, persistence shape changes, new features.

## Removal targets (frontend)
- Creator sidebar
	- Railchip accent PF synth chip (duplicate/null-op chip near card title).
	- Stroke style controller block in PF Synth Args box: buttons “Contour”/“Points” + help text; remove shading/style defaults tied to it.
	- Cartesian X Form: remove the “Output size (pixels)” input; keep the other three inputs.
- Gallery sidebar (rename to Settings post-removal)
	- Default render size control.
	- Canvas/navigation area (zoom/snapping/custom snap controls).
	- Theta defaults box (entire section).
	- “Embed metadata TXT” checkbox + help text.
	- “DPI hint enabled/disabled” export option.
- Export sidebar/page
	- Dead “Render size” select at bottom; keep the “Preset” dropdown.
- Info sidebar/page
	- Render policy selector here (remove/move to Settings; de-dupe setting).
	- Keyboard shortcuts block here (relocate to top of Settings; remove from Info).
	- Configuration/naming section: remove.
- Export view main header (easel header toolbar)
	- Remove entire toolbar row: label/title input (sanitized title text), render policy control, zoom controls, extra download/save/render buttons.

## Assumptions & constraints
- No functional additions; only deletions/relocations noted above.
- Keep surviving data-testids/ARIA intact; delete those tied to removed UI.
- Use existing design tokens; avoid introducing new styles beyond cleanup.

## Invariants & contracts
- Determinism: no new timing/animation effects.
- Persistence: untouched; no key/shape changes.
- Public surface: avoid breaking remaining flows; only remove dead paths.

## Deliverables
- Code cleanup in relevant components (sidebar panes, export header), CSS pruning, doc updates if references exist.
- Outcome entry capturing removed items and any test adjustments.

## Acceptance (verifier checklist)
- [ ] All listed UI blocks removed; no dangling controls or labels remain.
- [ ] No unused imports/props/styles left related to removed elements; no dead CSS selectors.
- [ ] Remaining render policy/size controls exist only in the intended Settings location; duplicates removed elsewhere.
- [ ] Build/tests pass: `cargo fmt`, `cargo check`, `cargo test -p pf-synth-preset-editor`.

## Tasks
- [x] Remove Creator targets (railchip accent, stroke style block, Output size input) and clean styles/props.
- [x] Remove Gallery→Settings targets (default render size, canvas/nav controls, theta defaults, embed metadata TXT, DPI hint) and prune CSS/docs references.
- [ ] Remove dead Export sidebar “Render size” select; keep preset dropdown.
- [x] Remove Info-page render policy + config/naming + shortcuts block (after relocating shortcuts to Settings).
- [ ] Remove export header toolbar (label/title, render policy, zoom, extra download/save/render buttons); ensure remaining export flow intact.
- [ ] Run fmt/check/tests; update outcome with per-pass removals and impacted tests (if any).

## Tests
- Commands: `cargo fmt`; `cargo check`; `cargo test -p pf-synth-preset-editor`.
- Manual sanity: open sidebar views and export view to confirm removed UI absent and surviving controls still render.

## Edge cases
- Ensure removing inputs doesn’t leave dangling bindings or panics from missing callbacks.
- Verify no orphaned data-testids/ARIA tied to removed elements.

## Risks & mitigations
- Risk: accidental removal of active control → Mitigate by cross-checking with acceptance list and manual sanity.
- Risk: unused CSS lingering → Mitigate by grepping selectors after removal.

## Rollback / roll-forward
- Rollback: reintroduce deleted blocks from VCS if a needed control was removed.
- Roll-forward: follow-up task to consolidate settings UX if further de-duplication needed.

## Docs impact
- Update any references in UI docs if they mention removed controls; otherwise note “Removed dead UI” in outcome/CHANGELOG if required.

## Definition of Done
- [ ] Quality gates PASS
- [ ] Listed removals completed; no dangling references
- [ ] Docs/outcome updated
