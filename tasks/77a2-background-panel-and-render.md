# 77a2 — Background panel and render
Status: in-progress
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: AGENTS.md → workflow; tasks/77a-fix-layer-composition.md; tasks/77a1-payload-per-layer-v-and-z.md
Depends on: 77a1-payload-per-layer-v-and-z

Branch: 77a2-background-panel-and-render
Task file: tasks/77a2-background-panel-and-render.md
Outcome file (on completion): task-outcomes/77a2-background-panel-and-render.md
Next:
- Add Background panel (color chip/picker) above Layers; default transparent.
- Plumb background color into payload/render so final image uses it; trigger render on change.
- Add unit tests: default transparent; custom color applied.
- Run focused tests: `cargo test -p pf-synth-preset-editor --lib render_orchestrator::payload`

## Purpose
Provide an explicit background control (transparent by default) so compositions can render against a chosen static color without relying on implicit backgrounds.

## Scope
- In-scope: new Background panel UI; wiring to render payload/background application; render trigger on background change; unit tests.
- Out-of-scope: new blend modes, layer content changes, persistence beyond existing settings (unless required for background value).

## Assumptions & constraints
- Assumption: Background applies to the whole canvas behind all layers.
- Constraint: Default remains transparent; background is a single flat color (no gradients/images).

## Invariants & contracts
- Determinism: background color is explicitly set (or transparent) and included in render payload deterministically.
- Performance budget: minimal; no additional render passes beyond applying a flat color.
- Error handling: fallback to transparent if color parsing/state fails.
- Public API surface: none.

## Deliverables
- Code: Background panel UI; payload/render wiring for background color.
- Tests: unit tests in `render_orchestrator/payload.rs` (or adjacent) covering background defaults and overrides.
- Docs: task/outcome updates.

## Implementation plan (do not deviate)
- UI surface: add a Background panel above Layers in the Creator column (edit [src/components/split_layout.rs](src/components/split_layout.rs)). Use existing color chip/picker components to present one swatch. Default is fully transparent (rgba = 0,0,0,0). No gradients/images.
- State: store background color alongside the canvas document state (AppProvider or SplitLayout scope) and expose via context/hooks as needed.
- Payload/render plumbing: thread background color through render assembly so the orchestrator/backend applies it behind all layers. This may require extending `RenderPayload`/CanvasDocument to carry a background field and ensuring the render request includes it. Default transparent must remain unchanged when unset.
- Render trigger: changing background must trigger a render. Under auto policies, it can be an auto settings trigger; under Manual policy, dispatch an explicit render so it is not blocked.
- Tests: add unit tests in `render_orchestrator/payload.rs` (or a nearby module) that assert transparent default and a custom color are reflected in the render payload/background field. If dispatcher logic is touched, add a small test ensuring background changes lead to a render request.
- Runs: `cargo fmt`; `cargo test -p pf-synth-preset-editor --lib render_orchestrator::payload`; then `cargo test -p pf-synth-preset-editor`.

## Acceptance (verifier checklist)
- [ ] Background panel appears above Layers with a color chip/picker; default shows transparent.
- [ ] Changing background color updates rendered output and triggers a render.
- [ ] Transparent default yields transparent output; custom color is applied as static background.
- [ ] Unit tests cover default transparent and custom color cases.

## Tasks
- [ ] Implement Background panel UI (color chip/picker) above Layers.
- [ ] Thread background color into render payload/application (transparent default).
- [ ] Trigger render on background change.
- [ ] Add unit tests: default transparent; custom color applied.
- [ ] Run focused tests: `cargo test -p pf-synth-preset-editor --lib render_orchestrator::payload`.

## Tests
- Unit:
	- background_default_transparent — verifies transparent default is preserved in payload/render.
	- background_custom_color_applied — verifies chosen color appears in payload/render.
- Integration/WASM: none planned.
- Benches: none.

## Edge cases
- Invalid/none color selection falls back to transparent.
- Background change under Manual render policy triggers explicit render (not blocked by debounce policy).

## Quality gates (to be filled before merge)
- Build: cargo check — PASS/FAIL
- Examples: cargo check --examples — n/a
- Tests: cargo test — PASS/FAIL
- Lint: clippy new warnings? yes/no

## Risks & mitigations
- Risk: Background not applied in payload → add explicit assertions in tests.
- Risk: Render not triggered on background change → ensure dispatcher call and cover in tests.

## Rollback / roll-forward
- Rollback: revert Background UI and payload changes.
- Roll-forward: add persistence of background color if needed (follow-up task).

## Docs impact
- README/spec: none
- CHANGELOG: none

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated if needed
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or follow-ups filed
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored