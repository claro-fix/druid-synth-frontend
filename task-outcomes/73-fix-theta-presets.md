# Outcome — 73-fix-theta-presets

## Summary
- Expanded theta presets with the six extended ranges (Left/LeftOuter/LeftInner/Right/RightInner/RightOuter) alongside A–H and added the new `Entire` preset.
- Updated preset catalog/code mappings, epsilon-based matching (1e-4), and label surfaces; dropdowns now list presets only (Custom is implicit when bounds don’t match).
- Added 500 ms debounce to theta start/end inputs in Layer Inspector; default stroke width surfaces as 1.0.
- Seeded layer default now uses a single `Entire` preset trace (full [-8π, 8π]) with stroke width 1.0; multi-trace seeding is intentionally deferred to task 75-layer-preset-picker.

## Tests
- cargo check
- cargo test

## Notes / Follow-ups
- Trace deletion still fires per-delete render requests; batching/throttling remains open (tracked in task 74).
- Multi-trace (8-band) seeding is tabled for task 75-layer-preset-picker.
