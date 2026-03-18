# 109 — OKLCH-only Color Picker with Perceptual Harmonies

Status: in-progress
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: AGENTS.md → frontend color; UI_STYLE_GUIDE.md; UI_TOKENS_CATALOG.md; color picker spec (product attachment)
Depends on: none

Branch: 109-oklch-color-picker-harmonies
Task file: tasks/109-oklch-color-picker-harmonies.md
Outcome file (on completion): task-outcomes/109-oklch-color-picker-harmonies.md

Next:
- Remove out-of-scope contrast checker elements from picker UI.
- Finalize manual browser QA of harmony selector, swatch memory interactions, and keyboard focus flow.
- Product review and acceptance sign-off.

---

## Purpose

Refactor the color picker to be **OKLCH-only** with a focus on perceptual color harmony algorithms that feel natural to artists. Today's picker mixes RGB, HSL, and OKLCH inputs causing UI chaos; the new picker presents a single, clean OKLCH interface with six new harmony modes (Tonal, Saturation, Perceptual Ramp, Contrast Pair, Orbit, Spiral) that users can apply interactively. The global color swatch (`ColorStripStore`) will surface as a persistent, 12-slot memory grid that artists can quickly populate, restore, and share across layers, traces, and fills. This transforms color iteration from a multi-field puzzle into a delightful, workflow-native experience.

---

## Scope

**In-scope:**
- Simplify `ColorPickerProps` and component state to OKLCH-only (L, C, H numeric inputs).
- Extend `HarmonyKind` enum from 6 hue-based types to 12 (add 6 OKLCH-native types).
- Implement harmony generation algorithms working in OKLCH color space (not HSL).
- Surface the global `ColorStripStore` (12 slots) as a swatch memory grid inside the picker.
- Add UI controls for harmony mode selection and optional per-harmony parameters (e.g., ΔL for Tonal).
- Design harmony preview strip (clickable palette of generated colors).
- Refactor color picker template: focused color display, clean OKLCH input, harmony controls, swatch grid.
- Support "paste hex/RGB" as a convenience (silent parse to OKLCH, no UI fields for those formats).
- Add comprehensive unit tests (harmony algorithms). WASM coverage is explicitly omitted for this task.
- Update README "Color Picker" section, UI_LAYOUT_SPEC.md, and docs as needed.

**Out-of-scope:**
- Modal overlay
- Swatch persistence implementation (ColorStripStore already feature-gated; only wire up the UI).
- Changes to LayerInspector, TraceControls, or other color consumers (they stay the same; only the picker internals change).
- Advanced features (gradient generators, image color picking, contrast checking) — roadmap items for later.

---

## Assumptions & Constraints

- **Determinism:** All color and harmony outputs are deterministic; no time-based or random elements.
- **OKLCH as native:** All computations happen in OKLCH color space; sRGB/Hex are display-only or inputs (parsed silently to OKLCH).
- **Global swatch:** `ColorStripStore` is app-scoped and persists when `persist` feature is enabled; no per-picker swatch.
- **Artist-focused:** UI prioritizes intuitive control (color field for L/C, separate hue slider) over technical depth. Parameter controls must feel playful, not overwhelming.
- **WASM tests:** omitted for this task by product decision; manual browser QA is the interaction gate.
- **No network calls:** Picker operates entirely locally; no sync or backend collaboration for color harmonies.
- **Token compliance:** All colors, spacing, radii, typography use design tokens (no hard-coded hex except derived from state via `color_to_hex_rgba`).

---

## Invariants & Contracts

- **Determinism:** Harmony palettes depend only on (base color, harmony kind, parameters); no wall-clock or random state. Inputs are deterministic; outputs are stable across sessions.
- **Memory safety:** ColorStripStore mutations are immutable-style (clone-on-write); no dangling references to swatch entries.
- **Performance budget:** Harmony recomputation \< 2 ms for typical palette sizes (N ≤ 12). Color picker updates \< 10 ms per user keystroke/slider drag.
- **Error handling:** Invalid OKLCH values clamp gracefully (L ∈ [0,1], C ≥ 0, H ∈ [0,360°)); no panics on out-of-range input.
- **Public API surface:** `HarmonyKind` enum exported; harmony generation helpers (`harmony_colors_oklch`, per-type functions) exported for tests and future reuse. `ColorStripStore` unchanged (already public).
- **Color space contract:** All conversions (Color ↔ OKLCH) preserve alpha; sRGB gamma applied correctly on export.

---

## Deliverables

**Code:**
- `src/color_utils.rs` — extended `HarmonyKind` enum (12 types), new `harmony_colors_oklch()` dispatcher, 6 helper functions (one per harmony type), unit tests for each.
- `src/components/color_picker.rs` — removed hex/RGB/HSL input states/callbacks; added oklch_inputs (3 fields: L, C, H); added harmony mode selector state; added swatch memory grid; updated template layout; added swatch interaction callbacks (click-to-apply, store-current, remove).
- `src/components/color_swatch_memory.rs` (new, optional) — extracted 12-slot swatch grid component for reuse; props: `swatches: [Option<Color>; 12]`, callbacks for pick/store/remove, testid prefix.
- `style/components/color_picker.css` — refactored layout (focused display, color field, hue slider, harmony controls, preview strip, swatch grid); responsive grid for swatches; updated focus/hover states.
- `style/components/color_swatch_memory.css` (new, optional) — swatch grid sizing, hover/focus states, visual feedback for empty/filled slots.

**Tests:**
- Unit tests (Rust, `src/color_utils.rs`):
  - `harmony_tonal_*` — various L deltas, clamp edge cases.
  - `harmony_saturation_*` — various C deltas, neutral color handling.
  - `harmony_perceptual_ramp_*` — lightness/chroma coupling, monotonicity.
  - `harmony_contrast_pair_*` — opposing L/C values, result ranges.
  - `harmony_orbit_*` — radius-based distance, circular distribution.
  - `harmony_spiral_*` — combined L/C/H variation, smooth gradients.
- WASM tests: omitted by decision for this task; covered by manual browser QA checklist.

**Docs:**
- README.md — "Color Picker" section expanded: OKLCH-only interface, harmony modes (with brief descriptions), global swatch memory (12 slots, persistent), artist workflow hints.
- UI_LAYOUT_SPEC.md — Add section "C7. Color Picker (OKLCH)" with layout spec, interaction contract, and ARIA attributes.
- AGENTS.md — Append note on color picker scope and harmony algorithm maintenance (if future extensions needed).
- CHANGELOG.md — Unreleased: "Color Picker: OKLCH-only interface, 6 new perceptual harmony modes (Tonal, Saturation, PerceptualRamp, ContrastPair, Orbit, Spiral), global 12-slot swatch memory."

---

## Acceptance (Verifier Checklist)

- [ ] **Harmony algorithms generate** expected color counts and value ranges (L ∈ [0,1], C ≥ 0, H ∈ [0,360°]); edge cases (neutral colors, very low C) handled gracefully.
- [ ] **OKLCH input fields** (L, C, H) update focused color; OOB values clamped silently with visual feedback (no error toast needed for valid ranges).
- [ ] **Harmony mode selector** switches preview strip content; each mode shows distinct palette signature (e.g., Tonal is same hue, Spiral rotates hue).
- [ ] **Swatch grid** (12 slots, persistent) displays stored colors; interactions work: click → apply, store button → append current, remove button → clear slot.
- [ ] **Color field interaction** (X=C, Y=L) updates values; hue slider independent; all three combine to form focused color.
- [ ] **Paste hex/RGB** (if pasted into OKLCH input) silently converts to OKLCH without error; existing valid OKLCH input accepted.
- [ ] **No regressions**: Existing color consumers (LayerInspector, TraceControls) work unchanged; chips/pills still update and reflect picker colors.
- [ ] **Determinism**: Same input → same harmony palette, across sessions.
- [ ] **A11y**: focusable fields have aria-label; swatch grid keyboard-navigable (arrow keys); harmony selector has aria-label; no console errors.
- [ ] **Data-testids** present: `color-picker-oklch-l-input`, `color-picker-oklch-c-input`, `color-picker-oklch-h-input`, `color-harmony-mode-select`, `color-harmony-preview-strip`, `color-swatch-memory-grid`, `color-swatch-store-button`, `color-swatch-clear-button`, per-swatch `color-swatch-slot-{0..11}`.

---

## Tasks

- [ ] **Extend `HarmonyKind` enum** in `src/color_utils.rs` to add 6 new variants: `Tonal`, `Saturation`, `PerceptualRamp`, `ContrastPair`, `Orbit`, `Spiral`.
- [ ] **Implement harmony generation helpers** in `src/color_utils.rs`:
  - `generate_tonal_harmony(base: Color, delta_l: f32, count: usize) -> Vec<Color>`
  - `generate_saturation_harmony(base: Color, delta_c: f32, count: usize) -> Vec<Color>`
  - `generate_perceptual_ramp_harmony(base: Color, delta_l: f32, coupling: f32, count: usize) -> Vec<Color>`
  - `generate_contrast_pair_harmony(base: Color, delta_l: f32, delta_c: f32) -> Vec<Color>`
  - `generate_orbit_harmony(base: Color, radius: f32, count: usize) -> Vec<Color>`
  - `generate_spiral_harmony(base: Color, delta_l: f32, delta_c: f32, delta_h: f32, count: usize) -> Vec<Color>`
  - Update `harmony_colors_oklch()` dispatcher to call appropriate helper based on `HarmonyKind`.
- [ ] **Refactor `ColorPicker` component** (`src/components/color_picker.rs`):
  - Remove state: `hex_input`, `rgb_inputs`, `hsl_inputs`, `field_errors` (all but `.oklch`).
  - Remove callbacks: `on_hex_blur`, `on_hex_input`, `on_rgb_blur`, `on_rgb_input`, `on_hsl_blur`, `on_hsl_input`.
  - Keep and wire: `oklch_inputs` (L, C, H strings), `harmony_kind` state.
  - Add: `swatch_memory` state (cloned from `ColorStripStore`), callbacks for swatch actions (click, store-current, remove).
  - Add: `harmony_params` state for per-harmony tuning (e.g., `delta_l` for Tonal, `radius` for Orbit).
  - Simplify `set_from_color` to update OKLCH inputs only.
- [ ] **Design color picker template** (in `ColorPicker::html!`):
  - **Focused Color Display** (top): Show `#RRGGBBAA` + `OKLCH(L, C, H°)` side-by-side with a large color swatch.
  - **Color Field** (primary): Interactive square (X=Chroma, Y=Lightness); thumb at current C/L; visual grid or gradient background.
  - **Hue Slider** (secondary): Rainbow gradient bar; independent of field.
  - **Harmony Controls** (below sliders):
    - Mode selector dropdown or button group (12 options).
    - Harmony-specific parameter inputs (e.g., ΔL slider for Tonal, radius for Orbit).
    - **Preview Strip**: Horizontal row of N generated colors (clickable to apply).
  - **Swatch Memory Grid** (below harmony): 3×4 or 4×3 grid of 12 slots; visual distinction between empty/filled; hover → preview, click → apply, small remove button per slot.
  - **OKLCH Numeric Input** (optional, collapsible): Three input fields (L, C, H) with labels; submit on Enter or blur.
  - **Action Buttons** (bottom): "Store Current" (append to swatch), "Clear All Swatches" (with confirmation), optionally "Support Paste" hint.
- [ ] **Handle swatch memory integration**:
  - Wire `use_color_strip_store()` to populate swatch grid display.
  - "Store Current" button: emit `store.append(current_color)`.
  - Swatch click: emit callback to update focused color + trigger parent's `on_change`.
  - Swatch remove button: emit `store.remove(index)`.
  - Reflect current swatch count and capacity in UI (e.g., "Memory: 8/12").
- [ ] **Update color picker CSS** (`style/components/color_picker.css`):
  - Refactor layout: remove multi-column complexity from hex/RGB/HSL inputs.
  - Color field sizing and cursor feedback (crosshair on interactive area).
  - Hue slider styling (rainbow gradient, thumb visual).
  - Harmony controls grid (compact, labels on left or above, inputs align).
  - Preview strip: small swatches (40–60px), hover highlight, cursor pointer.
  - Swatch grid: responsive 4-column or 3-column layout, 60–80px per slot, visual fill/empty distinction, nice hover scale/shadow.
  - Focus ring and keyboard navigation indicators.
  - Use design tokens: `--pfse-surface-primary`, `--pfse-focus-ring-color`, `--pfse-text-label`, etc.
- [ ] **Support hex/RGB paste** (nice-to-have):
  - If text is pasted into OKLCH H input, detect format (`#RRGGBB`, `rgb(...)`, or `OKLCH(...)`), parse silently, update all three fields.
  - No error toast on failure; just ignore invalid input, keep prior values.
- [ ] **Add unit tests** (`src/color_utils.rs`, `#[test]` or bench helpers):
  - Each harmony algorithm: verify palette count, value ranges, determinism across calls.
  - Edge cases: neutral colors (C ≈ 0), very low/high L, mid-spectrum hues.
  - Verify coupling behavior in Perceptual Ramp (lighter → lower C, darker → higher C).
  - Orbit: check radius clamp and angular distribution.
  - Spiral: check smooth L/C/H progression.
- [ ] **WASM coverage**: omitted for this task by product decision; manual browser QA required instead.
- [ ] **Update README.md**:
  - "Color Picker" section: explain OKLCH-only interface, 12 new harmony types (with brief use-case for each).
  - Global swatch memory: persistent across layers/traces, capacity 12, automatic FIFO eviction.
  - Artist workflow hints (e.g., "Use Tonal for light variations, Orbit for balanced diversity").
- [ ] **Update UI_LAYOUT_SPEC.md**:
  - Add section "C7. Color Picker (OKLCH-only with Harmonies)" describing layout, interaction contract, testids, ARIA roles.
- [ ] **Quality gates and wrap-up**:
  - Run `cargo check --quiet`, `cargo fmt`, `cargo test --quiet` — all green.
  - Verify no clippy warnings (or justify with `#[allow]` + TODO).
  - Manual browser test: open picker, toggle harmony modes, click swatches, store/remove colors, paste hex.
  - Write task-outcomes/109-oklch-color-picker-harmonies.md with summary and rationale.

---

## Tests

**Unit Tests (Rust):**

- `test_harmony_tonal_generates_palette` — Tonal harmony with N=5, ΔL=0.1, base at (0.6, 0.2, 60°) generates 5 colors with correct L values; verifies ranges.
- `test_harmony_tonal_neutral_preserves_hue` — Tonal with neutral base (very low C) preserves hue from prior non-zero C.
- `test_harmony_saturation_generates_palette` — Saturation harmony with N=5, ΔC=0.05 generates 5 colors with varying C, same L and H.
- `test_harmony_perceptual_ramp_coupling` — Perceptual Ramp with coupling > 0 ensures lighter colors have lower C, darker have higher C.
- `test_harmony_contrast_pair_opposing` — Contrast Pair returns exactly 2 colors with opposing L and C deltas.
- `test_harmony_orbit_circular_distribution` — Orbit with radius R generates N colors at approximately equal angular distance and distance R from base.
- `test_harmony_spiral_smooth_progression` — Spiral with ΔL/ΔC/ΔH generates N colors in smooth progression through OKLCH space.
- `test_harmony_all_deterministic` — Same input → same output across multiple calls (no randomness).
- `test_oklch_input_clamp_out_of_range` — OKLCH input with L > 1 or C < 0 clamps gracefully; no panics.

**WASM Integration Tests:**

- `test_harmony_mode_toggle_updates_preview` — Select each harmony mode; verify preview strip content changes appropriately.
- `test_swatch_grid_click_applies_color` — Click a filled swatch slot; verify focused color updates and parent `on_change` fires.
- `test_swatch_store_current_appends` — Click "Store Current"; verify swatch count increments, grid updates, oldest evicts if capacity reached.
- `test_swatch_remove_button_clears_slot` — Click remove on a slot; verify slot becomes empty, grid visual updates.
- `test_oklch_input_blur_updates_focused` — Enter L/C/H values and blur; verify focused color updates.
- `test_paste_hex_converts_to_oklch` — Paste hex into H input; verify all three fields parse correctly.
- `test_keyboard_nav_swatch_grid` — Arrow keys in swatch grid; verify focus moves correctly within grid.
- `test_harmony_parameter_slider` — Adjust ΔL slider for Tonal; verify preview strip updates in real-time.

---

## Edge Cases

- **Neutral color (very low C)**: Hue may be undefined or noisy; preserve existing hue until user changes it explicitly. Harmony generation should not crash; tonal harmony should still work (vary L only).
- **Very high L (near white) or L near 0 (near black)**: Chroma may be limited in extreme lightness; clamping should be graceful and predictable.
- **Swatch memory full (12 slots)**:  Next append should evict the oldest (FIFO); UI should visually indicate eviction (brief flash or tooltip).
- **Zero chroma + low saturation harmony**: May produce perceptually similar colors; acceptable (artist decision to adjust parameters).
- **Paste non-hex/RGB/OKLCH text**: Silently ignore; no error toast; keep current values.
- **Alpha channel in swatches**: Preserve alpha through harmony generation and swatch storage; display alpha in OKLCH display (optional "A" field or hidden unless relevant).

---

## Quality Gates (to be filled before merge)

- Build: `cargo check --quiet` — **PASS/FAIL**
- Tests: `cargo test --quiet` — **PASS/FAIL** (unit/integration available in host build; wasm coverage omitted for this task)
- Lint: `cargo clippy --quiet` — new warnings? **yes/no** (justify any `#[allow]`)
- Manual browser QA: `trunk serve --features persist` — open picker, toggle harmonies, interact with swatches — **PASS/FAIL**

---

## Risks & Mitigations

- **Risk:** OKLCH harmony algorithms produce unexpected palettes (e.g., Orbit overshoots max C). → Mitigate by extensive unit tests verifying value ranges and edge cases before integration.
- **Risk:** Swatch memory state gets out-of-sync with ColorStripStore. → Mitigate by wiring reads/writes through `use_color_strip_store()` hook directly; never clone stale state.
- **Risk:** Performance regression if harmony generation is called too frequently. → Mitigate by debouncing harmony parameter changes (same 250ms window as render orchestrator); compute once on mode/param finalization, not per keystroke.
- **Risk:** ARIA attributes missing or off for swatch grid. → Mitigate by defining testids and role/aria early; verify in manual browser QA before merge.
- **Risk:** CSS layout breaks on very narrow sidebars. → Mitigate by responsive design: single-column swatch grid on narrow viewports, multi-column on wider.

---

## Rollback / Roll-Forward

- **Rollback:** Revert `src/color_utils.rs` (harmony functions), `src/components/color_picker.rs` (template + state), and style files. Restore from git history; old picker still functional.
- **Roll-forward:** If issues found post-merge, prioritize fixes in order: (1) harmony algorithm correctness, (2) swatch memory sync, (3) UI polish (CSS alignment, hover states). Each fix can be a small follow-up PR.

---

## Docs Impact

- **README.md** — Expand "Color Picker" section with OKLCH-only narrative, harmony descriptions, swatch memory notes, artist workflow tips.
- **UI_LAYOUT_SPEC.md** — Add "C7. Color Picker (OKLCH)" covering layout, interaction contract, testids, ARIA.
- **AGENTS.md** — Optionally add note: "Color picker harmony algorithms live in `src/color_utils.rs`; follow OKLCH principles for new harmonies."
- **CHANGELOG.md** — Unreleased: "Color Picker: Simplified to OKLCH-only interface; added 6 new perceptual harmony modes (Tonal, Saturation, PerceptualRamp, ContrastPair, Orbit, Spiral); integrated global 12-slot swatch memory; Artist-focused UX improvements."

---

## Definition of Done

- [ ] Quality gates (cargo check, test, clippy, wasm manual) **PASS**.
- [ ] All unit tests for harmony algorithms **PASS**.
- [ ] WASM integration tests omitted by product decision; manual browser QA completed.
- [ ] No regressions: existing color consumers (LayerInspector, TraceControls) work unchanged.
- [ ] Docs (README, UI_LAYOUT_SPEC.md) **updated** with color picker details.
- [ ] CHANGELOG.md **updated** with concise entry.
- [ ] Outcome file authored: `task-outcomes/109-oklch-color-picker-harmonies.md` with summary, rationale, and any lessons learned.
- [ ] Task "Next" list cleared; any follow-ups (e.g., modal overlay integration, advanced parameter UI) converted to new task files.
- [ ] `cargo test` completes within 2 minutes; all tests green (no ignore or skip).

---

## Delightful UX Principles (Artist-Focused Design Notes)

1. **Visual Feedback**: Harmony preview strip should update in real-time as parameters change (no submit button).
2. **Discoverability**: Each harmony mode should have a brief, evocative label ("Tonal → Tints & Shades", "Orbit → Balanced Diversity", etc.) visible on hover or in a tooltip.
3. **Reduction of Friction**: Click-to-apply swatches; no extra dialogs or confirmations. Swatch removal is a small button (not prominent), allowing for quick experimentation without fear.
4. **Memorable Patterns**:
   - **Tonal** for quick light/dark families.
   - **Saturation** for intensity variation.
   - **Perceptual Ramp** for natural-looking gradients (lighter = muted, darker = rich).
   - **Spiral** for smooth, playful transitions.
5. **Swatch as Scratchpad**: The 12-slot memory feels like an artist's palette—additive (you append), FIFO (oldest gone), always visible. Encourage "paint and store" workflow.
6. **Responsive Layout**: On narrow screens, stack controls vertically; on wide screens, two-column layout (controls left, preview/swatches right).

---

## Implementation Notes for Agent

- Harmony generation is pure; leverage unit tests as your source of truth for correctness.
- ColorStripStore mutations are immutable-style; always clone-on-write. Use the provided `append`, `remove`, `clear` callbacks.
- OKLCH clamping: L ∈ [0,1], C ≥ 0 (no hard limit, but practical max ~0.4), H ∈ [0,360°) normalized by `wrap_hue_deg`.
- Design tokens: prefer `--pfse-*` variables. Reference `style/design_tokens.css` and `UI_TOKENS_CATALOG.md`.
- Test first: write harmony unit tests before implementing UI; they serve as a spec for correctness.
- Accessibility: every control must have `aria-label` or `aria-labelledby`; swatch grid must be keyboard-navigable (arrow keys, Enter to select).

