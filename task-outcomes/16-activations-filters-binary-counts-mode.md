# Outcome — 16 Activations filters & Binary/Counts mode

Status: delivered (merged on branch 16-activations-filters-binary-counts-mode)
Owner: single-agent
Date: 2025-11-11

## Summary
Implemented activation filtering (value and prime ranges) and Binary/Counts modes with a clear destructive Counts→Binary transform. Ensured selection coherence (filters shrink selection deterministically) and respected muted cells during transforms. Clarified and implemented the render payload policy: backend is mute-agnostic; activations are pre-masked (zeroed) client-side before hashing and sending.

## Changes
- Core
  - `src/filters.rs`: `FilterState`, `compute_visible_indices`, `shrink_selection` with unit tests.
  - `src/core.rs`: `apply_mute`, `render_request_payload_with_mute` helper, payload/hash helpers, snapshot/view structs, unit tests (including mask application).
- UI & Orchestration
  - `src/components/activations_grid.rs`: Filters UI, Select Visible, mode toggle, Binary key handling, ToBinary skips muted; selection shrink effect.
  - `src/render_orchestrator.rs`: Uses zeroed `effective_acts` for hashing and params-path payload.
- API
  - `src/api.rs`: Legacy render path uses payload builder; params path retained.
- Docs
  - `tasks/16-activations-filters-binary-counts-mode.md`: Completed with follow-ups.
  - `task-outcomes/08-render-trigger-policy-and-user-controls.md`: Note clarifying mute policy.
  - `IMPLEMENTATION.md`: Section on mute handling before requests.
  - `README.md`: Mute handling subsection under Render orchestration details.

## Acceptance coverage
- Filtering hides cells; selection shrinks deterministically; batch ops skip hidden cells.
- Counts→Binary transform emits toast and is undoable; muted cells are not modified by the transform.
- Mode switch only triggers render when hash changes; binary→counts with no value change is a no-op (skip path covered via orchestrator hash logic).
- Resolution downsizing preserves values but excluded by mute as needed; payload zeroing ensures backend behavior matches expectation.

## Tests
- Unit
  - Filters: no-filter fast-path, bound combinations, selection shrink order preservation.
  - Transform: `ToBinary` skips muted cells.
  - Payload: `render_request_payload_with_mute` zeroes masked entries.
- Deferred (optional)
  - Explicit counts→binary subset mapping test (redundant with existing transform coverage).
  - Wasm interaction tests for filter+batch edit and mode switch undo/render count.

## Risks & mitigations
- Backend mute semantics: clarified contract keeps backend simple; client-side zeroing ensures determinism.
- Performance: filter pipeline is O(n) single-pass; selection shrink uses linear merge; no hot-path allocations beyond necessary collections.

## Outcome
Delivered feature set with deterministic behavior and documentation. Any additional wasm tests or CHANGELOG entries can be added in a follow-up without impacting public API.
