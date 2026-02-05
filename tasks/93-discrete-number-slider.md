# 93 — DiscreteNumberSlider (molecule)
Status: In progress — API refinement and integration plan
Milestone: R1
Owner: claro-fix (principal engineer)
Related: docs/ux/design_system_rfc.md, docs/UI_TOKENS_CATALOG.md, docs/ux/ideal_molecule_elements.md
Depends on: none

Branch: 93-discrete-number-slider
Task file: tasks/93-discrete-number-slider.md
Outcome file (on completion): task-outcomes/93-discrete-number-slider.md

Next (high level)
- Finalize `DiscreteNumberSlider` public API (rename events/fields as specified).
- Implement `quantize_value` helpers and unit tests.
- Implement the Yew component skeleton in `src/components/discrete_number_slider.rs` with doc comments.
- Add CSS `style/components/discrete-number-slider.css` and export component from `src/components/mod.rs`.
- Replace numeric inputs in `LayerArgsSection` with the slider and wire `on_commit` to update `CanvasStore.doc` only.
- Add integration tests verifying single commit behavior and centralized auto-debounced render dispatch.

Purpose
-------
Provide a deterministic, commit-only discrete slider UI (molecule) for growth/evolution knobs that is single-responsibility (no render dispatch). The parent organism commits the quantized value into the canonical `CanvasDocument`, and `SplitLayout`'s composition watcher triggers the central render pipeline.

Key API & naming decisions (final)
---------------------------------
- Event rename: `on_change` → `on_commit` (emitted only on commit; signature `Callback<f64>`).
- Granularity rename: use `d_step: usize` (number of subdivisions between `min` and `max`).
  - `d_step >= 1`.
  - `step_size = (max - min) / d_step`.
  - Number of selectable positions = `d_step + 1` (endpoints included).
- Global UI options for `d_step`: `d_step_options: Vec<usize>` (iterate these in HTML). The global canonical list to present is `vec![1, 4, 27, 625]` unless the parent overrides.

Quantization rules (authoritative)
--------------------------------
- Given `min`, `max`, `d_step`:
  - If `d_step <= 1` → index = 0, quantized = `min`.
  - `step = (max - min) / d_step`.
  - `raw_index = (value - min) / step`.
  - `index = clamp(round(raw_index), 0, d_step)`.
  - `quantized_value = min + (index as f64) * step`.
- Epsilon for tests/near-equality: `epsilon = step / 4.0`.
- This guarantees perfect round-trip for quantized values.

Per-control configuration (final)
--------------------------------
- Evolution α / β
  - Range: `min = 0.0`, `max = 1.0`.
  - Recommended `d_step_options` for these fields: `[1, 2, 3, 5]` (denominators producing step sizes 1.0, 0.5, 0.333..., 0.2).
  - Default `d_step`: `1` (coarse) unless overridden by UX settings.
- Yarn α / β
  - Range: `min = 0.0`, `max = 2.0`.
  - Default `d_step`: `1` (two endpoints) unless parent supplies different `d_step_options`.
- Zoom scale px (r_scale_px)
  - Range: `min = 120`, `max = 2000` (inclusive).
  - Fixed step size: `20 px` (non-configurable); compute `d_step = (max - min) / 20` if needed by UI.
  - Default value: `420`.

Component skeleton & doc-comments (authoritative)
------------------------------------------------
Implement exact signatures and docs so the component is self-describing.

Signatures (Rust / Yew):

```rust
/// DiscreteNumberSlider: commit-only discrete slider.
///
/// Props summary:
/// - `value` (f64): canonical current value (may be non-quantized; component displays nearest selectable position).
/// - `min`, `max` (f64): inclusive bounds.
/// - `d_step` (usize): subdivisions count (selectable positions = d_step + 1).
/// - `d_step_options` (Vec<usize>): optional list to render as slot choices (iterate in HTML).
/// - `show_ratio` (bool): show `1/N` style label.
/// - `on_commit` (Callback<f64>): emitted on commit only (mouseup/blur/Enter) with quantized value.
#[derive(Properties, Clone, PartialEq)]
pub struct DiscreteNumberSliderProps {
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub d_step: usize,
    #[prop_or_default]
    pub d_step_options: Vec<usize>,
    #[prop_or(true)]
    pub show_ratio: bool,
    #[prop_or(false)]
    pub disabled: bool,
    #[prop_or_default]
    pub aria_label: Option<String>,
    pub on_commit: Callback<f64>,
}

#[function_component(DiscreteNumberSlider)]
pub fn discrete_number_slider(props: &DiscreteNumberSliderProps) -> Html {
    // implement pointer/key handlers, visual state, and commit-on-release behavior
}

/// Helper: quantize a value into (index, quantized_value) using `d_step` subdivisions.
pub fn quantize_value(value: f64, min: f64, max: f64, d_step: usize) -> (usize, f64) { /* ... */ }

/// Helper: percent position for a given index (0..=d_step).
pub fn percent_for_index(index: usize, d_step: usize) -> f32 { /* ... */ }
```

Implementation notes
--------------------
- Pointer & keyboard
  - Use `pointerdown` + pointer capture; update visual index on moves but do not call `on_commit`.
  - On `pointerup` / `pointercancel` compute quantized value and emit `on_commit` once.
  - Keyboard changes update visual index; `Enter` emits `on_commit`.
- Display
  - Show ratio label `"{index+1}/{d_step+1}"` when `show_ratio` is true.
  - Do not render per-step ticks.
- Validation: component only emits valid quantized values; parent must run existing validators before converting to PF Synth args.

Integration contract (authoritative)
----------------------------------
1. Slider emits `on_commit(quantized_val)` only.
2. `LayerArgsSection` should convert `quantized_val` into a cloned `CanvasEntry` (set the appropriate arg field) and call its existing `props.on_change.emit(updated_entry)`.
3. `LayerInspector` writes the updated entry into `CanvasStore.doc` (canonical state). Do not write to `store` within the slider or LayerArgsSection; use the existing `on_change` closure in `LayerInspector` to set `store.doc`.
4. `SplitLayout` monitors `store.doc` and `store.metas` and will emit the auto render dispatch (centralized). Rely on that effect; do not dispatch from the slider.

Slots / options UI
------------------
- Render `d_step_options` (e.g. `[1,4,27,625]`) in HTML by iterating over the `Vec<usize>`.
- When `d_step` is changed by user, the slider should recompute its visual index from the stored canonical value (rounding to nearest quantized value) but must not auto-commit; commit still requires user action.

Tests
-----
- Unit: `quantize_value` round-trip, epsilon edge cases, min/max clamping.
- Integration: simulate pointer drag/commit and assert `on_commit` called once; then assert `SplitLayout` effect triggers an auto render dispatch (use existing test stubs).

Acceptance criteria (refined)
----------------------------
- Component implemented with `d_step` semantics and `on_commit` API.
- UI iterates and shows `d_step_options` and ratio label `i/(d_step+1)`.
- Parent write → `store.doc.set(...)` → `SplitLayout` emits `RenderRequest::auto(RenderCause::CompositionChanged)` (no direct slider dispatch).
- Unit tests for quantization pass and guarantee round-trip behavior.

Concrete tasks
--------------
1. Implement `quantize_value` and unit tests under `src/components/tests/discrete_number_slider_quantize.rs`.
2. Implement `src/components/discrete_number_slider.rs` (skeleton first, then full behavior) and add `style/components/discrete-number-slider.css`.
3. Export from `src/components/mod.rs`.
4. Replace numeric `<input>` fields in `LayerArgsSection` with the slider; wire `on_commit` -> convert to `CanvasEntry` -> call existing `props.on_change`.
5. Add integration test in `tests_wasm/discrete_number_slider_interactions.rs` validating single commit + composition-dispatch behavior.
6. Produce `task-outcomes/93-discrete-number-slider.md` with decisions and test evidence.

Questions to confirm (small)
---------------------------
- Confirm the global `d_step_options` list to show in the UI should be `vec![1, 4, 27, 625]`.
- Confirm Evolution recommended `d_step_options` are denominators `[1,2,3,5]` (i.e. `d_step` values 1,2,3,5) rather than the global set.

When you confirm the two small choices above I'll implement the quantize helpers and unit tests, then proceed to the component skeleton.


