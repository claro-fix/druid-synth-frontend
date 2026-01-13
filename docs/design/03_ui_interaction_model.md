# UI Interaction Model

Status: Draft (wire to current UI shells)
Related: `docs/ui_canvas_render_spec.md`, `src/components/split_layout.rs`, `src/components/render_export_cluster.rs`

## Overview
This document defines how users interact with the new multi-layer canvas system. It shifts the UX from "Parametric Form Editing" to "Composer/Canvas Editing."

## 1. Component Architecture (Modular Breakdown)

### State Management Layer
- **`CanvasStore` (Yew context provider)**: Owns `CanvasDocument` + `LayerMeta` (id/label/visible). Methods: `add_layer()`, `update_layer(id, diff)`, `delete_layer(id)`, `reorder_layers(from, to)`, `select_layer(id)`, `deselect()`.
- Change propagation: after any mutation, CanvasStore must emit the updated doc (with entries already expanded via FX rail) to the orchestrator: `RenderTrigger::SettingsChanged` with `RenderPayload { doc, size, include_label }`. Debounce remains 250 ms in orchestrator.

### UI Components (Composable, Single-Responsibility)

#### A. Layer List Panel (Left/Sidebar)
- **`LayerListPanel`** (container): Renders toolbar ("+ Add Layer", "Duplicate") + scrollable list.
- **`LayerItem`** (reusable row component): Displays one `CanvasEntry`.
  - Props: `entry: CanvasEntry`, `selected: bool`, `on_select`, `on_visibility_toggle`, `on_reorder`.
  - **Sub-components:**
    - `VisibilityToggle`: Eye icon button.
    - `DragHandle`: Drag affordance for reordering.
    - `LayerLabel`: Editable text (double-click to edit).
    - `AuditionButton`: Speaker icon button (rendered greyed-out/disabled in initial implementation; noop on click; will be enabled when audio integration ships in deferred batch).

#### B. Property Panel (Right/Sidebar)
- **`PropertyPanel`** (container): Renders context-sensitive sections.
  - **When nothing selected:**
    - `GlobalSettingsSection`: Canvas size, background color, global palette.
  - **When layer selected:**
    - `ArgsSection`: PF Synth sliders (Eα, Eβ, Yα, Yβ, V grid, Angular Intensity, stroke type/width).
    - `PlacementSection`: X/Y/Size/Rotation inputs + quick-action buttons ("Center", "Fit").
    - `StyleSection`: Stroke (linked to Args stroke), Fill, Blend.
    - `FXChainSection`: Per-layer FX rail (replaces thumbstrip when sidebar open). Always starts with a single Replicator (not removable), followed by optional FX boxes. Effects apply per replica in order (effect[k][j]). When sidebar is closed, the rail collapses and thumbstrips show (desktop); on mobile, the rail stays in the bottom dock.

**Note on Z-ordering:** Layer stacking order is controlled via drag-and-drop in the `LayerListPanel`, not as a numeric property. Array position in `CanvasDocument.entries` determines render order (index 0 = back, index N = top).

#### C. Canvas Display (Center)
- **`CanvasViewport`**: Renders the composited image with pan/zoom controls.
  - Consumes orchestrator snapshot (object_url, loading, preview badge state).
  - Badges:
    - "Rendering…" while any path is in-flight.
    - "Preview (512 samples)" when a WASM preview is displayed and backend is pending.
    - No badge when a final image (WASM light or backend) is current.

### Component File Structure
```
src/components/
  canvas_store.rs         # State context provider
  layer_list_panel.rs     # Left panel container
  layer_item.rs           # Individual layer row
  property_panel.rs       # Right panel container  
  args_section.rs         # PF Synth parameter sliders
  placement_section.rs    # X/Y/Size/Rotation controls
  style_section.rs        # Stroke/Fill/Blend controls
  canvas_viewport.rs      # Center canvas display
```

## 2. Interaction Details

### Render triggers and placement
- Manual render control lives in `RenderExportCluster` on the Export page; it calls `RenderTrigger::ExplicitUserRequest`.
- Auto policies fire `RenderTrigger::SettingsChanged` automatically from CanvasStore changes. Manual policy leaves the button enabled; other policies disable it.
- Keyboard shortcut `Ctrl/Cmd+Enter` always triggers `RenderTrigger::ExplicitUserRequest` (SplitLayout wiring).
- Force-backend toggle (Settings) routes renders to backend; the button label stays "Render" but status text/badges reflect preview/final as described above.

### The Canvas (Center) — Viewport Controls
*   **Interaction:**
    *   Mouse Wheel: Zoom the *Viewport* (not the canvas content).
    *   Ctrl + Drag: Pan the *Viewport*.
    *   (Future Phase): Direct manipulation handles on rendered images (resize/rotate overlay). For Phase 1, we rely on the Property Panel inputs.

## 3. Interaction Flows

### Adding a Layer
*   User clicks "+ Add Layer".
*   A new default `CanvasEntry` is pushed to `CanvasDocument.entries`.
*   Ideally, duplicates the currently selected layer (if any) or defaults to a basic circle.

### Transforming (Keyboard)
When a layer is selected:
*   `Arrow Keys`: Nudge X/Y offset by 1px (Shift+Arrow = 10px).
*   `[/]`: Rotate -/+ 15 deg.
*   `+/-`: Scale +/- 10%.

### Z-Ordering
*   Entries are rendered logical order (index 0 = back).
*   Layer List represents this stack (Top of list = Top layer).

## 4. Accessibility (A11y)
*   **Focus Management:** When selecting a layer in the list, focus should arguably move to the first input in the Property Panel (or stay on list item for navigation).
*   **Announcements:** Changing Z-order announces "Moved layer 'Circle' to position 3 of 5."
*   **High Contrast:** Selection states in the list must clearly distinguish valid/muted/selected rows.

## 5. Test Scenarios (Showcases)

### Scenario A: Layer Stack Gradient
Goal: Validate Z-order and simple property binding.
1.  User adds 5 layers.
2.  Sets V=[1,0,0], [0,1,0]... for each.
3.  Sets colors Red -> Blue.
4.  User drags Layer 1 to changes its Z. Expected: Color rendering order changes instantly.

### Scenario B: Warhol Quad (Grid)
Goal: Validate Placement offsets.
1.  Create 1 layer. Set Style.
2.  Duplicate x3.
3.  Select Layer 1: Set Offset (-400, 400).
4.  Select Layer 2: Set Offset (400, 400).
5.  ... Repeat.
6.  Result: 4 identical shapes providing a grid composition.
