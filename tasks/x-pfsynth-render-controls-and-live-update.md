# X — PF Synth Render Controls & Live Update
Status: in-progress
Milestone: R1 (core authoring)
Owner: claro-fix (implementation: agentic-llm)
Branch: x-pfsynth-render-controls-and-live-update
Task file: tasks/x-pfsynth-render-controls-and-live-update.md
Outcome file (on completion): task-outcomes/x-pfsynth-render-controls-and-live-update.md
Related: src/components/{pf_synth_params_panel.rs,render_scale_section.rs,render_controls.rs,split_layout.rs,render_orchestrator.rs}
Depends on: Orchestrator debounce/policy; Parameters panel; Toast infra

## Purpose
Extend the Parameters experience with explicit render control and visible output so users can: (1) edit PF Synth parameters (Evolution/Yarn/Scale), (2) see live debounced renders after edits under Auto/Hybrid policy, (3) trigger an immediate render manually regardless of policy, and (4) confirm output via an accessible image preview.

## Current Implementation (baseline)
- Parameters panel (`PfSynthParamsPanel`) provides Evolution/Yarn sliders and Scale editor with presets; baseline Save/Reset implemented with persistence keys.
- `RenderControls` component added (Render Now button + output preview placeholder/image) — not yet documented in task governance.
- Default page switched from Gallery to Easel for immediate access to parameter editing.
- Orchestrator supports `SettingsChanged` (debounced) and `ExplicitUserRequest` (immediate) paths.

## Scope
In-scope for this task:
- RenderControls polish: stable aria labels, loading state, clear placeholder before first render.
- Image preview binding to orchestrator object URL (already done) with alt text and aria-live announcement (follow-up if needed).
- Ensure debounced auto renders happen only when policy permits (Manual must not auto-render on edit; Render Now still works).
- Ensure initial mount does not auto-render until first user interaction (deterministic start state).
- Integrate activation values (when edited) into render triggers (Activation Grid already debounced; confirm or add trigger wiring).
- Add explicit render status indicator (spinner or inline busy state) that reflects orchestrator in-flight state.
- Add a "Render Args Postbox" (log) listing recent sent request payload summaries (hash short, size px, scale px, evolution/yarn pairs, policy) capped at 20, newest first.
- Accessible labeling for status (aria-live polite) and postbox list (role="log").

Out-of-scope:
- Preset CRUD (already handled in another task).
- Baseline repo preset picker (future follow-up).
- Additional params (theta mode, C param) — gated for later tasks.

## Requirements / Acceptance Criteria
- [ ] Default landing page is Easel (Parameters visible immediately).
- [ ] Render Now button (id="render-now") triggers `ExplicitUserRequest` and produces output image when backend available.
- [ ] Button shows “Rendering...” disabled state while in-flight.
- [ ] Parameter edits (Evolution/Yarn sliders, Scale input/preset) coalesce to a single debounced render under Auto/Hybrid policies.
- [ ] Under Manual policy, parameter edits do not auto-render; only Render Now causes render.
- [ ] Image preview swaps from placeholder to <img> with correct alt when first render completes.
- [ ] Accessible hints: aria-labels on button and panel; placeholder uses descriptive text.
- [ ] Baseline Save/Reset continues to function and triggers render per policy.
- [ ] No orphaned object URLs (LRU revokes on eviction; existing logic reused).
- [ ] A visible spinner or loading indicator appears during in-flight render and disappears on completion.
- [ ] A postbox log lists up to 20 recent render args with newest first, each entry showing: request id, hash (8 chars), size px, scale px, Eα/Eβ, Yα/Yβ, policy code.
- [ ] Postbox has role="log" and each entry is focusable for screen reader review.
- [ ] Status announcements use aria-live="polite" (or existing announcer) for start/finish messages.

## Data Flow
- UI edits update preset/scale state → orchestrator.request(SettingsChanged) after shared 250 ms debounce.
- Explicit Render uses orchestrator.request(ExplicitUserRequest) immediate path bypassing debounce deadlines.
- Orchestrator writes object_url state; RenderControls listens via props passed from `SplitLayout`.

## Tests
Unit:
- Debounce logic already covered indirectly via orchestrator core; add a focused test for coalescing multiple rapid SettingsChanged triggers into one execution.
- Render args capture: constructing RenderArgs summary matches expected fields and truncation rules.

Wasm:
- Editing Evolution slider three times within <250 ms leads to one render (verify via timeout & later object URL set count or latency snapshot).
- Manual policy prevents auto render after scale change; switching back to Auto triggers on next edit.
- Render Now button triggers image creation even under Manual policy.
- Placeholder present before first render; replaced afterward.
- Spinner appears while rendering and disappears when object URL set.
- Postbox shows an entry after render; capped size enforced after >20 renders (oldest removed).

## Edge Cases
- Very fast alternating slider changes: still single render due to fixed debounce deadline.
- Render button spam: multiple immediate requests skip identical hash while idle (skip metric increments).
- Backend temporarily unreachable: retry logic (already in orchestrator) surfaces error toast; image preview remains previous or placeholder.

## Accessibility
- Render Now button: aria-label="Render Now"; live status announced via existing StatusAnnouncer (ensure integration or add message hooks later).
- Image preview alt="PF Synth render"; consider adding aria-live polite region wrapping for the first render completion message.

## Next
- [ ] Add wasm tests for Render Now and debounce behavior.
- [ ] Add unit test for orchestrator coalescing (if not already covered).
- [ ] Add docs snippet (README/CHANGELOG) referencing RenderControls.
- [ ] Confirm activation value edits trigger SettingsChanged (wire if missing).
- [ ] Add optional aria-live announcement for first successful render.

## Definition of Done
- [ ] Code for RenderControls finalized and documented.
- [ ] Tests (unit + wasm) green.
- [ ] Docs updated (README + CHANGELOG Unreleased entry).
- [ ] Outcome file created summarizing changes.
- [ ] Task Next list empty or follow-ups spawned (e.g., repo baseline picker).
