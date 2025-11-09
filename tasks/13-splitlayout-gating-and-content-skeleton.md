# 13 — SplitLayout gating & content skeleton
Status: planned
Milestone: R1 (UI shell)
Owner: single-agent
Related: PLAN.md → Layout & pips; pf_synth_preset_editor_frontend_spec.md → Core Layout
Depends on: existing root app mount, `src/components/split_layout.rs`, settings persistence

## Purpose
Introduce the fixed SplitLayout shell behind a runtime gate and scaffold real content regions so subsequent tasks can wire features incrementally without disrupting the legacy UI.

## Scope
- Add runtime gating: new shell is enabled only when `localStorage['ui:new'] === 'true'`.
- Mount `SplitLayout` from the app root when gated on; otherwise, legacy UI remains unchanged.
- Provide real containers for the three left pages: Gallery, Easel, Info (placeholders ok for now, but component boundaries fixed).
- Right side: top = Primary Canvas Row (placeholder), bottom = History Strip (placeholder). Respect setting “Show recent in canvas” for layout variant (no functionality yet).
- Deterministic, no network/API changes.

## Deliverables
- Runtime switch integrated in app root.
- `SplitLayout` visible structure with `data-testid` hooks: `splitlayout-root`, `panel-gallery`, `panel-easel`, `panel-info`, `workspace-top`, `workspace-bottom`.
- Setting toggle stub for “Show recent in canvas” that switches layout class/state (visual only for now).

## Acceptance
- When `ui:new` is absent or not 'true': legacy UI renders; no regressions.
- When `ui:new` is 'true': `SplitLayout` renders with the two right regions and three left panels.
- Toggling “Show recent in canvas” switches right-side layout variant (Current-only vs Current/Previous placeholder) deterministically.
- No new console errors; tests compile.

## Tasks
- [ ] Add small runtime gate in app root to choose legacy vs SplitLayout.
- [ ] Expose a settings hook/state for “Show recent in canvas” and propagate to SplitLayout as a prop/class.
- [ ] Keep placeholder content minimal but structured for later wiring.
- [ ] Write a wasm test for gating and presence of regions.

## Tests
- [ ] Wasm: with `ui:new=false`, ensure legacy mount; with `ui:new=true`, ensure `splitlayout-root` exists.
- [ ] Wasm: toggle “Show recent in canvas” and assert layout flip via `data-testid`/class.

## Edge Cases
- Missing localStorage or read errors → default to legacy UI.
- Ensure stable behavior under SSR-disabled wasm tests (guard localStorage access).

## Docs impact
- README: note the dev gate and how to enable it.
- AGENTS.md: reiterate gating until milestone R3.

## Quality gates
- Build: PASS `cargo check --quiet`.
- Tests: PASS editor package.
