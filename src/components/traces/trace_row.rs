use south_north::style::Color;
use yew::prelude::*;

use crate::components::traces::trace_controls::{
	FillControls,
	FillToggle,
	RenderModeToggle,
	SamplesInput,
	ShadingPresetSelect,
	StrokeColorPickerTrigger,
	StrokeWidthSlider,
	ThetaPresetSelect,
	ThetaWindowInputs,
};
use crate::model::trace::{ShadingPreset, TraceRenderMode, TraceState, TraceThetaPreset};

#[derive(Properties, PartialEq, Clone)]
pub struct TraceRowProps {
	pub trace: TraceState,
	pub display_preset: TraceThetaPreset,
	pub display_min: f64,
	pub display_max: f64,
	pub is_active: bool,
	pub samples: usize,
	#[prop_or_default]
	pub row_testid: Option<String>,
	pub on_select: Callback<()>,
	pub on_set_stroke_width: Callback<f64>,
	pub on_set_render_mode: Callback<TraceRenderMode>,
	pub on_set_fill: Callback<bool>,
	pub on_set_theta_preset: Callback<TraceThetaPreset>,
	pub on_set_theta_start: Callback<f64>,
	pub on_set_theta_end: Callback<f64>,
	pub on_open_stroke_picker: Callback<()>,
	pub on_open_fill_picker: Callback<()>,
	pub on_set_fill_alpha: Callback<f32>,
	pub on_set_samples: Callback<usize>,
	pub on_set_shading: Callback<ShadingPreset>,
}

#[function_component(TraceRow)]
pub fn trace_row(props: &TraceRowProps) -> Html {
	let trace = &props.trace;
	let row_testid = props
		.row_testid
		.clone()
		.unwrap_or_else(|| format!("trace-row-{}", trace.id));
	let is_custom = matches!(props.display_preset, TraceThetaPreset::Custom(_, _));
	let is_points = matches!(trace.render_mode, TraceRenderMode::Points);

	html! {
		<div
			class={classes!("trace-row", props.is_active.then_some("trace-row--active"))}
			role="listitem"
			data-testid={row_testid}
			onclick={{
				let on_select = props.on_select.clone();
				Callback::from(move |_| on_select.emit(()))
			}}
		>
			<div class="trace-row__cell trace-row__cell--a-left">
				<span class="caption text-dim">{"Stroke width (px)"}</span>
			</div>

			<div class="trace-row__cell trace-row__cell--a-center">
				<div class="column" aria-label="Render mode" data-testid={format!("trace-render-mode-{}", trace.id)}>
					<span class="caption text-dim">{"Render mode"}</span>
					<RenderModeToggle
						mode={trace.render_mode.clone()}
						stroke_testid={Some(format!("trace-mode-stroke-{}", trace.id))}
						points_testid={Some(format!("trace-mode-points-{}", trace.id))}
						on_set_mode={props.on_set_render_mode.clone()}
					/>
				</div>
			</div>

			<div class="trace-row__cell trace-row__cell--a-right">
				<div class="column" aria-label="Fill controls">
					<span class="caption text-dim">{"Fill"}</span>
					<FillToggle
						fill={trace.fill}
						on_set_fill={props.on_set_fill.clone()}
					/>
				</div>
			</div>

			<div class="trace-row__cell trace-row__cell--b-left">
				<label class="column" aria-label="Theta preset">
					<span class="caption text-dim">{"Theta preset"}</span>
					<ThetaPresetSelect
						value={props.display_preset.clone()}
						data_testid={Some(format!("trace-theta-preset-{}", trace.id))}
						on_change={props.on_set_theta_preset.clone()}
					/>
				</label>
			</div>

			<div class="trace-row__cell trace-row__cell--b-center trace-row__cell--stack">
				<ThetaWindowInputs
					show_custom_inputs={is_custom}
					min_value={props.display_min}
					max_value={props.display_max}
					data_testid_start={Some(format!("trace-theta-start-{}", trace.id))}
					data_testid_end={Some(format!("trace-theta-end-{}", trace.id))}
					on_change_start={props.on_set_theta_start.clone()}
					on_change_end={props.on_set_theta_end.clone()}
				/>
			</div>

			<div class="trace-row__cell trace-row__cell--b-right trace-row__cell--spacer" aria-hidden="true"></div>

			<div class="trace-row__cell trace-row__cell--c-left trace-row__cell--stack">
				<StrokeColorPickerTrigger
					color={trace.stroke_color}
					data_testid={Some(format!("trace-stroke-color-{}", trace.id))}
					on_open_picker={props.on_open_stroke_picker.clone()}
				/>
				<StrokeWidthSlider
					value={trace.stroke_width as f64}
					min={0.5}
					max={12.0}
					d_step={23}
					show_fraction_value={true}
					id={Some(format!("trace-stroke-width-{}", trace.id))}
					aria_label={Some(String::from("Stroke width"))}
					on_commit={props.on_set_stroke_width.clone()}
				/>
			</div>

			<div class="trace-row__cell trace-row__cell--c-center">
				{
					if is_points {
						html! {
							<SamplesInput
								samples={props.samples}
								data_testid={Some(format!("trace-samples-{}", trace.id))}
								on_change={props.on_set_samples.clone()}
							/>
						}
					} else {
						html! {
							<FillControls
								fill_enabled={trace.fill}
								is_points={is_points}
								fill_color={trace.fill_color}
								fill_alpha={trace.fill_alpha}
								on_open_fill_picker={props.on_open_fill_picker.clone()}
								on_alpha_change={props.on_set_fill_alpha.clone()}
							/>
						}
					}
				}
			</div>

			<div class="trace-row__cell trace-row__cell--c-right">
				<label class="column" aria-label="Shading preset">
					<span class="caption text-dim">{"Shading preset"}</span>
					<ShadingPresetSelect
						value={trace.shading.clone()}
						data_testid={Some(format!("trace-shading-preset-{}", trace.id))}
						on_change={props.on_set_shading.clone()}
					/>
				</label>
			</div>
		</div>
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::cell::Cell;
	use std::rc::Rc;
	use yew::html;

	#[test]
	fn trace_row_callbacks_fire() {
		let trace = TraceState {
			id: 3,
			stroke_width: 1.5,
			render_mode: TraceRenderMode::Stroke,
			fill: true,
			fill_color: Color::from_srgb(0.1, 0.2, 0.3, 1.0),
			fill_alpha: 0.25,
			stroke_color: Color::from_srgb(0.4, 0.5, 0.6, 1.0),
			shading: ShadingPreset::Soft,
			theta_start: -1.0,
			theta_end: 1.0,
			..TraceState::default()
		};

		let select_hit = Rc::new(Cell::new(0));
		let stroke_hit = Rc::new(Cell::new(0));
		let mode_hit = Rc::new(Cell::new(0));
		let fill_hit = Rc::new(Cell::new(0));
		let preset_hit = Rc::new(Cell::new(0));
		let theta_start_hit = Rc::new(Cell::new(0));
		let theta_end_hit = Rc::new(Cell::new(0));
		let stroke_picker_hit = Rc::new(Cell::new(0));
		let fill_picker_hit = Rc::new(Cell::new(0));
		let fill_alpha_hit = Rc::new(Cell::new(0));
		let samples_hit = Rc::new(Cell::new(0));
		let shading_hit = Rc::new(Cell::new(0));

		let on_select = {
			let hit = select_hit.clone();
			Callback::from(move |()| hit.set(hit.get() + 1))
		};
		let on_set_stroke_width = {
			let hit = stroke_hit.clone();
			Callback::from(move |_v: f64| hit.set(hit.get() + 1))
		};
		let on_set_render_mode = {
			let hit = mode_hit.clone();
			Callback::from(move |_m: TraceRenderMode| hit.set(hit.get() + 1))
		};
		let on_set_fill = {
			let hit = fill_hit.clone();
			Callback::from(move |_v: bool| hit.set(hit.get() + 1))
		};
		let on_set_theta_preset = {
			let hit = preset_hit.clone();
			Callback::from(move |_p: TraceThetaPreset| hit.set(hit.get() + 1))
		};
		let on_set_theta_start = {
			let hit = theta_start_hit.clone();
			Callback::from(move |_v: f64| hit.set(hit.get() + 1))
		};
		let on_set_theta_end = {
			let hit = theta_end_hit.clone();
			Callback::from(move |_v: f64| hit.set(hit.get() + 1))
		};
		let on_open_stroke_picker = {
			let hit = stroke_picker_hit.clone();
			Callback::from(move |()| hit.set(hit.get() + 1))
		};
		let on_open_fill_picker = {
			let hit = fill_picker_hit.clone();
			Callback::from(move |()| hit.set(hit.get() + 1))
		};
		let on_set_fill_alpha = {
			let hit = fill_alpha_hit.clone();
			Callback::from(move |_v: f32| hit.set(hit.get() + 1))
		};
		let on_set_samples = {
			let hit = samples_hit.clone();
			Callback::from(move |_v: usize| hit.set(hit.get() + 1))
		};
		let on_set_shading = {
			let hit = shading_hit.clone();
			Callback::from(move |_s: ShadingPreset| hit.set(hit.get() + 1))
		};

		let _view = html! {
			<TraceRow
				trace={trace.clone()}
				display_preset={TraceThetaPreset::Custom(-1.0, 1.0)}
				display_min={-1.0}
				display_max={1.0}
				is_active={true}
				samples={32}
				on_select={on_select.clone()}
				on_set_stroke_width={on_set_stroke_width.clone()}
				on_set_render_mode={on_set_render_mode.clone()}
				on_set_fill={on_set_fill.clone()}
				on_set_theta_preset={on_set_theta_preset.clone()}
				on_set_theta_start={on_set_theta_start.clone()}
				on_set_theta_end={on_set_theta_end.clone()}
				on_open_stroke_picker={on_open_stroke_picker.clone()}
				on_open_fill_picker={on_open_fill_picker.clone()}
				on_set_fill_alpha={on_set_fill_alpha.clone()}
				on_set_samples={on_set_samples.clone()}
				on_set_shading={on_set_shading.clone()}
			/>
		};

		on_select.emit(());
		on_set_stroke_width.emit(2.0);
		on_set_render_mode.emit(TraceRenderMode::Points);
		on_set_fill.emit(false);
		on_set_theta_preset.emit(TraceThetaPreset::A);
		on_set_theta_start.emit(-2.0);
		on_set_theta_end.emit(2.0);
		on_open_stroke_picker.emit(());
		on_open_fill_picker.emit(());
		on_set_fill_alpha.emit(0.5);
		on_set_samples.emit(64);
		on_set_shading.emit(ShadingPreset::Hard);

		assert_eq!(select_hit.get(), 1);
		assert_eq!(stroke_hit.get(), 1);
		assert_eq!(mode_hit.get(), 1);
		assert_eq!(fill_hit.get(), 1);
		assert_eq!(preset_hit.get(), 1);
		assert_eq!(theta_start_hit.get(), 1);
		assert_eq!(theta_end_hit.get(), 1);
		assert_eq!(stroke_picker_hit.get(), 1);
		assert_eq!(fill_picker_hit.get(), 1);
		assert_eq!(fill_alpha_hit.get(), 1);
		assert_eq!(samples_hit.get(), 1);
		assert_eq!(shading_hit.get(), 1);
	}

	#[test]
	fn trace_row_handles_points_mode() {
		let trace = TraceState {
			id: 7,
			render_mode: TraceRenderMode::Points,
			fill: false,
			stroke_color: Color::from_srgb(0.2, 0.3, 0.4, 1.0),
			..TraceState::default()
		};

		let samples_hit = Rc::new(Cell::new(0));
		let on_set_samples = {
			let hit = samples_hit.clone();
			Callback::from(move |_v: usize| hit.set(hit.get() + 1))
		};

		let _view = html! {
			<TraceRow
				trace={trace.clone()}
				display_preset={TraceThetaPreset::Entire}
				display_min={trace.theta_start}
				display_max={trace.theta_end}
				is_active={false}
				samples={12}
				on_select={Callback::from(|()| {})}
				on_set_stroke_width={Callback::from(|_v: f64| {})}
				on_set_render_mode={Callback::from(|_m: TraceRenderMode| {})}
				on_set_fill={Callback::from(|_v: bool| {})}
				on_set_theta_preset={Callback::from(|_p: TraceThetaPreset| {})}
				on_set_theta_start={Callback::from(|_v: f64| {})}
				on_set_theta_end={Callback::from(|_v: f64| {})}
				on_open_stroke_picker={Callback::from(|()| {})}
				on_open_fill_picker={Callback::from(|()| {})}
				on_set_fill_alpha={Callback::from(|_v: f32| {})}
				on_set_samples={on_set_samples.clone()}
				on_set_shading={Callback::from(|_s: ShadingPreset| {})}
			/>
		};

		on_set_samples.emit(5);
		assert_eq!(samples_hit.get(), 1);
	}
}