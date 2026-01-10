# Implementation Prompt: Multi-Layer Canvas Architecture

**Role:** You are an expert Rust/WASM engineer implementing a major frontend upgrade for the PF Synth Preset Editor web application.

**Context:** This project is a Yew-based WASM application for editing and rendering PF Synth presets. You are implementing a shift from single-preset editing to multi-layer canvas composition with instant WASM previews, bringing the web UI to parity with the `south_north` rendering library's capabilities.

---

## Required Reading (In Order)

Before starting, read these documents in this exact order:

1. **`AGENTS.md`** (root) — Workflow, quality gates, task governance, core invariants
2. **`docs/design/01_data_model_and_io.md`** — JSON schema, CanvasDocument structure, I/O workflows
3. **`docs/design/02_wasm_render_pipeline.md`** — WASM compilation strategy, orchestrator refactor, CrunchMetric routing, auto-render policy
4. **`docs/design/03_ui_interaction_model.md`** — Component architecture, interaction flows, A11y
5. **`docs/design/04_user_tutorial_quad_shot.md`** — User acceptance test validating feature set
6. **`LLM_CONTEXT.md`** (root) — Quick reference for existing APIs and data shapes

---

## Implementation Scope

### In-Scope for This Batch
- ✅ Multi-layer canvas data model (`CanvasDocument`, `CanvasEntry`)
- ✅ WASM renderer bridge module (compile `south_north` without `prime_lut` feature)
- ✅ Orchestrator refactor (state-pulling → payload-driven with `CrunchMetric` routing)
- ✅ 8 modular UI components (CanvasStore, LayerListPanel, LayerItem, PropertyPanel, ArgsSection, PlacementSection, StyleSection, CanvasViewport)
- ✅ JSON import/export (file-based, no DB)
- ✅ Backend `/render_canvas` endpoint accepting `CanvasDocument`
- ✅ Hybrid preview flow (WASM Light renders, backend fallback for Heavy)

### Out-of-Scope (Deferred)
- ❌ Animation/slideshow builder UI
- ❌ Audio synthesis ("Audition" button delivered as greyed-out noop)
- ❌ Theta range/sampling mode controls (use defaults)
- ❌ Direct manipulation handles (resize/rotate via drag; use Property Panel inputs for now)
- ❌ Web Workers (WASM runs on main thread; cap at 512 samples for Heavy)

---

## Critical Implementation Constraints

### From AGENTS.md
1. **Determinism:** Rendering outputs depend only on `CanvasDocument` structure + size + settings; no wall-clock time in outputs.
2. **Memory hygiene:** Revoke object URLs on eviction using `web_sys::Url::revoke_object_url()`.
3. **Modular components:** No god components. Each component has single responsibility (see Doc 03 file structure).
4. **Quality gates:** 
   - Must pass: `cargo check --quiet` (workspace)
   - Must pass: `cargo test --quiet` (editor + shared + backend)
   - WASM preview: `trunk serve` (optionally `--features persist`)
   - Run: `scripts/check_banned_words.sh` (no "legacy" mentions)

### From Design Docs
5. **Data model DRY:** Consume `south_north` types directly (`StyleSpec`, `PlacementSpec`, `PfSynthArgs`). Do NOT mirror/duplicate structs.
6. **Binary complexity:** `CrunchMetric` has exactly 2 states: `Light` (c=1) and `Heavy { preview_samples: 512 }` (c>1).
7. **Monotonic request IDs:** Latest-wins pattern; drop stale results and revoke blob URLs.
8. **Default canvas size:** 1400×1400 px or device max viewport width (whichever smaller).
9. **Z-ordering:** Controlled by array position in `entries: Vec<CanvasEntry>` (drag-and-drop in UI), NOT a numeric property.
10. **Backend endpoint:** `/render_canvas` (not `/render_full`).

---

## Implementation Order (Recommended Phases)

### Phase 1: Dependencies and Data Model
**Goal:** Add `south_north` dependency to frontend with correct feature flags and define shared types.

**Current state:** WASM compilation already works (`cargo check --target wasm32-unknown-unknown -p pf-synth-preset-editor` passes). The `rug` dependency is NOT a blocker.

**Tasks:**
1. Add `south_north` to `pf-synth-preset-editor/Cargo.toml`:
   - `south_north = { path = "../south_north", default-features = false }`
   - **Critical:** Do NOT enable the `prime_lut` feature for WASM builds (only backend needs it)
2. Verify `south_north/Cargo.toml` already has `rug` as optional (it should per Doc 02 audit). If not, make it optional:
   - `rug = { version = "=1.27", optional = true }`
   - `prime_lut = ["dep:prime_lut", "dep:rug"]`
3. Add to `pf-synth-shared/src/lib.rs`:
   - `CanvasDocument` struct (see Doc 01)
   - `CanvasEntry` struct (consumes `south_north::pf_synth_core::PfSynthArgs`, `south_north::style::StyleSpec`, `south_north::style::PlacementSpec`)
   - `CanvasMeta` struct
   - Ensure all derive `Serialize`, `Deserialize`, `Clone`, `Debug`
4. Re-verify WASM compilation still works: `cargo check --target wasm32-unknown-unknown -p pf-synth-preset-editor`

**Validation:**
- `cargo check --target wasm32-unknown-unknown -p pf-synth-preset-editor` still passes
- `cargo check` passes for all crates (workspace-level)
- Frontend can import and use `south_north::pf_synth_core::PfSynthArgs` and related types

---

### Phase 2: WASM Renderer Bridge
**Goal:** Create `src/wasm_render.rs` module for client-side rendering.

**Tasks:**
1. Create `src/wasm_render.rs`:
   - `pub struct WasmPreviewResult { pub blob_url: String, pub metrics: RenderMetrics }`
   - `pub fn render_preview_wasm(doc: &CanvasDocument, size_px: (usize, usize)) -> Result<WasmPreviewResult, String>`
   - Internals: Convert `CanvasDocument` → `south_north::canvas::Canvas`, render to `Frame`, encode to PNG Blob, create Object URL
2. Add PNG encoding dependency if needed (check if `image` crate is already available, or use Canvas API via `web_sys`)
3. Handle Heavy complexity: downsample to 512 samples by modifying `args.granularity` before render

**Validation:**
- Can render a single-layer `CanvasDocument` and get a valid `blob:` URL
- Test in browser console: URL loads as valid PNG

---

### Phase 3: Orchestrator Refactor
**Goal:** Replace state-pulling pattern with payload-driven `RenderOrchestrator`.

**Tasks:**
1. Define in `src/render_orchestrator.rs` (or new `src/render_orchestrator/types.rs`):
   - `pub struct RenderPayload { pub doc: CanvasDocument, pub size_px: (usize, usize) }`
   - `pub enum CrunchMetric { Light, Heavy { preview_samples: usize } }`
2. Implement `fn analyze_complexity(doc: &CanvasDocument) -> CrunchMetric` (see Doc 02)
3. Refactor `RenderOrchestrator::request_render()`:
   - Accept `RenderPayload` instead of pulling from `UseStateHandle`
   - Assign monotonic `req_id`
   - Auto-route based on `CrunchMetric`: Light → WASM only, Heavy → WASM preview + backend fetch (no user-facing mode dropdown)
   - Keep debounce at 250 ms so renders auto-fire after input quiets
4. Implement stale result dropping in result handlers (check `result.req_id >= self.current_req_id`)
5. Revoke old blob URLs before swapping new ones

**Validation:**
- Sequential rapid edits result in only the latest render being displayed
- Object URLs are properly cleaned up (check DevTools Memory tab)

---

### Phase 4: CanvasStore Context Provider
**Goal:** Create Yew context for managing `CanvasDocument` state.

**Tasks:**
1. Create `src/components/canvas_store.rs`:
   - `pub struct CanvasStore { doc: UseStateHandle<CanvasDocument>, selected_layer_id: UseStateHandle<Option<String>> }`
   - Methods: `add_layer()`, `update_layer(id, diff)`, `delete_layer(id)`, `reorder_layers(from, to)`, `select_layer(id)`, `deselect()`, `to_payload() -> RenderPayload`
2. Create context provider component `<CanvasStoreProvider>`
3. Create hook `pub fn use_canvas_store() -> CanvasStore`
4. Wire context into app root (wrap existing `<App>` or `<SplitLayout>`)

**Validation:**
- Can add/remove layers programmatically
- `selected_layer_id` updates trigger Property Panel re-render

---

### Phase 5: UI Components (Modular Architecture)
**Goal:** Implement 8 focused components per Doc 03 structure.

**File structure:** (create these files in `src/components/`)
```
canvas_store.rs         # (already done in Phase 4)
layer_list_panel.rs     # Left sidebar container
layer_item.rs           # Reusable layer row
property_panel.rs       # Right sidebar container
args_section.rs         # PF Synth parameter sliders
placement_section.rs    # X/Y/Size/Rotation controls
style_section.rs        # Stroke/Fill/Blend controls
canvas_viewport.rs      # Center canvas display
```

**Tasks for each:**
1. **`LayerListPanel`**: Toolbar ("+ Add Layer", "Duplicate"), scrollable list rendering `LayerItem` per entry, drag-and-drop reordering (use `web_sys` Drag API or existing virtualization helpers)
2. **`LayerItem`**: Props `entry`, `selected`, `on_select`, `on_visibility_toggle`, `on_reorder`. Sub-components: VisibilityToggle (eye icon), DragHandle, LayerLabel (editable on double-click), AuditionButton (greyed-out/disabled, noop onclick)
3. **`PropertyPanel`**: Conditional render based on `use_canvas_store().selected_layer_id`:
   - None → `GlobalSettingsSection` (canvas size, background)
   - Some(id) → `ArgsSection` + `PlacementSection` + `StyleSection`
4. **`ArgsSection`**: Wrap existing PF Synth sliders (reuse `ActivationsGrid`, Eα/Eβ/Yα/Yβ sliders). On change → `canvas_store.update_layer(id, { args: ... })`
5. **`PlacementSection`**: Number inputs for X/Y/Size/Rotation. Quick action buttons: "Center" (set X=0, Y=0), "Fit" (auto-size to canvas)
6. **`StyleSection`**: Color pickers (stroke/fill), width slider, blend mode dropdown, fill toggle
7. **`CanvasViewport`**: `<img src={latest_blob_url}>`, pan/zoom controls (optional: defer to existing viewport logic), preview badge overlay ("Preview (512 samples)" or "Rendering…")

**Validation:**
- Can add a layer via "+ Add Layer" button → layer appears in list
- Selecting layer → Property Panel shows that layer's properties
- Editing Eα slider → canvas re-renders within ~100ms
- Drag-and-drop reorder → render order changes

---

### Phase 6: JSON Import/Export
**Goal:** File-based I/O workflows per Doc 01.

**Tasks:**
1. **Export:** Add "Download Canvas" button (toolbar or File menu):
   - Serialize `canvas_store.doc` to JSON
   - Trigger browser download via `web_sys::Url::create_object_url()` + `<a download>` click
2. **Import:** Add "Open Canvas" button + drag-and-drop handler:
   - Read JSON file via `FileReader`
   - Validate schema `version` (reject if > "1.0")
   - Parse to `CanvasDocument`
   - Call `canvas_store.load_document(doc)`
3. **PfSynthPreset compatibility:** If imported JSON has `PfSynthPreset` shape (no `entries` field), convert to single-entry `CanvasDocument`

**Validation:**
- Export quad_shot composition → download `quad_shot.json`
- Refresh page → drag-and-drop `quad_shot.json` → composition restored exactly

---

### Phase 7: Backend Endpoint
**Goal:** Add `/render_canvas` to `pf-synth-backend`.

**Tasks:**
1. Add route in `pf-synth-backend/src/main.rs`:
   - `POST /render_canvas` accepting `Json<CanvasDocument>`
   - Handler: deserialize → build `south_north::canvas::Canvas` → render to PNG bytes → return `Response::builder().body(bytes)`
2. Use `south_north` with `prime_lut` feature enabled (backend is native, can use `rug`)
3. Handle errors gracefully (400 for invalid JSON, 500 for render failures)

**Validation:**
- `curl -X POST http://localhost:8080/render_canvas -H "Content-Type: application/json" -d @quad_shot.json` → returns PNG
- Check PNG dimensions match `CanvasDocument` size

---

### Phase 8: Integration and Polish
**Goal:** Wire all pieces together and validate end-to-end flows.

**Tasks:**
1. Ensure orchestrator auto-routes: WASM renderer for Light, backend swap for Heavy (no manual mode control)
2. Add status line display: "1400 px • Light • 100 ms • Ready"
4. Test all showcase scenarios from Doc 03/04:
   - Layer Stack Gradient (5 layers, z-order)
   - Warhol Quad Shot (4 layers, placement grid)
5. A11y pass: Focus management, keyboard shortcuts (Arrow keys nudge, +/- scale, [/] rotate)

**Validation:**
- Complete Doc 04 tutorial from scratch → export → reimport → matches exactly
- No console errors, no memory leaks (run for 5+ minutes with rapid edits)
- `cargo test` passes (add basic tests for `analyze_complexity`, `CanvasStore` methods)

---

## Testing Strategy

### Unit Tests
- `analyze_complexity()` returns `Light` for c=1, `Heavy` for c>1
- `CanvasStore::add_layer()` increments entries length
- `CanvasStore::reorder_layers()` swaps indices correctly

### Integration Tests (Manual, via `trunk serve`)
- Complete Doc 04 tutorial
- Rapid slider changes → only latest render shown
- Export → reload page → import → exact match
- Backend fallback when c>1

### WASM Tests (if time permits)
- Use `tests_wasm/` harness to test WASM renderer blob generation

---

## Common Pitfalls to Avoid

1. **Circular dependencies:** `CanvasStore` should NOT import `RenderOrchestrator`; components call orchestrator via callback props
2. **State scatter:** Keep `CanvasDocument` as single source of truth in `CanvasStore`; don't duplicate layer state in individual components
3. **Premature optimization:** Don't add Web Workers yet; validate correctness first
4. **Breaking existing features:** The single-preset "Easel" tab should still work (compat layer: treat as 1-entry CanvasDocument)
5. **Object URL leaks:** ALWAYS call `revoke_object_url()` before replacing or on component unmount

---

## Definition of Done

- ✅ All quality gates pass (build, tests, banned words check)
- ✅ Can complete Doc 04 tutorial without errors
- ✅ Export/import round-trip preserves exact state
- ✅ WASM renders appear within <100ms for Light complexity
- ✅ Backend renders complete for Heavy complexity
- ✅ No memory leaks after 5 minutes of rapid edits
- ✅ Code follows modular component structure (no god components)
- ✅ A11y: Keyboard navigation works, focus states visible

---

## Resources

- **Existing code patterns:** Study `src/components/activations_grid.rs` for Yew patterns, `src/render_orchestrator.rs` for current orchestrator (to be refactored)
- **south_north examples:** See `south_north/examples/quad_shot.rs` for reference Canvas API usage
- **WASM interop:** Check `src/web_test_harness.rs` for existing WASM/JS bridge patterns

---

## Final Notes

- **Incremental commits:** Commit after each phase (e.g., "Phase 1: Add south_north dependency to frontend")
- **Ask clarifying questions:** If design docs are ambiguous, ask before implementing
- **Favor clarity over cleverness:** Modular, readable code > micro-optimizations
- **Document decisions:** If you deviate from design docs, add a comment explaining why

**Good luck! Remember: Desmos-like responsiveness is the north star. Users should see instant feedback (<100ms) for every interaction.**
