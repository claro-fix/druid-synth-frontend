# Data Model and I/O Strategy

Status: Draft
Related: `docs/ui_canvas_render_spec.md`

## Overview
Moving from a single-preset model to a multi-layer composite canvas requires a new source of truth (`CanvasDocument`) and a standardized file I/O contract. The UI now builds its own higher-level models (layers, traces, FX chain with a single Replicator at the head) and then compiles them into the shared `CanvasDocument`/`south_north` types before sending to backend render. This document defines the JSON schema, versioning strategy, and the mechanics of importing/exporting canvas state without a database.

## 1. Core Data Structures
These structs will live in `pf-synth-shared` (or a new module mirrored in frontend/backend) to ensure type parity.

### CanvasDocument (Root Envelope)
The file format for a complete session.
```rust
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CanvasDocument {
    /// Schema version (e.g., "1.0")
    pub version: String,
    
    /// Ordered list of layers (index 0 = bottom, index N = top)
    pub entries: Vec<CanvasEntry>,
    
    /// Optional global palette (if layers reference role-based colors)
    pub palette: Option<PaletteSpec>,
    
    /// User-defined metadata
    pub meta: Option<CanvasMeta>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CanvasMeta {
    pub label: Option<String>,
    pub notes: Option<String>,
    pub created_at_iso: Option<String>, // Optional timestamp
}
```

**Default Canvas Size:** When the editor loads with no document (fresh session), the default canvas dimensions are 1400×1400 px, or the device's maximum viewport width (whichever is smaller), maintaining square aspect ratio.

### CanvasEntry
Mirrors `south_north::canvas::CanvasEntry` but optimized for JSON storage.
```rust
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CanvasEntry {
    /// Unique stable ID (alloc-time random or monotonic) for UI keys
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>, 
    
    /// User-visible label for the layer list
    pub label: Option<String>,
    
    /// Core synthesis arguments
    pub args: PfSynthArgs,
    
    /// Visual style (stroke, fill, blend)
    pub style: StyleSpec,
    
    /// Spatial transform (output size, offset, rotation)
    pub placement: PlacementSpec,

    /// Effects chain output (final traces list for this layer after FX); derived from UI-only FX config
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fx_result: Option<Vec<Trace>>, // Optional: persisted only if we choose to store expanded traces
    
    /// Visibility toggle (UI only, not necessarily render)
    #[serde(default = "default_true")]
    pub visible: bool,
}

fn default_true() -> bool { true }
```

Notes:
- Each layer owns one FX chain with exactly one Replicator at the head; the chain outputs the trace list rendered for that layer. If the chain is identity (Replicator K=1, ghost off, no other FX), the incoming traces render literally.
- UI-only authoring models (traces, FX settings) compile into this data model before render/export; they are not stored here unless explicitly chosen (e.g., `fx_result`).

### Style & Placement
To maintain a single source of truth and avoid drift, the frontend will consume data structures directly from `south_north` where possible, rather than mirroring them. This requires ensuring the necessary `south_north` types derive `Serialize`, `Deserialize`, `Clone`, and `Debug`.

Key consumed types:
- `south_north::style::StyleSpec`
- `south_north::style::PlacementSpec`
- `south_north::pf_synth_core::PfSynthArgs`

These will be imported and used within the frontend's `CanvasEntry` struct. Any UI-specific state (like a temporary selection highlight) will be handled in wrapper "view-model" structs in the frontend, not in the core data model.

## 2. Future Audio Integration (Design Consideration)
While audio implementation is **out of scope** for the current batch, the data model must anticipate it. The `CanvasEntry` serves as the unit for a future audio "audition" feature.

### `PfSynthArgs` to Sound Mapping
- **Trigger**: A user action (e.g., an "Audition" button on a layer).
- **Engine**: A future, separate WASM audio crate will perform additive synthesis. The MVP concept is a simple sine wave "pluck" with an amplitude envelope of `e^-5t`.
- **Core Mechanic**: The synthesis will be based on the `south_north` engine's "overtone/undertone" sine summation for each `PfSynthArgs`.
- **Mixing**: Each visible layer in the `CanvasDocument` contributes to a composite sound.
- **Amplitude**: A layer's relative amplitude will be derived from its `placement.output_size` (or `args.r_scale_px`), with larger values mapping to higher amplitude, likely on a normalized scale.
- **Ignored Fields**: All visual-only data (`style`, color, `placement` offsets/rotation) is ignored during audio synthesis.

## 3. Compatibility & Versioning
Since files are stored on user disks, we cannot run a global DB migration.
*   **Version Check:** Import rejects `version > CURRENT_VERSION` with an "Upgrade App" toast.
*   **Backward Compat:** Import accepts `previous_version` and internally upgrades structs to current memory layout.
*   **PfSynthPreset Support:** Formatting a single `PfSynthPreset` file works by converting it on-the-fly into a `CanvasDocument` with one entry (default style/placement).

## 3. I/O Workflows (Frontend)

### Import (Upload/Drag-and-Drop)
1.  **Parse:** Read JSON.
2.  **Validate:** Check schema version. Ensure `args` values (alphas, c) are within safe ranges.
3.  **Upgrade:** Map `PfSynthPreset` -> `CanvasDocument` if needed.
4.  **Load:** Replace current `CanvasStore` state.

### Export (Download)
1.  **Serialize:** Dump `CanvasStore` to JSON.
2.  **Sanitize:** Remove purely ephemeral UI state (e.g., hover highlights).
3.  **Download:** Trigger browser download of `canvas_name.json`.

### Snapshotting (Render + Meta)
When the user clicks "Save Bundle":
*   The system zips (or bundles) the `CanvasDocument` JSON and the resulting `.png` render together?
*   *Decision:* For this batch, we stick to separate downloads: "Download JSON" and "Download PNG".

## 4. Backend Parity
The backend must accept this exact `CanvasDocument` payload for the `/render_canvas` endpoint.
*   The backend's `render_orchestrator` deserializes `CanvasDocument`.
*   It iterates `entries`, builds a `south_north::canvas::Canvas`, adds entries, and renders.
*   This ensures the "What You See Is What You Get" guarantee between WASM preview and Backend high-res.
