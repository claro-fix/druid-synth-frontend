# PF Synth Preset Editor — Frontend Style Specification

## 1. Core Layout

### Main Split
- **Left panel:** Preset control and editing interface.
- **Right panel:** Live rendered image (fetched from server on demand).
- Optional top bar for session info and global actions (e.g. "New", "Save", "Load", "Settings").

```
 ---------------------------------------------------------
| Top Bar (optional): [New] [Save] [Load] [Settings]     |
|---------------------------------------------------------|
| Left Panel: Preset Controls  |  Right Panel: Rendered   |
| (scrollable)                 |  Image + Legend          |
 ---------------------------------------------------------
```

Note: A new shell (SplitLayout) aligned with PLAN.md introduces a fixed desktop layout: 30% left controls, 70% right workspace, with the right side split horizontally 50/50 (Primary Canvas Row / History Strip). It is currently gated by `localStorage['ui:new']='true'` for iterative development.

## 2. Activation Coefficient Panel

### Purpose
Visual editor for activation coefficients `V` corresponding to primes in `L`.

### Structure
- **Scrollable grid** (virtualized for performance)
  - Each cell shows:
    - **Prime number** (k)
    - **Editable value** (v)
    - **Visual toggle** (binary/zero shortcut)
- Example cell layout:
  ```
  [ 5 ] [ 3 ]
  prime value
  ```

### Behavior
- **Grid Orientation:** Horizontal scroll for large L; vertical scroll for readability.
- **Filtering Options:**
  - `min_value`, `max_value` filters for numeric ranges.
  - `prime_min`, `prime_max` filters by index or prime magnitude.
  - Toggle between **Binary view** (on/off) and **Counts view** (numeric).
- **Click/Tap behavior:**
  - Left click toggles 0 ↔ 1 (if in binary mode).
  - Shift + click zeros any value (universal reset).
  - Ctrl + Z / Ctrl + Y performs undo/redo per element (16-entry local history buffer).

### Undo Model
- Each coefficient maintains its own circular history buffer (size = 16).
- When user undoes (`Ctrl+Z`) then makes a new edit, the “future” history is discarded.
- Global undo is **not necessary** — local element histories are independent.

## 3. Preset Metadata Panel

### Fields
- `Name` (nickname, optional)
- `Label` (if present in model)
- Read-only `Hash` display (computed from structural fields only)
- Editable notes field (plain text, optional)

### Buttons
- **Regenerate Image** (queries backend to compute image)
- **Save Preset** (writes JSON file to server)
- **Reset Changes** (reloads from disk)
- **New Preset** (creates fresh one)

## 4. Render Panel

### Image Display
- Static image fetched from backend:
  - For unsaved edits: `POST /api/render` with `{ preset, size: "small|medium|large", show_label?: bool }` returns `image/png`.
  - For saved presets: `GET /api/render/<hash>?size=<S|M|L>&show_label=<0|1>` returns `image/png`.
- Automatically refreshes on change to parameters or on explicit “Regenerate” click (debounced 250ms; cancel in-flight request on new change).
- Below the image: **Parameter legend**
  - Displays Eₐ, Eᵦ, Yₐ, Yᵦ truncated to 3 decimals.
  - Rational simplification shown only for common denominators ≤ 24.
  - Layout: monospace, `Eα=a/b, Eβ=c/d, Yα=e/f, Yβ=g/h` when rational; else decimals.

### Action Bar
- `[Save Image]` — saves currently rendered PNG.
- `[Zoom]` — open larger preview (modal).

## 5. Interaction Principles

| Feature | Style |
|----------|-------|
| **Mouse/Touch** | Full parity. Tap = click; long press = right-click equivalent. |
| **Keyboard Navigation** | Arrow keys move between cells. Enter = edit. Space = toggle. Home/End jump to row ends. PgUp/PgDn scroll by viewport. |
| **Undo/Redo** | Per-element stack of 16. Ctrl+Z / Ctrl+Y global shortcuts dispatch to focused element. |
| **Filtering** | Minimal inline controls at top of Activation panel. |
| **Live Feedback** | Visual highlight (e.g., faint border) around modified fields since last save. |

## 6. Visual Design

### Style
- **Theme:** High contrast, minimal color palette.
- **Font:** System UI sans-serif (SF, Inter, Segoe UI, Roboto, etc.)
- **Accent:** Single hue (blue or orange) for highlights.
- **Typography hierarchy:**
  - H1: Panel titles (bold, 1.2–1.4× base)
  - Body: 0.9–1.0× base
  - Monospace: For primes, hashes, and numeric values

### Grid Aesthetic
- Cells are slightly rounded, evenly spaced, aligned on pixel grid.
- Hover state: subtle highlight.
- Focus state: clear border for accessibility.

### Dark/Light Mode
- Support both. Default to system preference.

### Sizes
- Small: 512×512 px canvas
- Medium: 1080×1080 px canvas
- Large: 2160×2160 px canvas

## 7. Accessibility & Performance

- WCAG 2.1 AA contrast compliance.
- All controls reachable by keyboard.
- Grid should use virtual scrolling for >1000 primes. Target 60fps scrolling on desktop; avoid re-rendering offscreen cells.
- Responsive breakpoints:
  - `phone`: single-column stacked layout (image below controls)
  - `desktop`: side-by-side
  - `tv`: wide split, grid expands columns

### ARIA and Focus
- Each cell is a button (binary) or spinbutton (counts) with appropriate ARIA roles.
- Visible focus ring; focus not trapped. Skip-to-content link at top.

