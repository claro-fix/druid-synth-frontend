Visual Synthesis Toolchain
===========================

Purpose
-------
Define how traces and FX chains produce the renderable content for each layer in the editor. This spec covers data flow, required minimums, defaults, and UI layout expectations for desktop and mobile.

Key concepts
------------
- Layer: must always contain at least one trace and a minimal PfSynthArgs seed (defaults allowed). A layer without any traces is invalid.
- Trace: a sampled path generated from PfSynthArgs. Each trace owns a theta start/stop pair (the Key) and stroke/shade/fill instructions. Multiple traces may be authored manually or generated algorithmically.
- FX chain: zero or more visual effects applied after traces are summed for the layer. Output of the chain is a list of traces (possibly replicated or modulated) passed to compositing. An empty chain means the original trace list is rendered literally.
- Ordering: traces are summed low→high, then fed into the FX chain, which emits the final trace list for the layer. Layers are then composited according to their stack and blend.

Default shape
-------------
- One trace per layer by default.
- One FX chain per layer. Starts with a required Replicator effect at position 0; if Replicator is in identity form (K=1, material on), it is effectively a no-op.
- At least one PfSynthArgs seed per trace; defaults are allowed but present.

Traces
------
Fields per trace:
- Theta start, theta stop (Key). Presets: Full (-SD..SD), Half (-SD/2..SD/2), Custom. Swap control permitted.
- Stroke usage: points or continuous stroke; width references the master stroke in PfSynthArgs (symlinked value).
- Shading: minimal expressive set
	- Solid color (stroke/fill).
	- Linear theta gradient (start→stop stops).
	- Radial gradient (r-based).
	- Arc-length ramp (0..1 along the trace).
	- Curvature/velocity ramp (scalar→color ramp).
	- Alpha falloff by theta or arc-length.
	- Palette band map (e.g., 4-band palette).
- Fill: on/off; uses the same shading model.
- Infinite contours: toggle between Soft-stop (default) and Clamp-to-bbox to avoid runaway strokes.

PfSynthArgs (pre) per layer
---------------------------
- V vector (activation).
- C (Angular Intensity).
- Yarn α/β, Evol α/β.
- Radius scale/bias.
- Stroke type (points vs continuous) and stroke width (master stroke). This is the authoritative stroke value. Style card shows a linked, non-divergent copy.

Post/Xform (per layer)
----------------------
- Translate X/Y.
- Scale X/Y.
- Rotate (radians).
- Optional flip.
- Applied as g(f(S)) after traces are produced and effects have run.

Style (per layer)
-----------------
- Palette/bands selection, joins/caps, alpha ramps, other stylistic knobs.
- Stroke field is displayed as linked (read-only or “Edit in Args”) to the master stroke in PfSynthArgs.

FX chain (per layer)
--------------------
- Input: summed trace list for the layer.
- Output: new trace list passed to compositor.
- Ordering: boxes execute in series. Insertions allowed at head/mid/tail via “+” slots. Reorder via inline left/right buttons on the focused box; no drag/drop. Each box has clone and close controls, plus a title bar and bypass/off toggle.
- Mandatory first box: a single Replicator (Seeder)
	- Params: K (int > 0), Ghost toggle (ghost = hide fundamental; material = show fundamental). Icons: ghost emoji for ghosted; butterfly/artwork emoji for material.
	- Role: establishes echo count and base visibility.
    - Cannot be closed by "x" button; can be toggled off to disable the toolchain. Only one Replicator is allowed in the chain.
    - Implementation note: prefill an array of K traces, then apply effects in order: for effect j, process each replica k as effect[j][k].
- Example effect boxes:
	- Cartesian Plane: repositions echoes.
		- Params: offsetK (f32 added to k), mode lin|exp (translation as b*k or b^k), mutX (f32), mutY (f32), rotation (radians). Stacking multiple units is expected.
	- Synth Modulation: modulates PfSynthArgs per echo.
		- Params: mode lin|exp, selected PfSynthArgs fields (e.g., C, V coeffs, Yarn/Evol pairs) with deltas applied per k.
	- Color Wheel: color modulation per echo (hue shift, alpha ramp, optional band remap).
- Focused titlebar layout callout: [title text] · ["<="] ["=>"] · [clone] · [close] · [bypass/off]. Replicator omits close but keeps bypass/off.
- Empty chain: If only Replicator exists in identity form and no other boxes are present, the incoming traces are rendered as-is.

Data flow summary
-----------------
1) PfSynthArgs (per layer) define the seed.
2) Traces (one or many) sample the seed using their theta ranges and shading; summed low→high.
3) FX chain consumes the summed traces, emits a transformed/replicated trace list.
4) Post/Xform applies placement transforms.
5) Layer compositing blends the result into the canvas stack.

UI layout notes
---------------
- Desktop: sidebar min 360 px, expandable, hideable. The effect rail lives inside the active layer card; it scrolls horizontally when space is tight.
- Mobile: sidebar docks to bottom, full width; same sections, single-column; effect rail remains horizontally scrollable.
- Only one active layer expanded; others collapse to L1/L2/L3 chips. Effect rail shown for the active layer only.

Error and validity rules
------------------------
- A layer must have at least one trace; default trace is provided on create.
- Replicator must exist as the first FX box; if K < 1, coerce to 1.
- Only one Replicator is permitted; inserting additional Replicators is disallowed.
- Master stroke in PfSynthArgs is the single source of truth; Style copies may not diverge.
- Infinite traces must declare a stop policy (Soft-stop default).

Algorithmic composition
-----------------------
- Users may auto-generate traces; generated traces are merged with manual traces (manual traces are lower→higher in order unless reordered explicitly). The summed list then feeds the FX chain.
- Generated traces by FX chain do not get created as traces into the trace tab; instead they are persisted virtually in memory. 
- If both manual and algorithmic traces exist, ordering is preserved: manual first, then generated, before FX chain input.

Open questions (to resolve later)
---------------------------------
- Persisted serialization format for FX chains and traces in project files.

Example-driven parameter guidance (from south_north examples)
------------------------------------------------------------
- Color sources
	- Some examples have hex inputs with alpha are common (e.g., #EA7800, #EDED00, #EAFF0138); in the frontend we expose HSL, OKLCH, and color harmony menus
	- Some examples have palettes using 4 bands (default_sd_bands) with per-channel RGBA and connector diameter px (e.g., 12 px).
	- Some examples have dynamic alpha falloff patterns: pow ramps around 0.7 per echo are used in echo demos.
- Stroke and style
	- Stroke widths vary, typically landing 1.0–3.0 px for contours and points; points often paired with small radii.
	- Join/cap defaults: round joins and caps in echo/contour demos.
- Position/scale
	- r_scale_px often tied to canvas min dim (e.g., ~min_dim * 0.33–0.67) or explicit constants (400–1700 px range depending on canvas size). 
    - - Some pfsynthargs produce constrained (bound) radii; others are unbound. We cannot declare a constnat scale factor at the moment, so it should be a default to half the canvas dimensions when creating a new layer.
	- Translations in hundreds of px (e.g., ±600 px grids; diagonal echo offsets proportional to canvas/9).
	- Rotations are occasionally 0; allow radians input with small to moderate ranges (0..π or more).
	- Echo scale ramps: 1.0 down to ~0.5 across echoes.
- Synth modulation knobs
	- C commonly starts at 1; practical deltas stay small (e.g., ±1..±4) with clamping to valid C.
	- Yarn/Evol α/β values range 0..1; deltas should be small steps (0.05–0.25) with clamping 0..1.
	- V coefficients vary per example; provide per-element delta with lin/exp modes and optional damping.
- Color Wheel knobs
	- Hue shift: allow ±180°; saturation/value multipliers around 0.5–1.5; alpha ramps or per-echo decay (e.g., pow 0.7) optional.
	- Band remap: allow selecting a palette channel set (A–D) and swapping/remapping bands per echo.
- FX defaults
	- Replicator: default K=1, ghost=off (source material visible).
	- Cartesian Plane: defaults mutX=0, mutY=0, rotation=0, offsetK=0, mode=lin; exp mode uses base b (~1.05–1.25 recommended start).
	- Synth Modulation: default no-op; enable per-field deltas; mode lin|exp.
	- Color Wheel: default no-op; hue shift 0°, alpha decay 1.0, no band remap.

Exhibit A – reference still (three layers)
-----------------------------------------
- Canvas: default size. Three layers composited back-to-front: L1 base, L2 subslice, L3 effects.
- L1 Base
	- PfSynthArgs: V=[1, 1]; others default.
	- Trace: one line stroke, theta [-SD, SD].
	- Shading: grayscale stroke; fill off; stroke width from master stroke.
	- FX: Replicator at FX[0], K=1 (material on), no other effects.
- L2 Subslice
	- PfSynthArgs: V=[0, 1, 1]; others default.
	- Trace: one point-fill trace, 512 samples over theta [-π/2, π/2].
	- Shading: reds ramp; points respect master stroke size if applicable.
	- FX: Replicator at FX[0], K=1 (material on), no other effects.
- L3 Effects
	- PfSynthArgs: V=[0, 1, 0, 1]; others default.
	- Trace: one line stroke, theta [-SD, SD].
	- FX chain:
		- FX[0] Replicator: K=7, material on.
		- FX[1] Cartesian/offset: mode=lin; translate X by 20 px * k; rotate by k * (π/4).
		- FX[2] Color modulation: hue shift by (360/7)*k; other color params default.
	- Shading: base stroke defaults; per-replica hue shift applied via FX[2].
- Invariants: single Replicator at FX[0] per layer; bypass off for all boxes; no drag/drop—order as listed.

Proposed payload schema (CanvasPayload)
--------------------------------------
Canonical render payload using existing south_north types plus new FX/authoring structs; no helpers left undefined.

```rust
use south_north::canvas::{PlacementSpec, RenderMode, StyleSpec, ThetaSpec};
use south_north::pf_synth::core::PfSynthArgs;
use south_north::style::{BlendMode, Color, Stroke};

const DEFAULT_CANVAS: (u32, u32) = (1024, 1024);
const DEFAULT_LINE_SAMPLES: usize = 1024;

#[derive(Clone, Debug)]
pub struct CanvasPayload {
	pub version: String,          // "2.0"
	pub canvas_size: (u32, u32),  // px
	pub layers: Vec<LayerPayload>,
}

#[derive(Clone, Debug)]
pub struct LayerPayload {
	pub id: String,
	pub name: String,
	pub visible: bool,
	pub opacity: f32,             // 0..1
	pub blend: BlendMode,
	pub args: PfSynthArgs,        // authoritative stroke lives here
	pub traces: Vec<TracePayload>,// non-empty
	pub fx_chain: Vec<FxBox>,     // fx_chain[0] is always Replicator
	pub post: PostXform,          // translate/scale/rotate/flip
	pub style: StyleSpec,         // palette, joins/caps, alpha ramps; stroke mirrors args
}

#[derive(Clone, Debug)]
pub struct TracePayload {
	pub theta: ThetaSpec,         // uses RenderMode::{Path, Points}
	pub shading: ShadingSpec,     // grayscale, reds ramp, palette map, etc.
	pub fill: FillSpec,           // on/off + shading
}

#[derive(Clone, Debug)]
pub enum ShadingSpec {
	Gray,
	Reds,
	CustomPalette { name: String },
}

#[derive(Clone, Debug)]
pub enum FillSpec {
	Off,
	On { shading: ShadingSpec },
}

#[derive(Clone, Debug)]
pub enum FxBox {
	Replicator { k: u32, ghost: bool, bypass: bool },
	CartesianOffset { mode: OffsetMode, dx_per_k: f32, rot_per_k: f32, bypass: bool },
	ColorMod { hue_per_k_deg: f32, bypass: bool },
}

#[derive(Clone, Debug)]
pub enum OffsetMode { Lin, Exp { base: f32 } }

#[derive(Clone, Debug)]
pub struct PostXform {
	pub translate: (f32, f32),
	pub scale: (f32, f32),        // uniform toggle handled in UI
	pub rotate_rad: f32,
	pub flip: bool,
}

pub fn exhibit_a() -> CanvasPayload {
	CanvasPayload {
		version: "2.0".into(),
		canvas_size: DEFAULT_CANVAS,
		layers: vec![layer_l1_base(), layer_l2_subslice(), layer_l3_effects()],
	}
}

fn layer_l1_base() -> LayerPayload {
	LayerPayload {
		id: "L1".into(),
		name: "Base".into(),
		visible: true,
		opacity: 1.0,
		blend: BlendMode::Normal,
		args: PfSynthArgs::with_v(vec![1.0, 1.0]),
		traces: vec![TracePayload {
			theta: ThetaSpec::path(-south_north::math::SD, south_north::math::SD, DEFAULT_LINE_SAMPLES),
			shading: ShadingSpec::Gray,
			fill: FillSpec::Off,
		}],
		fx_chain: vec![FxBox::Replicator { k: 1, ghost: false, bypass: false }],
		post: PostXform { translate: (0.0, 0.0), scale: (1.0, 1.0), rotate_rad: 0.0, flip: false },
		style: StyleSpec::default(),
	}
}

fn layer_l2_subslice() -> LayerPayload {
	LayerPayload {
		id: "L2".into(),
		name: "Subslice".into(),
		visible: true,
		opacity: 1.0,
		blend: BlendMode::Normal,
		args: PfSynthArgs::with_v(vec![0.0, 1.0, 1.0]),
		traces: vec![TracePayload {
			theta: ThetaSpec { start: -std::f64::consts::FRAC_PI_2, end: std::f64::consts::FRAC_PI_2, mode: RenderMode::Points, samples: 512 },
			shading: ShadingSpec::Reds,
			fill: FillSpec::On { shading: ShadingSpec::Reds },
		}],
		fx_chain: vec![FxBox::Replicator { k: 1, ghost: false, bypass: false }],
		post: PostXform { translate: (0.0, 0.0), scale: (1.0, 1.0), rotate_rad: 0.0, flip: false },
		style: StyleSpec::default(),
	}
}

fn layer_l3_effects() -> LayerPayload {
	LayerPayload {
		id: "L3".into(),
		name: "Effects".into(),
		visible: true,
		opacity: 1.0,
		blend: BlendMode::Normal,
		args: PfSynthArgs::with_v(vec![0.0, 1.0, 0.0, 1.0]),
		traces: vec![TracePayload {
			theta: ThetaSpec::path(-south_north::math::SD, south_north::math::SD, DEFAULT_LINE_SAMPLES),
			shading: ShadingSpec::Gray,
			fill: FillSpec::Off,
		}],
		fx_chain: vec![
			FxBox::Replicator { k: 7, ghost: false, bypass: false },
			FxBox::CartesianOffset { mode: OffsetMode::Lin, dx_per_k: 20.0, rot_per_k: std::f32::consts::FRAC_PI_4, bypass: false },
			FxBox::ColorMod { hue_per_k_deg: 360.0 / 7.0, bypass: false },
		],
		post: PostXform { translate: (0.0, 0.0), scale: (1.0, 1.0), rotate_rad: 0.0, flip: false },
		style: StyleSpec::default(),
	}
}
```

Payload invariants to enforce:
- `layers` is ordered back-to-front; only one Replicator per layer at fx_chain[0]; bypass/off keeps box in place.
- Each layer has at least one `TracePayload`. K < 1 coerces to 1. Only one Replicator allowed.
- Stroke width is authoritative in `PfSynthArgs`; `StyleSpec` mirrors it read-only.
- Theta ranges respect the snap presets (Full, Half, Custom); infinite traces declare stop policy in `TracePayload` (soft-stop default).
- Authoring IDs stay local to authoring; renderer consumes the compiled payload above.
