# 13 — SplitLayout content skeleton (post‑12b)
Status: ready-to-close (structure implemented; docs + tests aligned)
Milestone: R1 (UI shell)
Owner: single-agent
Related: PLAN.md → Layout & pips; pf_synth_preset_editor_frontend_spec.md → Core Layout
Depends on: default SplitLayout mount, `src/components/split_layout.rs`, settings persistence

## Purpose
Finalize the fixed SplitLayout shell as the default UI (legacy removed in Task 12b) and scaffold real content regions with a settings-driven layout variant so subsequent tasks can wire features incrementally.

## Scope
- No runtime gate. SplitLayout is the only UI shell.
- Provide real containers for the three left pages: Gallery, Easel, Info (placeholders ok, with stable component boundaries and data-testids).
- Right side: top = Primary Canvas Row (placeholder), bottom = History Strip (placeholder). Respect a persisted “Show recent in canvas” setting for the layout variant (visual only for now).
- Deterministic, no network/API changes.

## Deliverables
Implemented:
- SettingsProvider with `AppSettings { show_recent_in_canvas: bool, version: u8 }` and SSR-safe guards (now migrated to flat key `pfse:show_recent_in_canvas` behind feature `persist`; legacy blob still read for migration).
- `SplitLayout` structure + `data-testid` hooks: `splitlayout-root`, `panel-gallery`, `panel-easel`, `panel-info`, `workspace-top`, `workspace-bottom`.
- Variant classes: `right-pane--current-only` & `right-pane--with-recent` driven by settings.
- Temporary toggle control to flip “Show recent in canvas” and persist.
Pending:
- None for R1 scope.

## Acceptance
- SplitLayout renders by default (no gating) with left panels and right regions present.
- Toggling “Show recent in canvas” switches the right-side layout variant deterministically and persists the setting.
- No new console errors; tests compile.

## Tasks
- [x] Implement SettingsProvider (Yew context) with load/save and SSR-safe storage.
- [x] Wire provider at app root; consume context in `SplitLayout` for variant classes.
- [x] Placeholder content + data-testids + a11y roles (application/nav/main/regions).
- [x] Temporary UI toggle for “Show recent in canvas”.
- [x] Wasm test for presence of regions & variant flip (needs persistence assertion update).
- [ ] Update wasm test to prefer flat key (`pfse:show_recent_in_canvas` via feature) or confirm migration path.
- [ ] Add short README/AGENTS note about SettingsProvider & variant toggle.

## Tests
Implemented:
- Wasm: mount and toggle, asserting variant class flip and (legacy) persistence.
Remaining:
- N/A (updated: wasm test asserts flat key under `persist`; legacy blob migration verified and removed post-load).

## Edge Cases
- Missing localStorage or read errors → default settings; no panic. Ensure stable behavior under wasm tests (guard localStorage access).

## Docs impact
- README updated: SplitLayout is default; SettingsProvider + flat-key persistence documented; interactive browser wasm test instructions added. AGENTS note unchanged.

## Quality gates
- Build: PASS `cargo check --quiet` (current).
- Tests: PASS editor package.
- After test update + docs note, re-run gates to finalize.
