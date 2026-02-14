
# Task 100 — Trace panel: Discrete pixel-width slider (updated)
Status: done (implemented via TraceRow/TraceList and DiscreteNumberSlider)

Summary
-------
Make the trace/shaded-region "pixel width" control a compact, discrete-number slider placed as the standalone, bottom-most control in the section. The control must live beneath a separate title row (title row above, left-aligned to other titles). The slider uses 0.5-step increments from 0.5 up to 12.0 and defaults to 2 px stroke width.

Current implementation (reference)
- Global layer stroke width slider lives in [src/components/layer_inspector.rs](src/components/layer_inspector.rs) within `layer_style_section`, already using `DiscreteNumberSlider` with the 0.5–12.0 range.
- Per-trace stroke width slider lives in the `TraceRow` c-left cell via `DiscreteNumberSlider`; rows are rendered through `TraceList` (see [src/components/traces/trace_row.rs](src/components/traces/trace_row.rs) and [src/components/traces/trace_list.rs](src/components/traces/trace_list.rs)).
- Styling for the slider and trace row layout is handled under `style/components/sidebar-rows.css` and `style/components/discrete-number-slider.css`.

Why
---
- The current numeric input is visually bulky and misaligned with the intended grid layout for trace panels.
- Placing the pixel width as a standalone final control (title row above, value row below) produces a predictable, grid-aligned panel and improves visual hierarchy.

Acceptance criteria
-------------------
- Pixel width slider supports: min = 0.5, step = 0.5, max = 12.0, default = 2.0.
- The control is the final (bottom) element in the section, with a title row above it (title left-aligned with other panel titles).
- The slider shows the current numeric value formatted with either no decimal when an integer (e.g., `2`) or one decimal place when fractional (e.g., `2.5`).
- Keyboard accessible: arrow keys change value by one step (0.5).
- Values are clamped to the range [0.5, 12.0] and emitted rounded to the nearest 0.5 step.
- Changing the slider updates the same application state/store field previously written by the numeric input (no new backend calls). Idempotent in terms of functional call
- Unit tests cover tick mapping, rounding/clamping logic, and default value behaviour. No wasm tests will be introduced for this task.

Notes for future tweaks
- If requirements change (e.g., different bounds/step), adjust the `DiscreteNumberSlider` usage in `TraceRow` and the layer-level slider, keeping the 0.5-step quantization contract in sync with tests in `src/components/discrete_number_slider.rs`.
- Preserve existing `data-testid` hooks (e.g., `trace-stroke-width-{id}`) and ARIA labels when modifying the slider props.

UX details
----------
- Display value either as integer (no decimal) when whole, or with one decimal when fractional (e.g., `2` or `2.5`).
- Show a tooltip on hover with the exact value.
- Provide `aria-label="Pixel width"` and set `role="slider"` attributes (`aria-valuemin`, `aria-valuemax`, `aria-valuenow`).

Accessibility
-------------
- ArrowLeft/ArrowRight (or ArrowUp/ArrowDown) must change value by the configured step (0.5).
- PageUp/PageDown should optionally jump multiple steps (2–4 steps) if convenient.
- Ensure `role="slider"` and `aria-valuemin/max/now` are present.

Files to modify (suggested)
--------------------------
- `src/components/*trace*.rs` (where the pixel width input currently appears)
- `src/components/discrete_number_slider.rs` (new control)
- `style/components/traces.css` (or the file where trace panel styles are defined)
- `tests/` (unit tests for the slider logic)

Concrete touchpoints (exact edits - apply these precisely)
-------------------------------------------------------
The implementor MUST make the following edits (no alternate places):

1) Replace the numeric `input` inside `LayerStyleSection` (global layer stroke control).
   File: `src/components/layer_inspector.rs`
   Location: inside the `layer_style_section` function, replace the existing label/input block that currently reads:

   ```rust
   <label class="column" aria-label="Stroke width">
	   <span class="caption text-dim">{ if is_points { "Point size (px)" } else { "Stroke width (px)" } }</span>
	   <input type="number" step="0.1" value={format!("{:.2}", stroke_width)} oninput={on_stroke_width} class="input" />
   </label>
   ```

   With this exact replacement (preserves behaviour and wiring):

   ```rust
   // Title row (left-aligned with other titles)
   <div class="rail-section">
	   <div class="rail-card rail-card--stack" aria-label="Stroke width control">
		   <div class="rail-header">
			   <div class="rail-title">{ if is_points { "Point size (px)" } else { "Stroke width (px)" } }</div>
		   </div>
		   <div class="rail-section">
			   <crate::components::DiscreteNumberSlider
				   value={stroke_width}
				   min={0.5}
				   max={12.0}
				   d_step={23} // (12.0 - 0.5)/0.5 == 23 steps of 0.5
				   show_fraction_value={true}
				   show_value_meta={true}
				   aria_label={Some("Stroke width".to_string())}
				   on_commit={{
					   let entry = props.entry.clone();
					   let on_change = props.on_change.clone();
					   Callback::from(move |v: f64| {
						   let mut updated = entry.clone();
						   if let Some(stroke) = &mut updated.style.stroke {
							   stroke.width = v as f64;
						   } else {
							   updated.style.stroke = Some(Stroke::new(v as f64, Color::WHITE));
						   }
						   on_change.emit(updated);
					   })
				   }}
			   />
		   </div>
	   </div>
   </div>
   ```

   Notes: this makes the pixel width a standalone block (title above, control below) inside the layer style card.

2) Replace the per-trace inline numeric input used in the trace rows (compact trace list).
   File: `src/components/layer_inspector.rs`
   Location: in the trace row rendering loop, replace the block starting with `<div class="trace-row__cell trace-row__cell--a-left">` that currently contains the numeric `<input data-testid={format!("trace-stroke-width-{}", trace_id)} ... />` with the two cells below (title in the top row, control in the bottom row). Replace the whole `a-left` cell and add a `c-left` cell as shown.

   Replace this original chunk (approx lines near `trace-stroke-width-{}`):

   ```rust
   <div class="trace-row__cell trace-row__cell--a-left">
	   <label class="column" aria-label="Stroke width">
		   <span class="caption text-dim">{"Stroke width (px)"}</span>
		   <input
			   data-testid={format!("trace-stroke-width-{}", trace_id)}
			   type="number"
			   step="0.1"
			   min="0"
			   value={format!("{:.2}", trace.stroke_width)}
			   oninput={/* existing oninput -> update_trace_at_idx(...) */}
			   class="input input--numeric reserved-numeric"
			   aria-label="Stroke width"
		   />
	   </label>
   </div>
   ```

   With these two explicit cells (title row / value row):

   ```rust
   // Title cell (top row)
   <div class="trace-row__cell trace-row__cell--a-left">
	   <span class="caption text-dim">{"Stroke width (px)"}</span>
   </div>

   // Bottom cell (standalone slider control)
   <div class="trace-row__cell trace-row__cell--c-left">
	   <crate::components::DiscreteNumberSlider
		   value={trace.stroke_width}
		   min={0.5}
		   max={12.0}
		   d_step={23}
		   show_fraction_value={true}
		   id={Some(format!("trace-stroke-width-{}", trace_id))}
		   aria_label={Some("Stroke width".to_string())}
		   on_commit={{
			   let metas = metas_state.clone();
			   let layer_idx = idx;
			   Callback::from(move |v: f64| {
				   // clamp to [0.5, 12.0] defensively
				   let w = v.max(0.5).min(12.0) as f32;
				   update_trace_at_idx(metas.clone(), layer_idx, t_idx, |t: &mut TraceState| t.stroke_width = w);
			   })
		   }}
	   />
   </div>
   ```

   Notes: this change moves the stroke-width control visually to the last row of the trace item while keeping the label aligned in the title row.

3) CSS updates (ensure compact slider fits and aligns):
   - File: `style/components/sidebar-rows.css` — add the following exact rules at the end of the file (or append in that file):

   ```css
   /* Ensure discrete slider fills the trace bottom cell and value badge aligns */
   .trace-row__cell--c-left .number-slider { width: 100%; }
   .trace-row__cell--c-left .number-slider__meta { display:flex; justify-content:space-between; align-items:center; gap:8px; }
   .trace-row__cell--a-left .caption { text-align: left; }
   ```

   - File: `style/components/discrete-number-slider.css` — ensure compact value formatting is preserved; add (append) this rule to tighten sizing in sidebar:

   ```css
   /* compact sidebar rendering for discrete sliders */
   .number-slider { gap: 8px; }
   .number-slider__meta { display:flex; align-items:center; gap:8px; }
   .number-slider__value { min-width: var(--pfse-sidebar-numeric-w); text-align: right; }
   ```

4) Tests & validation
   - Unit tests: add tests for the chosen quantization parameters (min=0.5, max=12.0, d_step=23) in the existing `src/components/discrete_number_slider.rs` unit-test section (add a test asserting `quantize_value(2.0, 0.5, 12.0, 23)` returns the expected quantized pair).
   - Integration/UI: manual QA only per task definition (no wasm tests).

5) Data-testids and accessibility
   - Preserve existing `data-testid` hook by setting the `id` prop on the `DiscreteNumberSlider` to `trace-stroke-width-{trace_id}` (example above) and ensure `aria-label="Stroke width"` is present.

6) Default value
   - Default stroke/pixel width is `2` (display as `2`, not `2.0`). The component already formats integers without decimals when `show_fraction_value` is true; ensure the `value` displayed follows that rule.

Change rationale
----------------
- These edits use the existing `DiscreteNumberSlider` component already used in growth knobs (consistency), place the pixel width as the final control in the visual stack, and rely on `sidebar-rows.css` for grid alignment. All logic continues to write to the same store fields (`entry.style.stroke.width` or `trace.stroke_width`) so no orchestration changes are required.


Manual QA checklist
-------------------
1. Build and run the app:
	```bash
	cargo check
	cargo test
	trunk serve
	```
2. Open the app and navigate to a trace panel.
3. Confirm there is a title row above the pixel-width control (left-aligned with other panel titles).
4. Confirm the pixel-width control is the standalone bottom element in the section.
5. Verify default value is `2` (displayed as `2`, not `2.0`).
6. Drag the slider: value changes in 0.5 increments and the document/store updates accordingly.
7. Use keyboard arrows to change by 0.5; PageUp/PageDown jump larger steps.
8. Try to set values outside the allowed range (via dev console or text fallback): the control clamps to [0.5, 12.0].

Risks & mitigations
-------------------
- Float rounding/drift: map to integer ticks internally.
- Visual regressions: isolate CSS changes and test in compact and expanded sidebar widths.
- If a discrete slider component already exists, prefer reuse to avoid duplication.

Estimate
--------
- 2–4 hours (implementation + unit tests + manual QA).

Related tasks
-------------
- `tasks/99-compact-trace-panels-layout.md` — grid layout changes this control assumes.
- `tasks/101-color-picker-modal-sidebar.md` — color modal work (separate task).

Notes
-----
- This change is UI-only (no new backend calls) and preserves current persistence behaviour (update the same document/store field as the previous numeric input).


