
Traces and Layer Authoring
==========================

Purpose
-------
Define how traces produce the renderable content for each layer in the editor. This spec covers data flow, required minimums, defaults, and UI layout expectations for desktop and mobile. (Note: Toolchains, FX chains, and effect rails are not supported.)


Key concepts
------------
- Layer: must always contain at least one trace and a minimal PfSynthArgs seed (defaults allowed). A layer without any traces is invalid.
- Trace: a sampled path generated from PfSynthArgs. Each trace owns a theta start/stop pair (the Key) and stroke/shade/fill instructions. Multiple traces may be authored manually or generated algorithmically.
- Ordering: traces are summed low→high, then composited according to their stack and blend.


Default shape
-------------
- One trace per layer by default.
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
- Applied as g(f(S)) after traces are produced.


Style (per layer)
-----------------
- Palette/bands selection, joins/caps, alpha ramps, other stylistic knobs.
- Stroke field is displayed as linked (read-only or “Edit in Args”) to the master stroke in PfSynthArgs.


// FX chain and effect boxes are not supported and have been removed from this spec. //


Data flow summary
-----------------
1) PfSynthArgs (per layer) define the seed.
2) Traces (one or many) sample the seed using their theta ranges and shading; summed low→high.
3) Post/Xform applies placement transforms.
4) Layer compositing blends the result into the canvas stack.


UI layout notes
---------------
- Desktop: sidebar min 360 px, expandable, hideable.
- Mobile: sidebar docks to bottom, full width; same sections, single-column.
- Only one active layer expanded; others collapse to L1/L2/L3 chips.


Error and validity rules
------------------------
- A layer must have at least one trace; default trace is provided on create.
- Master stroke in PfSynthArgs is the single source of truth; Style copies may not diverge.
- Infinite traces must declare a stop policy (Soft-stop default).


Algorithmic composition
-----------------------
- Users may auto-generate traces; generated traces are merged with manual traces (manual traces are lower→higher in order unless reordered explicitly).
- If both manual and algorithmic traces exist, ordering is preserved: manual first, then generated.


Open questions (to resolve later)
---------------------------------
- Persisted serialization format for traces in project files.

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
- L2 Subslice
  - PfSynthArgs: V=[0, 1, 1]; others default.
  - Trace: one point-fill trace, 512 samples over theta [-π/2, π/2].
  - Shading: reds ramp; points respect master stroke size if applicable.
- L3 Effects
  - PfSynthArgs: V=[0, 1, 0, 1]; others default.
  - Trace: one line stroke, theta [-SD, SD].
  - Shading: base stroke defaults.


Proposed payload schema (CanvasPayload)
--------------------------------------
Canonical render payload using existing south_north types plus authoring structs; no helpers left undefined.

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
        post: PostXform { translate: (0.0, 0.0), scale: (1.0, 1.0), rotate_rad: 0.0, flip: false },
        style: StyleSpec::default(),
    }
}
```

Payload invariants to enforce:
- `layers` is ordered back-to-front.
- Each layer has at least one `TracePayload`.
- Stroke width is authoritative in `PfSynthArgs`; `StyleSpec` mirrors it read-only.
- Theta ranges respect the snap presets (Full, Half, Custom); infinite traces declare stop policy in `TracePayload` (soft-stop default).
- Authoring IDs stay local to authoring; renderer consumes the compiled payload above.
