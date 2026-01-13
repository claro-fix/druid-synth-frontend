# Outcome — Task 65a: Trace expansion and styles

## Summary
- Added a pure `expand_traces` helper to build CanvasEntry lists from layer/trace state with activations/mute and visibility applied; preserves layer→trace ordering.
- Mapped style fields with guards: stroke_width clamped to ≥0 and dropped at zero, points mode fills from stroke color (alpha=1), shading sets joins/caps, blend resolves trace override or layer default.
- Kept theta/placement passthrough and determinism; invisible layers now drop all traces.
- Expanded unit coverage for clamp, points fill rule, visibility filtering, shading/blend mapping, and ordering.
- Documented the implemented clamps/visibility/fill rules in `docs/api/frontend_to_canvas_doc.md`.

## Rationale
Provide deterministic, tested trace→entry expansion as the base for document rendering before Replicator/order hashing steps.

## Invariants Preserved
- Deterministic ordering (layer → trace); no randomness.
- Stroke/fill defaults and alpha clamps match documented contract; no negative stroke widths.
- Activations/mute and visibility are applied before expansion; placement/theta unchanged.

## Files Changed / Added
- Updated: `src/render_orchestrator/payload.rs` (expand_traces helper, reuse in apply_activations_and_visibility, tests)
- Updated: `docs/api/frontend_to_canvas_doc.md` (validated clamps/fill/visibility rules)
- Updated: `tasks/65a-trace-expansion-and-styles.md` (status, checks)

## Tests
- `cargo test -p pf-synth-preset-editor` (pass)

## Follow-ups
- None for 65a; Replicator/ordering/hash continue in 65b/65c.
