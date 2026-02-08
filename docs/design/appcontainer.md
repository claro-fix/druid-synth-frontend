- # AppContainer / Preset Context — Global UI state registry

Purpose
- Record the global application state and the recommended Context/Provider shape that will replace the previous `SplitLayout` ownership for growth-related UI. This document lists the canonical state keys, their types, responsibilities, invariants, and a migration plan so the UI components can be migrated to a single `AppContainer`/`PresetContext` provider.

Scope
- Describe only front-end in-memory state that previously lived under `SplitLayout` or was passed down the rail. Do not change backend shapes or add persistence keys here; if persistence is required it must remain behind the `persist` feature and use the `pfse:` namespacing described elsewhere.

Design goals
- Single authoritative source for `preset` and related render/size state.
- Minimal API surface for children: read props and commit via centralized commit callbacks.
- Reuse existing validators, the `set_pair` mutation pattern and the 250ms debounced render scheduler (`schedule_render`).
- Preserve existing `id` and `data-testid` hooks to minimize test churn.

## Repository audit — findings

- The codebase already models CanvasDocuments with multiple entries and per-layer metadata:
	- `CanvasStore` exposes a `CanvasDocument` and `metas` for layer metadata: [src/components/canvas_store.rs](src/components/canvas_store.rs).
	- Layers are listed/managed by `LayerList` / `LayerInspector`: [src/components/layer_list.rs](src/components/layer_list.rs).
	- The renderer builds per-preset render layers via `south_north::pf_synth::core::build_layers_for_preset`: [south_north/src/pf_synth/core.rs](south_north/src/pf_synth/core.rs).

- The render orchestrator accepts full `CanvasDocument` payloads and expands traces:
	- `build_canvas_document` composes `PfSynthArgs` from a `PfSynthPreset` (reads `preset.yarn.*` and `preset.evolution.*`): [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs).
	- `expand_traces` applies activations, visibility, and replicator duplication before rendering: [src/render_orchestrator/payload.rs](src/render_orchestrator/payload.rs).
	- `OrchestratorService` exposes `set_radius_params`, `set_size`, snapshot hooks and activation handles used by UI: [src/render_orchestrator/service.rs](src/render_orchestrator/service.rs).

- Editor surface is still single‑preset today:
	- `SplitLayout` creates a single `preset` `UseStateHandle` and passes it down the rail: [src/components/split_layout.rs](src/components/split_layout.rs).
	- `PfSynthParamsPanel` mutates that single `preset` and contains the canonical `set_pair` + `schedule_render` behaviour we must extract: [src/components/pfsynth_params_panel.rs](src/components/pfsynth_params_panel.rs).

- Implication: the underlying model supports "CanvasStore → Layers → Traces" cardinality, but the editor-level controls remain single-preset. Implementing per-layer editing requires a migration (see Migration plan below): extract `set_pair`/`schedule_render`, introduce `PresetContext`/`AppContainer` with a `LayerRegistry`, and make panel inputs layer-scoped (IDs/testids).

Global state keys (proposed registry)
- `layers` / `layer_registry` (type: `UseStateHandle<HashMap<LayerId, LayerState>>`)
	- Description: authoritative registry of editable layers. Each `LayerState` contains the per-layer `preset` and per-layer render metadata. Prefer updating a layer via the provider commit APIs rather than mutating entries in-place.

- `active_layer_id` (type: `UseStateHandle<Option<LayerId>>`)
	- Description: the currently focused/selected layer for single-layer editing flows. Consumers may render many layer editors, but UI focus and single-edit shortcuts should consult this id.

- `render_dispatcher` / `render_trigger` (type: `Callback<crate::render_dispatcher::RenderRequest>` or via `use_render_dispatcher()`)
	- Description: global entry point for queuing `RenderRequest`s. Commit callbacks should call a per-layer `schedule_render(layer_id)` which ultimately emits through this dispatcher.

- `orchestrator_handle` (type: `OrchestratorService` or wrapper handle)
	- Description: global orchestrator service used for applying size/radius settings, obtaining snapshots, and exposing activations/muted handles when available.

- `ui_flags` (generic list)
	- Description: small global UI booleans or mode flags (e.g., `include_label`, `recent_enabled`, `show_preview`) — list them near the UI surface rather than exhaustively enumerating here.

- Derived / UI-only state
	- Description: prefer per-layer derived fields (e.g., `last_render_hash`, `last_render_ts`) stored inside `LayerState`; keep only truly global, ephemeral diagnostics at the top level.

Provider API (recommended)
 - Provider name: `PresetContext` or `AppContainer`.
 - Exposed struct (conceptual):

```rust
pub struct AppContainerState {
		pub preset: UseStateHandle<pf_synth_shared::PfSynthPreset>,
		pub render_dispatcher: Callback<RenderRequest>,
		pub r_scale_px: UseStateHandle<f64>,
		pub scale_px_state: UseStateHandle<u32>,
		pub width_px_state: UseStateHandle<u32>,
		pub height_px_state: UseStateHandle<u32>,
		pub commit_evolution: Callback<(f64,f64)>,
		pub commit_yarn: Callback<(f64,f64)>,
		pub commit_c: Callback<u32>,
		pub schedule_render: Callback<()>,
		pub orchestrator: OrchestratorService,
}
```

Context provider usage (Yew)

```rust
html! {
	<ContextProvider<AppContainerState> context={app_container.clone()}>
		{ for children }
	</ContextProvider<AppContainerState>>
}
```

Commit API contract
- `commit_evolution(alpha: f64, beta: f64)`
	- Validate values (range `[0.0, 1.0]`), optionally normalize using `StructuralSkeleton::unit_rectifier()` if wrap/normalization is required, then update `preset` with `preset.set(new_p)` and call `schedule_render()`.

- `commit_yarn(alpha: f64, beta: f64)`
	- Same pattern, but range `[0.0, 2.0]`.

- `commit_c(value: u32)`
	- Validate with `validate_c`; on success update `preset.c` and call `schedule_render()`.


# AppContainer / Preset Context — Global & Per‑Layer UI state registry

Purpose
- Record the recommended Context/Provider shape for growth-related UI and explicitly model multi‑layer usage: each layer is an independent instance of a `PfSynthPreset` with its own sizing and intensity. This document lists the canonical per‑layer state, global singletons, API shapes, invariants, and a migration plan so components can migrate cleanly from `SplitLayout` to an `AppContainer` / `PresetContext` provider.

Scope
- Describe only front-end in-memory state that previously lived under `SplitLayout` or was passed down the rail. Do not change backend shapes or add persistence keys here; persistence remains behind the `persist` feature and uses `pfse:` namespacing.

Design goals
- Per‑layer authoritative state: allow many stacked presets (layers), each independent and addressable by `LayerId`.
- Minimal, stable API: children receive values and call commit callbacks that include a `LayerId` to identify which layer to update.
- Reuse: canonical validators, the `set_pair` mutation pattern and the 250ms debounced render scheduler (`schedule_render`) are reused, not duplicated.
- Preserve test hooks where practical, but avoid duplicate DOM `id`s when multiple layers are present (use layer-scoped testids or suffixed ids).

Layer‑scoped state (proposed registry)
- Each visual layer is an independent instance of the UI and preset. Model with:

```rust
pub type LayerId = String; // or a newtype / UUID

pub struct LayerState {
		pub id: LayerId,
		pub preset: pf_synth_shared::PfSynthPreset,
		pub r_scale_px: f64,
		pub scale_px: u32,
		pub width_px: u32,
		pub height_px: u32,
		pub c: u32, // intensity
		pub activations: ActivationsCollection,
		pub muted: bool,
		pub last_render_hash: Option<String>,
		pub last_render_ts: Option<u64>,
}

// AppContainer holds a registry of layers keyed by LayerId
pub type LayerRegistry = HashMap<LayerId, LayerState>;
```

- Rationale: `r_scale_px`, `width_px`, `height_px`, and `c` are per‑layer concerns because each layer can be rendered at different scales and intensities and stacked together. A single global scalar would be a design bottleneck.

Global singletons
- `render_dispatcher` / `render_trigger` (type: `Callback<RenderRequest>` or global `RenderDispatcher` hook)
	- Entry point for queuing `RenderRequest`s. Remains global; commit callbacks include `LayerId` so the dispatcher can assemble layer‑specific `CanvasDocument` payloads.

- `orchestrator_handle` (type: `OrchestratorService` or wrapper)
	- Global service for scheduling renders and applying orchestrator-level operations. It consumes layer-scoped payloads constructed via `build_canvas_document` per `LayerId`.

Provider API (recommended, layer-aware)
- Provider name: `PresetContext` or `AppContainer`.
- Conceptual exposed shape (simplified):

```rust
pub struct AppContainerState {
		pub layers: UseStateHandle<LayerRegistry>,
		pub render_dispatcher: Callback<RenderRequest>,
		pub orchestrator: OrchestratorService,

		// Layer lifecycle
		pub create_layer: Callback<(LayerId, pf_synth_shared::PfSynthPreset)>,
		pub remove_layer: Callback<LayerId>,

		// Per-layer commit APIs
		pub commit_evolution: Callback<(LayerId, f64, f64)>,
		pub commit_yarn: Callback<(LayerId, f64, f64)>,
		pub commit_c: Callback<(LayerId, u32)>,
		pub commit_scale: Callback<(LayerId, u32)>,

		// Helpers
		pub schedule_render: Callback<(LayerId)>,
}
```

Context provider usage (Yew)

```rust
html! {
	<ContextProvider<AppContainerState> context={app_container.clone()}>
		{ for children }
	</ContextProvider<AppContainerState>>
}
```

Commit API contract (layer-aware)
- `commit_evolution(layer_id: LayerId, alpha: f64, beta: f64)`
	- Validate values (range `[0.0, 1.0]`), optionally normalize using `StructuralSkeleton::unit_rectifier()`, update the `LayerState`'s `preset`, call `layers.set(...)`/`preset.set(...)` and call `schedule_render(layer_id)`.

- `commit_yarn(layer_id: LayerId, alpha: f64, beta: f64)`
	- Same pattern, but range `[0.0, 2.0]`.

- `commit_c(layer_id: LayerId, value: u32)`
	- Validate with `validate_c`; on success update that layer's `c` and call `schedule_render(layer_id)`.

- `commit_scale(layer_id: LayerId, px: u32)`
	- Use `validate_scale` and then call `OrchestratorService::set_size`/`set_radius_params` with the layer-specific values where appropriate.

Key validators and helpers to reuse (explicit)
- `src/validation.rs` — `validate_c`, `validate_scale_px`, `validate_theta_domain`
- `src/scale_validation.rs` — `validate_scale`, `SCALE_MIN`, `SCALE_MAX`
- `src/components/discrete_number_slider.rs` — `DiscreteNumberSlider`, `quantize_value`, `percent_for_index` (use this molecule in `EvolutionPanel` & `YarnPanel`)
- `src/components/pfsynth_params_panel.rs` — source of truth for the original `set_pair` and `schedule_render` behaviour; extract or proxy this logic (adapted to accept `LayerId`) rather than duplicating it.
- `src/render_orchestrator/payload.rs` — `build_canvas_document` should accept a `LayerId`/`LayerState` and build payloads accordingly.
- `src/render_orchestrator/service.rs` — `OrchestratorService::set_radius_params`, `set_size` (invoke per-layer)
- `src/core.rs` — `StructuralSkeleton::unit_validator()` / `unit_rectifier()` and domain constants `R_BIAS_PX`, `SD` etc.

DOM ids & test hooks
- Important: DOM `id` attributes must be unique. When rendering multiple layer UIs concurrently, avoid duplicating static ids like `p-e-a`. Use layer-scoped ids or prefer `data-testid` attributes that include the `LayerId` (e.g., `data-testid="panel-yarn-{layer_id}-y-a-slider"`). Tests should assert on these suffixed testids instead of static ids when multi-layer scenarios are exercised.

UI contracts & invariants
- Debounce interval: 250ms per-layer. `schedule_render(layer_id)` should debounce independently per-layer to avoid cross-layer interference.
- No side effects for `persist` feature off: provider getters should return None or no-ops unless `persist` is enabled.

Migration plan (SplitLayout → AppContainer with layers)
1. Add `PresetContext` with a thin adapter that proxies to current owners (no state move yet). Provide `layers` registry and layer lifecycle APIs.
2. Implement `GrowthPanelGroup` as a consumer of `PresetContext`. It should render per-layer children (either one active layer or multiple layer editors) and pass `LayerId` into child props.
3. Extract `set_pair` + `schedule_render` into `src/components/growth_updater.rs` adapted to accept `LayerId` so commits update the correct `LayerState`.
4. Replace children code to use `DiscreteNumberSlider` and call `commit_*` with the `LayerId` on `on_commit` only.
5. Run unit + wasm tests in single-layer and multi-layer modes; verify `data-testid` parity and per-layer debounce behaviour.
6. Remove `PfSynthParamsPanel` once parity is confirmed and optionally move authoritative `preset` ownership entirely into `PresetContext`.

Testing & QA checklist for the provider
- Provider unit tests should verify:
	- `commit_*` updates only the specified `LayerId`'s state.
	- `schedule_render(layer_id)` is called after commit (use a test hook or spy on the dispatcher) and debounce is independent per-layer.
	- Invalid values are rejected and surface the same toast messages as the current code.
- Integration/WASM tests should exercise multi-layer scenarios (two or more layers mounted) and assert UI isolation and correct render payload composition.

Notes & caveats
- Keep changes additive. During migration, render both the legacy `PfSynthParamsPanel` and the new per-layer panels for QA rather than replacing in-place.
- If multiple layers are edited simultaneously, ensure the orchestrator and any caches are keyed by `LayerId` to avoid collision.

Next steps
- Implement `src/context/preset_context.rs` (Context provider) with the `LayerRegistry` API and `src/components/growth_panel_group.rs` (parent group) as thin adapters that forward to current owners.
- Implement the three panels (`evolution_panel.rs`, `yarn_panel.rs`, `sizing_panel.rs`) to consume the context and call `commit_*` callbacks with `LayerId`.

Document history
- Created 2026-02-07 by agentic editing session to capture migration plan and canonical AppContainer state.


````

