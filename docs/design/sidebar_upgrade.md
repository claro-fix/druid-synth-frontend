# Sidebar/FX Upgrade Task (Engineer-Oriented)

## Objective
Implement the sidebar/FX authoring model with trace-first data, mandatory Replicator, and render/export fed by authored traces and FX chains.

## Big-picture stages
1) **Data model: traces + FX chain** — add per-layer trace structs (1-based IDs only) and a layer-local FX chain with mandatory Replicator at index 0; serialize/persist.
2) **Authoring UI: real traces** — replace placeholder tabs with real trace tabs; add per-trace subcards (theta, mode, shading/fill); enforce at least one trace; numbered labels only.
3) **FX rail wiring** — bind rail to layer FX chain (Replicator live, no close); add insert/reorder via buttons; enforce single Replicator at head; round-trip state.
4) **Render pipeline integration** — compile traces + FX chain into render payload; implement “sum traces laterally, then FX, then layer stack vertically”; add fixture/export hook (Exhibit A) to validate.
5) **Persistence & defaults** — seed new layers with default trace + identity FX chain; enforce K < 1 → 1.
6) **UX/accessibility polish** — numbered tabs, aria labels, focus rings; mobile horizontal scroll for tabs/FX; consistent rail-card styling.

## Work plan with file touchpoints

- Add `TraceState` (id: u32, theta start/end, render mode, shading preset enum, fill on/off) and `FxBoxState` (enum with Replicator {k, ghost, bypass} plus placeholder variants for future FX) in new files `src/model/trace.rs` and `src/model/fx.rs`.
- Extend `LayerMeta` with `traces: Vec<TraceState>` and `fx_chain: Vec<FxBoxState>`; defaults create one trace and an identity Replicator.
- Update `src/components/canvas_store.rs` and `src/app_provider.rs` so add/duplicate/delete operations copy traces and fx_chain alongside entries/metas; remove the `echo_layers` callback and EchoSpec plumbing (deprecated in favor of FX chain).
- Replace `CanvasDocument` usage with a new `CanvasPayload` (render-ready) struct in `pf-synth-shared`, carrying layers, traces, fx_chain, placement, and style. Update orchestrator to consume `CanvasPayload` directly (no adapter).

### 2) Authoring UI (traces)
- `src/components/layer_list.rs`: render trace tabs from `LayerMeta.traces`; labels are `Trace {ordinal}` only. Implement add trace (append with next ordinal), duplicate trace (clone selected), delete trace (blocked when len == 1). Remove custom names from traces.
- `src/components/layer_inspector.rs`: add per-trace subcards. Trace selector drives which trace edits apply. Fields to wire: theta preset chips (Full/Half/Custom), start/end inputs, render mode (stroke/points), shading preset dropdown, fill toggle. Persist edits into `LayerMeta.traces[idx]`. Keep at least one trace; delete button hidden/disabled when only one.
- use the existing thetadomain dropdown menu for preconfigured conventional theta ranges. THe default value is -SD..SD, the first dropdown option. It also supports custom for manual override to any monotonically increasing theta pair.

### 3) FX rail wiring
- `src/components/effect_rail.rs`: source data from `LayerMeta.fx_chain`. Make Replicator head editable (K stepper, numeric input, ghost toggle, bypass), no close. Add insert buttons between boxes and at tail, plus left/right reorder buttons on focus per box. Enforce single Replicator at index 0 (prevent insert or repositioning of Replicator elsewhere).
- Add callbacks to mutate `fx_chain` in store/context; persist to state and serialization. Placeholder FX boxes can be “No-op FX” variants but must round-trip.
- Update `style/components/effect_rail.css` if needed to accommodate reorder buttons and disabled close on Replicator.

### 4) Render pipeline integration
- Create an authoring-to-render compiler (e.g. `src/render_orchestrator/payload_trace.rs`):
	1. For each layer, expand its `traces` into sampled geometry (respect render mode).
	2. Sum traces laterally to form the layer input set.
	3. Apply FX chain: Replicator expands to K virtual traces (respect ghost/bypass); subsequent FX mutate traces in order.
	4. Apply placement/post-xform, then layer blend/visibility.
- Plug compiler into orchestrator/export so rendered preview and downloads use authored traces/fx_chain instead of `args.v` length heuristics, producing `CanvasPayload` for render/export.
- Add Exhibit A fixture (examples/exhibit_a.rs or JSON) compiled via the new payload path to validate output.

### 5) Persistence & defaults
- Defaults: new layers start with `[TraceState::default()]` and `[FxBoxState::Replicator { k:1, ghost:false, bypass:false }]`; enforce K >= 1.
- `src/app_provider.rs`, `src/components/canvas_store.rs`: ensure add/dup/delete propagate traces and fx_chain. Duplicates preserve trace/fx values.

### 6) UX/accessibility
- Add aria labels to trace tabs, add/dup/del trace buttons, FX reorder and bypass controls; keep `aria-pressed` on toggles; ensure focus-visible styles apply.
- Confirm horizontal scroll behavior for tabs and FX rail on narrow widths; no drag/drop; reorder strictly via buttons.
- Keep rail-card spacing/tokens aligned with `style/components/gallery_rail.css` (no nested cards inside rail sections).

## Acceptance checklist
- Traces are real data (1-based IDs, no free-form names), persisted, and rendered; layer stats use trace count from model.
- Per-trace theta/mode/shading/fill editors exist; at least one trace enforced; add/dup/delete works.
- FX rail edits mutate stored FX chain; single Replicator at head enforced; state round-trips through persistence.
- Render/export compiles authored traces + FX into payload and honors lateral trace sum then vertical layer stack.
- Accessibility: tabs/buttons labeled; keyboard reorder works; focus-visible present.
