# 02 — PipNav shell + page switching
Status: planned
Milestone: R0 (navigation scaffold)
Owner: single-agent
Related: PLAN.md → Navigation; IMPLEMENTATION.md → 02
Depends on: 01

## Purpose
Provide minimal navigation between Gallery/Easel/Info using a pip-style selector.

## Scope
- Add `PipNav` with three pips.
- Integrate into SplitLayout (left column header).
- Manage active page state.

## Deliverables
- `src/components/pip_nav.rs`
- Updated `src/components/split_layout.rs` wiring

## Acceptance
- Clicking a pip switches the visible page content area.
- Active pip visually distinguished (temporary inline style ok until tokens).

## Tasks
- [ ] Component: `PipNav` with props/state for active index.
- [ ] Wire callbacks to update active page in parent (SplitLayout).
- [ ] Provide basic focus and keyboard support (Left/Right arrows cycle) — minimal a11y precursor.
- [ ] Add `data-testid` hooks: `pipnav-root`, `pipnav-pip-{name}`.

## Tests
- [ ] Unit: pip click updates active state.
- [ ] Unit: keyboard arrow changes active.
- [ ] Smoke: initial page is Easel (middle pip) when flag enabled.

## Dependencies
- Branch 01 components exist.

## Rollback
- Remove `pip_nav.rs` and related wiring; revert SplitLayout header to placeholder.

## Notes
- Keep logic simple; real navigation and accessibility enhancements land in later branches.

## Docs impact
- README.md
	- Update "New UI preview" section with a one-liner on PipNav (Gallery/Easel/Info) and default page (Easel).
- pf_synth_preset_editor_frontend_spec.md
	- Add Navigation subsection detailing pip behavior and keyboard support (Left/Right cycle) as minimal baseline.
- USER_STORIES.md
	- Add a short story: "As a user, I can switch between Gallery/Easel/Info using the pips with mouse or keyboard." (acceptance: active state visible).
- CHANGELOG.md
	- Unreleased: "Pip-based navigation added to new UI shell (preview)."
