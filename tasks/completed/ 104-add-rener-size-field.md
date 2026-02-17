
# 104 — Add image size dropdown to Creator controls
Status: in-progress
Milestone: R0
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: TASK_OPENING_CLOSING_WORKFLOW.md → tasks/ workflow; AGENTS.md → frontend
Depends on: none

Branch: 104-add-render-size-field
Task file: tasks/ 104-add-rener-size-field.md
Outcome file (on completion): task-outcomes/104-add-render-size-field.md
Next: add the select UI near Download; share `PRESETS`; wire onchange to render size

## Purpose
Copy the Export page's image-size preset dropdown into the Creator/Synthesizer controls so creators can select the output image size from the main editor UI. This duplicates the existing Export control visually but must remain functionally identical (shared values + same state/update behavior).

## Scope
- In-scope: UI select added to the creator sidebar near the Download button; wiring to the existing size state or render dispatcher; adding `data-testid` and ARIA label.
- Out-of-scope: changing export semantics, persistence of the preference, or introducing a separate independent size state.

## Assumptions & constraints
- Assumption: `PRESETS` currently defined in `src/components/canvas_settings_section.rs` is the authoritative list of sizes.
- Constraint: The new control must use the exact same preset values and update the same width/height/render pipeline as the Export page (no desync allowed).

## Invariants & contracts
- Determinism: Selecting a preset deterministically computes width/height (identical algorithm to `canvas_settings_section`).
- Performance budget: UI change is trivial; no heavy compute.
- Error handling: Invalid selections should be clamped/ignored; invalid inputs are not introduced by this select.
- Public API surface: none — internal UI wiring only.

## Shared location for `PRESETS` (recommended)

Recommended canonical location: `src/components/presets.rs`.

Reasoning:
- `PRESETS` is a UI concern referenced by components under `src/components/*` (for example `canvas_settings_section.rs` and the creator sidebar). Placing the constant in `src/components/presets.rs` follows the existing code organization and keeps component-scoped constants together.
- A small module makes it simple to test and import from multiple places without introducing a larger cross-cutting crate.

Suggested public API in `src/components/presets.rs`:

```rust
// src/components/presets.rs
pub const PRESETS: &'static [u32] = &[
		128, 256, 512, 768, 1024, 1400, 1920, 2560, 3840, 4096, 5120, 5600,
];

// Optional small test
#[cfg(test)]
mod tests {
		use super::PRESETS;
		#[test]
		fn presets_sorted() {
				assert!(PRESETS.windows(2).all(|w| w[0] < w[1]));
		}
}
```

Import sites should use an absolute path inside the crate, for example:

```rust
use crate::components::presets::PRESETS;
```

Migration steps:
- Add `src/components/presets.rs` and export `PRESETS` as shown above.
- Replace the local `PRESETS` constant in `src/components/canvas_settings_section.rs` with `use crate::components::presets::PRESETS;` and remove the local definition.
- Update any other files (e.g., the new creator select) to import `PRESETS` from the shared module.

## Styling guidance (match `UI_STYLE_GUIDE` and tokens)

When adding the `Image size` select to the creator/sidebar, follow these style rules to remain consistent with the design system:

- Use existing form control classes: `class="input input--select"` for the `<select>` so it inherits global form styling.
- Provide an explicit label element above the select with text `Image size` and ensure the label is associated via `for` and the select's `id` for accessibility.
- Add `aria-label="Image size"` and `data-testid="image-size-select"` on the `<select>` for testing and screen-reader clarity.
- Spacing and layout:
	- Place the select inside the same `.controls-group` or `.panel-section` blocks used elsewhere in the left sidebar so spacing is consistent.
	- Use the spacing tokens for gaps (e.g., `--pfse-spacing-2` / `.gap-2`) and follow `8px` rhythm.
	- Align vertically with the Download button; place them in a `.row` with `gap-2` to match other toolbar/control rows.
- Control sizing and hit target:
	- Use the control height token `--pfse-control-height-md` (32–36 px) to keep hit target >= 40 px when combined with padding; prefer existing `.input` styles.
- Colors and focus:
	- Do not hard-code colors; rely on tokens from `style/design_tokens.css` (for example `--pfse-surface-primary` for background and `--pfse-text-high` for label text).
	- Ensure focus rings use `--pfse-focus-ring-color` and `--pfse-focus-ring-width` tokens.
- Component CSS placement:
	- Put any component-specific CSS in `style/components/creator.css` (or augment `style/components/canvas.css` if the select visually belongs to the canvas area). Follow the repo's ownership rules: component classes belong in `style/components/*.css`.
- Visual parity:
	- The select must look and behave the same as `canvas_settings_section` selects (same font, padding, dropdown caret, and hover/active states).

## Implementation notes
--------------------
[...] (unchanged)

## Deliverables
- Code: `src/components/split_layout.rs` (or `src/components/render_export_cluster.rs`) — add select + handler.
- Tests: unit test(s) for shared `PRESETS` presence; integration check that selection emits `RenderRequest::SizeChanged`.
- Docs: update task-outcomes and a brief README note if desired.

## Acceptance (verifier checklist)
- [ ] Visible `Image size` select appears next to Download (data-testid: `image-size-select`).
- [ ] Options match `PRESETS` exactly and are ordered.
- [ ] Selecting an option updates width/height state or emits `RenderRequest::SizeChanged` (same behavior as Export page).
- [ ] `aria-label="Image size"` present and select is keyboard accessible.

## Tasks
- [ ] Expose or centralize `PRESETS` so both components share the same constant.
- [ ] Add select markup to the Creator sidebar beside the Download button using `class="input input--select"`.
- [ ] Wire `onchange` to existing preset handler or adapter that calls the same `set_dimensions`/render trigger.
- [ ] Add `data-testid="image-size-select"` and `aria-label`.
- [ ] Run `cargo check` and manual browser verification.
- [ ] Add `task-outcomes/104-add-render-size-field.md` on completion.

## Tests
### Unit:
- `presets_shared` — ensures `PRESETS` contains expected canonical values (128,256,512,768,1024,1400,1920,...)

### Integration/WASM:
- `image_size_select_triggers_render` — verifies that changing the select in the creator UI schedules a size-changed render request.

## Edge cases
- If `PRESETS` is private, create a small shared module `src/components/presets.rs` and import from both places.
- If the creator sidebar's render state is decoupled from the Export page, implement an adapter callback that writes to the canonical width/height `UseStateHandle`.

## Quality gates (to be filled before merge)
- Build: `cargo check` — PASS
- Tests: `cargo test` — PASS
- Lint: `cargo clippy` — no new warnings (or justify)

## Risks & mitigations
- Risk: Duplicate constants cause desync → Mitigate: centralize `PRESETS` into a shared module.
- Risk: Wiring to the wrong state creates two independent sizes → Mitigate: wire to the same `UseStateHandle` or render dispatcher.

## Rollback / roll‑forward
- Rollback: revert edits to `split_layout.rs` and/or `render_export_cluster.rs`; restore prior behavior.
- Roll‑forward: if UI needs polishing, create a follow-up small task for a11y/focus/visual spacing.

## Docs impact
- README.md — optional: add a short note about the in-editor `Image size` control.
- CHANGELOG.md — Unreleased: “Add in-editor Image size preset selector next to Download.”

## Definition of Done
- [ ] `cargo check` and `cargo test` complete successfully
- [ ] Task outcome file authored and placed under `task-outcomes/`
- [ ] UI manually verified in browser (select updates size; download reflects chosen size)


