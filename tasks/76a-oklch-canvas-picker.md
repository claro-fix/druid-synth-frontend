# 76a-oklch-canvas-picker — Subtask: Canvas-based OKLCH Picker Plane

## Goal
Replace the current div-based OKLCH plane with a canvas-rendered plane that shows in-gamut color and exposes out-of-gamut regions as alpha “holes” (wavy edges), with a single thumb for selection. Pointer and keyboard interactions must update lightness/chroma, and hue changes must re-render the plane.

## Step-by-step implementation
1) **Scaffold & wiring**
   - Add a dedicated picker plane component (e.g., `CanvasOklchPlane`) under `src/components/` or inside `color_picker.rs` as a submodule.
   - Props: `hue_deg: f32`, `value: (l: f32, c: f32)`, `on_change: Callback<(f32, f32)>`, optional `class`/`data-testid`/`aria-label`.
   - Render: a wrapping `div` with relative positioning, containing a `canvas` (ref) and an absolutely positioned thumb.
   - Make the wrapper focusable (`tabindex=0`) and assign `role="slider"`, `aria-valuetext="L=…, C=…, Hue=…"`, `aria-valuemin/max` for L (0–1) and C (0–0.4) as text attributes.

2) **Canvas rendering (OKLCH → sRGB)**
   - On mount and whenever hue or canvas size changes, draw the plane:
     - Read `width,height` from the element’s bounding rect; set canvas width/height accordingly (device-pixel-ratio aware: multiply by DPR, scale ctx).
     - Create `ImageData(width,height)`; for each pixel (px,py):
       - `l = 1.0 - py/(h-1)`; `c = (px/(w-1))*0.4`; `h_deg = hue_deg`.
       - Convert OKLCH→linear sRGB via existing converters (palette `Oklch` → `LinSrgb`, then clamp/check).
       - If any channel is outside [0,1], set alpha=0 to leave a hole; otherwise write u8 sRGB and alpha=255.
     - `putImageData` back to the canvas.
   - Re-render triggers: hue change, resize observer (optional), DPR change (rare; can be tied to resize), and when a style change resizes the element.

3) **Pointer interaction**
   - On `pointerdown`/`pointermove` (while pressed), map clientX/Y to canvas local coords, clamp to [0,width-1]/[0,height-1], then to `(l,c)` using the same mapping as render.
   - Emit `on_change((l,c))`. Prevent default to avoid text selection. Support click-to-set and drag.

4) **Keyboard interaction**
   - On keydown when the wrapper is focused:
     - Arrows adjust: Up(+L), Down(-L), Right(+C), Left(-C).
     - Step sizes: small=0.01, coarse=0.05 with Shift.
     - Clamp L to [0,1], C to [0,0.4]. Emit `on_change` after adjustment. Prevent default when handled.

5) **Thumb rendering**
   - Absolutely positioned `div` over the plane; `left = (c/0.4)*100%`, `top = (1-l)*100%`.
   - Style with tokens: 16px circle, inner fill black, 2px surface border, outer focus ring (same color as focus token), box-shadow for contrast. Pointer-events none.

6) **Accessibility & test hooks**
   - Wrapper: `data-testid="oklch-plane"` (reuse existing id), `aria-label="Lightness and chroma"`, `role="slider"`, `tabindex=0`.
   - Thumb: `data-testid="oklch-thumb"` (reuse), but it stays purely visual; not focusable.
   - Ensure hue slider keeps `data-testid="hue-slider"`; its styling already handled by CSS.

7) **CSS updates**
   - In `style/components/color_picker.css`, add styles for the canvas wrapper and ensure the hue slider thumb/track remain visible. Keep gradients tokenized; border uses `--pfse-border-primary`.
   - Remove/replace the old gradient background on `.picker-plane` when canvas is present; the canvas will provide the image.

8) **Integration into `ColorPicker`**
   - Replace the current `div.picker-plane` with the new canvas-based component, passing `hue_deg`, current `(l,c)` from state, and `on_change` that feeds existing OKLCH update logic.
   - Ensure the render loop (hue change) triggers the plane redraw by prop change; within the component, use `use_effect_with` on hue and size to call `render_plane`.

9) **Validation & bounds**
   - Clamp `l` to [0,1], `c` to [0,0.4] everywhere (render + interaction).
   - Alpha holes show out-of-gamut automatically (alpha=0) from OKLCH→sRGB conversion check.

10) **Smoke tests/manual**
   - Move hue slider: plane redraws with updated hue; wavy cutouts appear for out-of-gamut.
   - Click/drag on plane updates thumb and fields; keyboard arrows nudge thumb; Shift for coarse.
   - Thumb stays single and visible; focus ring on wrapper.

## Notes
- Reuse existing conversion helpers from `color_utils` or palette types; avoid introducing new deps. Keep deterministic behavior (no randomness, no time).
- Performance: a modest canvas (e.g., 256×192 at DPR) is fine; throttle redraw only if needed (likely unnecessary).
- Keep everything under the existing ColorStripProvider context; no persistence changes.
