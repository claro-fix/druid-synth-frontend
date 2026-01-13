# User Tutorial: Recreating "Quad Shot" in the UI

Status: Draft / Tutorial  
Related: `quad_shot.rs` example in `south_north`  
Prerequisites: Fresh editor session (default canvas with no layers).

## Goal
Recreate the `quad_shot.rs` example—a 2×2 grid of four stylistically distinct variations of the same PF Synth shape—entirely in the web editor using the new multi-layer canvas architecture.

This tutorial validates: layer duplication, per-layer placement, per-layer style, WASM preview, backend refinement, and JSON export/import.

---

## Step 0: UI Layout Overview
When you open the editor, you'll see:
- **Left Panel (`LayerListPanel`)**: Currently empty; will list layers once added.
- **Right Panel (`PropertyPanel`)**: Shows global settings (canvas size, background) when no layer is selected.
- **Center (`CanvasViewport`)**: Empty canvas with tip text prompting you to add a layer.

## Step 1: Create the Base Layer
1.  In **`LayerListPanel`** (Left), click the **`+ Add Layer`** button in the toolbar.
2.  A new entry appears: **"Layer 1"** (default label). It is automatically selected (highlighted).
3.  **`PropertyPanel`** (Right) switches to "Layer Selected" mode, showing three collapsible sections:
    - **`ArgsSection`**: PF Synth parameters (Eα, Eβ, Yα, Yβ, V grid, Angular Intensity).
    - **`PlacementSection`**: X, Y, Size, Rotation.
    - **`StyleSection`**: Stroke, Fill, Blend, Z-index.

### Configure Base Geometry (Args)
4.  In **`ArgsSection`**:
    - Set **Granularity** dropdown to `25` (creates 25-point V grid).
    - Configure **V activators**: Use the activations grid to set a pattern. For the "Cara" pattern from `quad_shot.rs`, activate indices: 1, 3, 6, 12, 14, 16, 19, 21, 24 (or use any visually interesting sparse pattern).
    - Set **Eα** slider to `1.0` (11/11 if using granularity 11 snap).
    - Set **Eβ** slider to `1.0`.
    - Set **Yα** slider to `1.0`.
    - Set **Yβ** slider to `1.0`.
    - (These full-alpha values produce the complete contour.)

### Configure Base Placement
5.  In **`PlacementSection`**:
    - Set **Output Size** to `600` px.
    - Set **X Offset** to `-300` px.
    - Set **Y Offset** to `300` px.
    - Leave **Rotation** at `0` deg.
6.  **What happens now**: `CanvasStore` emits a change event → `RenderOrchestrator` analyzes complexity (c=1 → classified as "Light") → WASM render executes → Canvas updates within ~100ms showing final result.

## Step 2: Style the Top-Left Layer (Cyan Stroke)
7.  With **Layer 1** still selected, scroll to **`StyleSection`** in the Property Panel.
8.  **Stroke**:
    - Set **Width** slider to `2.0` px.
    - Click the **Stroke Color Picker** → choose a light cyan (e.g., RGB `#00D4D4` or Oklch L=0.75, C=0.14, H=195°).
9.  **Fill**:
    - Toggle **Fill** ON.
    - Click **Fill Color Picker** → choose a darker cyan with low alpha (e.g., RGBA `#00808080` or similar).
10. **Blend Mode**: Leave at `Normal` (default).
11. Canvas updates immediately (WASM preview). You should see a cyan-outlined shape in the top-left quadrant.

## Step 3: Duplicate and Position Three More Layers
Now we'll create the other three quadrants by duplicating Layer 1 and adjusting placement + style.

### Top Right (Green Analogous)
12. In **`LayerListPanel`**, click the **Duplicate** icon/button on **Layer 1**. A new layer **"Layer 1 Copy"** appears below Layer 1.
13. Select **"Layer 1 Copy"** (click its row).
14. In **`PlacementSection`**:
    - Set **X Offset** to `300` px (moves to right quadrant).
    - Leave **Y Offset** at `300` px (stays top).
15. In **`StyleSection`**:
    - Change **Stroke Color** to a green analogous to cyan (e.g., `#00D480` or Oklch H=160°).
    - Optionally set **Blend Mode** to `Screen` for a lightening effect.
16. Canvas updates: two shapes now visible (top-left cyan, top-right green).

### Bottom Left (Red/Orange Complement)
17. Duplicate **Layer 1** again (or duplicate "Layer 1 Copy"—doesn't matter, we'll adjust placement).
18. Select the new layer **"Layer 1 Copy 2"**.
19. In **`PlacementSection`**:
    - Set **X Offset** to `-300` px.
    - Set **Y Offset** to `-300` px (bottom-left quadrant).
20. In **`StyleSection`**:
    - Change **Stroke Color** to red/orange complement (e.g., `#FF6600` or Oklch H=40°).
    - Leave **Blend Mode** at `Normal` or `Add`.
21. Canvas updates: three shapes now visible.

### Bottom Right (Purple Split-Complementary)
22. Duplicate one more time.
23. Select the newest layer **"Layer 1 Copy 3"**.
24. In **`PlacementSection`**:
    - Set **X Offset** to `300` px.
    - Set **Y Offset** to `-300` px (bottom-right quadrant).
25. In **`StyleSection`**:
    - Change **Stroke Color** to purple (e.g., `#9933CC` or Oklch H=300°).
26. Canvas updates: all four shapes now visible in a 2×2 grid.

## Step 4: Adjust Global Canvas Settings
27. Click on the empty background area of **`LayerListPanel`** (or press `Esc`) to **deselect** all layers.
28. **`PropertyPanel`** switches to "Nothing Selected" mode, showing **`GlobalSettingsSection`**.
29. **Canvas Size**:
    - Set **Width** to `1400` px.
    - Set **Height** to `1400` px.
30. **Background Color**:
    - Click the color picker → choose dark navy blue (e.g., `#0b1020`).
31. Canvas re-renders with the new background and size. All four layers reposition within the larger frame.

## Step 5: Understand the Preview/Refine Flow
At this point, you're seeing a **WASM Preview**. Notice:
- A small badge in the top-right of `CanvasViewport` may show **"Preview"** or **"Preview (512 samples)"** if the orchestrator downsampled.
- **Status line** below the canvas shows something like: `"1400 px • Hybrid • 250 ms • Preview"`.

**What's happening under the hood**:
- **Complexity Analysis**: Orchestrator detected `c=1` → classified as "Light" (fast WASM-only path).
- **WASM Path**: Rendered all 4 layers in-browser, composed them, generated a PNG Blob, and created an Object URL.
- **Backend Path**: Not triggered for Light complexity renders. (Would trigger for Heavy renders with `c>1`, showing a downsampled WASM preview followed by backend full render.)

32. To force a **backend full render** (optional for this Light complexity case):
    - Toggle **"Force Backend Render"** in the Settings menu.
    - This bypasses the WASM-only path and always requests backend renders.
33. **If backend render is forced**: The canvas image may swap to the backend PNG (though quality difference should be minimal for c=1). Status line updates to `"1400 px • Backend • Ready"`.

## Step 6: Export and Save
34. Click **File > Export Canvas** (or button in the toolbar).
35. A file download is triggered: **`quad_shot_ui.json`** (or a name you choose).
36. This JSON file contains:
    - `version: "1.0"`
    - `entries: [...]` — all 4 layers with their complete `args`, `style`, `placement`.
    - `meta: { label: "Quad Shot", ... }`.

## Step 7: Reload and Verify
37. **Refresh the page** (or close and reopen the editor).
38. **Drag and drop** the `quad_shot_ui.json` file onto the editor window.
39. The `CanvasStore` deserializes the JSON, validates the schema version, loads all 4 layers, and triggers a fresh render.
40. **Expected result**: You see the exact same 2×2 grid composition, with all colors, positions, and styles preserved.

---

## What We Validated
- ✅ Layer creation and duplication (`CanvasStore.add_layer`, `CanvasStore.update_layer`).
- ✅ Per-layer `args`, `placement`, and `style` binding.
- ✅ Modular UI components (`ArgsSection`, `PlacementSection`, `StyleSection`, `LayerItem`).
- ✅ WASM preview rendering (fast feedback loop).
- ✅ Backend refinement (high-quality swap).
- ✅ JSON export/import with schema versioning.
- ✅ Multi-layer compositing in `south_north::canvas::Canvas`.

## Next Steps
- Try the **"Layer Stack Gradient"** showcase (5 layers, z-order, color ramp).
- Try the **"Theta Slice Trio"** showcase (advanced sampling, theta ranges).
- Experiment with **Blend Modes** (Add, Screen, Multiply) for visual effects.
- Use the **Audition** button (once audio feature ships) to hear the additive synth preview.
