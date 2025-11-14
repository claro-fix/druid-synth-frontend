# Outcome — 11 EvolYarn panel wire

Date: 2025-11-13
Branch: 11-evolyarn-panel-wire (local)
Status: completed

## Summary
Added an Evol/Yarn panel to the Easel page with four sliders (Eα, Eβ, Yα, Yβ). Each value must be within [0,1]. Out-of-range inputs are rejected without clamping and surface an error toast. Valid changes update the preset and schedule a debounced (250 ms) SettingsChanged render request so multiple tweaks across fields coalesce into one render.

## What changed
- `src/components/evolyarn_panel.rs` — New component:
  - Controlled range inputs for Eα/Eβ and Yα/Yβ (step 0.001).
  - Strict validation (no clamping): reject updates outside [0,1] and show an error toast.
  - Debounced render trigger shared across all four sliders (single coalesced render after 250 ms idle).
- `src/components/mod.rs` — Exported `evolyarn_panel`.
- `src/components/split_layout.rs` — Mounted `EvolYarnPanel` on the Easel left panel; wired to existing `preset` state and `render_trigger` callback.

## Acceptance
- [x] Sliders exist for Eα/Eβ/Yα/Yβ and reflect the preset values.
- [x] Values must be in [0,1]; invalid input is rejected (error toast) and no state change occurs.
- [x] Debounced render: moving multiple sliders within 250 ms results in a single SettingsChanged trigger.

## Quality gates
- Build: PASS
- Tests: PASS (existing suite)
- Lint: no new warnings of note

## Docs
- README: "Evolution & Yarn controls" section describing range, rejection (no clamping), and debounce behavior.
- CHANGELOG: Unreleased note for Task 11 — Evol/Yarn controls.

## Follow-ups
- Add a wasm test to assert coalesced renders (via orchestrator metrics or a spy once the orchestrator context is plumbed into SplitLayout).
- Consider numeric inputs alongside sliders for precise entry.
