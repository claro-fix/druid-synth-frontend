76-color-swatch — Color Swatch
Status: in-progress
Milestone: R0
Owner: claro-fix (implementation: agentic-llm)
Branch: 76-color-swatch
Task file: tasks/76-color-swatch.md
Outcome file: task-outcomes/76-color-swatch.md
Next:
- Lock UI spec fidelity for chip, picker, swatch palette, and colorstrip placement (bottom in both views) with tokens and spacing.
- Finalize state model and conversions using south_north color types (Color/OKLCH/HSL/RGB/HEX) with deterministic harmony seed.
- Enumerate data-testids/ARIA and keyboard model for all controls (chip icons, OKLCH plane/slider, fields, swatches, strip, receive modal stub).
- Write acceptance/tests plan (unit for conversions, wasm/manual for UI) and doc notes (UI spec usage, harmony defaults).
- Implementation plan: wire chip → picker → swatch → strip flows; enforce FIFO; clamp inputs/validation errors; no native color input.

## Purpose
Deliver a Color Swatch component that lets users view/edit a color (OKLCH-first), generate harmony-based swatches, and manage a small color history. It must reuse south_north color/harmony APIs to stay DRY and deterministic.

## Scope
- In-scope: pf-synth-preset-editor UI (chip, picker, swatch palette, colorstrip), south_north color/harmony consumption, tokens-based styling, data-testids/ARIA.
- Out-of-scope: pf-synth-backend changes, new harmony models beyond what south_north ships today, persistence beyond in-session state.

## Contracts and defaults
- Supported harmonies (south_north): complementary, split-complementary, triadic, tetradic, analogous, monochrome. No new models added in this task.
- Harmony seed: derive deterministically from the current picker color (e.g., hash of quantized RGBA). Default harmony selection: split-complementary.
- Default picker color: latest entry in the colorstrip. Initial strip seeds with a single entry: black.
- Colorstrip: **global app state**, not per picker; resets on reload (no persistence). FIFO length 6, remove via x, no reordering. Visible at the bottom of both picker and swatch views. Closing the picker commits the current color to the strip. Copy icon also pushes the current color. Swatch clicks push the chosen harmony color. Receive icon opens a modal to pick an existing strip entry.
- No browser-native color input; build a custom OKLCH picker.
- Determinism: no wall-clock/random in outputs; respect existing render/persistence gating (no persistence side effects here).

## State model and data flow
- Source of truth color: a south_north `Color` plus OKLCH triple derived via south_north converters; edits in any space update this shared value.
- Harmony selection: enum of supported models + deterministic seed from current color; cached swatch list regenerates on color or harmony change.
- Strip: global `Vec<Color>` max 6, seeded with black. Append on close/copy/swatch-click; drop oldest when exceeding 6; remove via per-item x. Shared across all chips/pickers in-session only (clears on reload).
- UI view state: mode = chip | picker | swatch; receive modal: open/closed with selected strip index.
- Validation: numeric ranges — L [0,1], C [0,0.4], h [0,360); RGB 0–255; HSL H 0–360, S/L 0–100%. Inline errors per field; do not mutate other fields on invalid input until corrected.

## UI specs

### Chip view
- Body shows three equally spaced icon buttons [pencil, copy, receive] with aria-labels/data-testids. Background and box shadow of body is the selected color. Pencil opens picker; copy pushes current color to strip; receive opens strip modal. Focus rings follow tokens; hit targets ≥40 px.

### Picker view
- OKLCH-first layout: large L (vertical 0–1) vs C (horizontal up to ~0.4) plane with draggable/keyboard-accessible thumb; hue slider (0–360) beneath. Provide role="slider" semantics and data-testids for both.
- Synchronized, editable fields: HEX text; RGB (0–255) numbers; HSL numbers; OKLCH numbers. Any edit updates the single source-of-truth color and re-syncs others; surface inline validation errors without layout jump.
- Actions: harmony dropdown (default split-complementary), “Create swatch” button to open swatch palette using current color/harmony, optional Copy HEX, Reset-to-strip-latest. Show readability/gamut hint badge when chroma clamps.
- Layout: two-column grid on wide; stack on narrow; tokens for spacing/radius/surfaces per UI style guide. Colorstrip sits at the bottom as a constant pool.
- Closing picker inserts the final color into the strip.

### Swatch palette view
- Reference color background tint; header with reference swatch, harmony dropdown (same selection as picker), and Back-to-picker control.
- Inner swatch buttons (btn-swatch) centered and evenly spaced; count depends on harmony (e.g., tetradic = 3 inner colors, complementary = 1). Clicking a swatch adds it to the strip. To change the reference color, exit to picker.
- Colorstrip remains at the bottom, unchanged position.

### Colorstrip
- Global FIFO history of up to 6 colors for the app (shared across all chips/pickers); latest appended at the end. Items are buttons with remove x; no drag/reorder. Strip populates default picker color (latest) and is the only in-session history (clears on reload). Visible in both picker and swatch views; may show a compact preview on chip hover/expanded if helpful, but primary bar stays in footer.

### Accessibility and test hooks
- data-testids (draft): color-chip, chip-pencil, chip-copy, chip-receive, color-picker, okclh-plane, okclh-thumb, hue-slider, hex-input, rgb-r/g/b, hsl-h/s/l, oklch-l/c/h, harmony-select, create-swatch-btn, copy-hex-btn, reset-to-strip-btn, swatch-view, swatch-color-#, colorstrip, colorstrip-item-#, colorstrip-remove-#, receive-modal, receive-item-#, back-to-picker.
- ARIA: sliders expose role="slider" with valuemin/valuemax/valuenow; inputs have aria-label; chip icons are buttons; strip items role="button" + aria-pressed when selected (if selection state used).
- Keyboard: plane/thumb nudge with arrows (small step); Shift+arrows coarse; hue slider arrows/page/home/end; Tab order: chip icons → plane → hue → fields → harmony dropdown → create swatch → strip → receive modal options. Esc closes modal; Enter/Space activates buttons/swatches.

### Styling and layout tokens
- Use design tokens only (no hard-coded colors); surfaces from surface-primary/elevated, borders from border-primary, text from text-high/muted, radius-md, spacing-4 panel padding, spacing-2/3 gaps. Control heights = control-height-md.
- OKLCH plane uses a gradient/sprite background; frame/border uses tokens; thumb uses high-contrast outline and respects prefers-reduced-motion (no bounce).
- Place colorstrip at bottom of picker/swatch; consistent margin/padding per UI layout spec; avoid nested borders; focus ring color = focus-ring-color token.

## Acceptance (initial)
- Supported harmonies match south_north set; harmony generation is deterministic from current color seed; no additional models added.
- OKLCH plane and hue slider keyboard/ARIA complete (role slider, aria-labels, data-testids); inputs round-trip across HEX/RGB/HSL/OKLCH without drift on valid values; invalid inputs show inline errors only.
- Colorstrip visible at bottom in picker and swatch; FIFO length 6 enforced; close/copy/swatch actions append and clamp history; remove works.
- Chip icons wired: pencil → picker, copy → strip append, receive → modal choose existing strip color. No native color input used.
- Styling uses tokens (no hard-coded colors/sizes); contrast/focus per UI style guide.

## Test and verification plan (draft)
- Unit: color conversion round-trips via south_north (HEX ↔ Color, OKLCH ↔ RGB/HSL) with deterministic seed derivation helper; strip FIFO append/remove behavior.
- UI/wasm/manual: keyboard interaction of OKLCH plane and hue slider; data-testids present; colorstrip length capped at 6; chip icon flows; swatch generation uses current harmony selection.
- Quality gates: cargo fmt; cargo check; cargo test (workspace). Optional: scripts/check_banned_words.sh if text added.

## Notes
- Reference south_north docs for color ops and harmony: docs/color_ops.md and docs/color_harmony.md (kept in sync; no new harmonies required).


