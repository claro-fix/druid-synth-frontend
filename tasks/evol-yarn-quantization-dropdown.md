# Task: Evol/Yarn quantization dropdown (local, default 24)

Purpose
- Improve slider usability by allowing users to pick a quantization partition for Evolution & Yarn controls, while keeping continuous drag behavior and existing press-and-hold fine control intact.

Scope
- Add a local dropdown near the Evol/Yarn sliders to select the number of partitions (quantization denominator). This value is not persisted and always defaults to 24 on page load.
- Options: [3, 4, 5, 7, 11, 24, 48, 128, 512, 1024].
- Sliders stay continuous while dragging; values snap to the nearest multiple of 1/parts on drag end / change / blur / keyboard step.
- Press & hold behavior remains unchanged.

Non-Goals
- No persistence (always defaults to 24 when reloading the page).
- No changes to baseline save/restore semantics.

Design notes
- Introduce a pure helper `quantize_to_parts(x: f32, parts: u32) -> f32` with clamp to [0.0, 1.0].
- Attach quantization on pointer up, blur, Enter, and keyboard steps. During continuous pointer move, update a “live” value without snapping; when the interaction finalizes, commit the quantized value and trigger a render (policy permitting).
- UI label: “Quantize (parts)”. Place inline with an accessible label tied to the dropdown.
- Screen reader behavior: announce current parts and that the slider quantizes on release.

Acceptance criteria
- Default dropdown value is 24 on mount; not stored between sessions/builds.
- Changing dropdown updates the quantization denominator immediately for subsequent interactions.
- On pointerup/blur/Enter/keyboard step, the committed value equals `round(x * parts) / parts` clamped in [0, 1].
- Press & hold (fine grain) works exactly as today (no changes in sensitivity or throttling).
- Unit tests for `quantize_to_parts` covering 0.0, 1.0, midpoints, and large parts (1024).
- Wasm test: simulate drag (no snapping mid-drag) then pointerup to verify the committed value is quantized.

Test plan
- Unit: `quantize_to_parts()` happy/edge cases; tolerance 1e-6.
- Wasm: render panel, change parts to 7, drag Evol α to ~0.41, release; assert value equals 0.429 (3/7). Repeat for Yarn β with parts=48.

Risks & mitigations
- Risk: snapping could surprise users mid-drag. Mitigation: apply only on interaction end.
- Risk: press & hold path inadvertently altered. Mitigation: keep that codepath untouched; add a regression wasm test for press & hold.

Next (implementation outline)
- [ ] Add `quantize_to_parts` to a small module (e.g., `src/quantize.rs` or next to Evol/Yarn panel).
- [ ] Add local state + dropdown in `EvolYarnPanel` with default 24.
- [ ] Wire quantization on end-of-interaction events only.
- [ ] Unit tests + wasm tests.

DoD
- Build & tests pass; dropdown appears; quantization works as specified; no change to press & hold behavior.

Notes
- Keep changes additive and minimal to avoid churn in the panel and orchestrator code.
