# 01 — UI scaffolding: SplitLayout
Status: planned
Milestone: R0 (scaffold)
Owner: single-agent
Related: PLAN.md → Layout, Navigation; IMPLEMENTATION.md → 01

## Purpose
Introduce the new shell behind a runtime flag without changing legacy behavior.

## Scope
- Add `SplitLayout` (30/70 left/right; right is 50/50 top/bottom).
- Create placeholder pages: `Gallery`, `Easel`, `Info`.
- Gate mounting via localStorage flag `ui:new=true` in `src/lib.rs`.

## Deliverables
- `src/components/split_layout.rs`
- `src/pages/gallery.rs`
- `src/pages/easel.rs`
- `src/pages/info.rs`
- `src/lib.rs` conditional mount

## Acceptance
- With `ui:new=true`, new shell mounts; without, legacy UI loads.
- App compiles and runs; no panics.

## Tasks
- [ ] Component: `SplitLayout` skeleton with placeholder panels/divs.
- [ ] Pages: stub Yew components for Gallery/Easel/Info.
- [ ] Feature gate: read `ui:new` from localStorage and conditionally render.
- [ ] Wire minimal state so left nav can switch visible page (temporary toggle).
- [ ] Add TODO markers where real behavior will land later.

## Tests
- [ ] Smoke test: mount with flag set; ensure root renders a node with `data-testid="splitlayout-root"`.
- [ ] Ensure legacy renders when flag missing.

## Dependencies
- None.

## Rollback
- Delete new files; remove feature-gate check from `src/lib.rs`.

## Notes
- Keep styling minimal; use existing `style.css` until tokens land in 03/04.
- Do not alter deterministic rendering core.

## Docs impact
- README.md
	- Add "New UI preview" section documenting the `ui:new` runtime flag (how to enable/disable, scope, and stability note until R3).
	- Quick screenshot or ASCII diagram of SplitLayout regions (optional).
- AGENTS.md
	- Note gating of the new UI behind `ui:new` until milestone R3 in Workflow/Quality gates.
- pf_synth_preset_editor_frontend_spec.md
	- Add brief "Shell structure" subsection describing SplitLayout (30/70; right 50/50) and the three pages.
- IMPLEMENTATION.md
	- Cross-link to README "New UI preview" section for the flag instructions (anchor).
- CHANGELOG.md
	- Unreleased: "UI scaffolding (behind runtime flag)".
