# 65d — WASM two-trace pre-dispatch checkpoint
Status: completed
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: 65-frontend-doc-transform (epic), 65a/65b/65c
Depends on: 65a, 65b, 65c

Branch: 65d-wasm-two-trace-pre-dispatch
Task file: tasks/65d-wasm-two-trace-pre-dispatch.md
Outcome file: task-outcomes/65d-wasm-two-trace-pre-dispatch.md
Next:
- None (completed)

## Purpose
Define the wasm/integration fixture that asserts the frontend emits a fully expanded `CanvasDocument` with two distinct traces before any backend call. This serves as a regression guard for multi-trace styling and ordering.

## Scenario (specimen document)
- Single layer containing two traces:
	- Trace A: theta range [-SD/8, -SD/4], render mode = points (not connected), color = cyan, point size equivalent to 4 px.
	- Trace B: theta range [SD/8, SD/4], render mode = connected contour, color = magenta, stroke width 2 px.
- Placement: defaults (no additional offset/rotation) unless required by fixture; include_label = false.
- Replicator: K=1 (no extra copies), ghost=false (clamped by policy).

## Expectations
- Pre-dispatch assembled `CanvasDocument` contains two entries, ordered layer → trace → replica.
- Each entry carries its own theta range, style (color/mode/size), and placement.
- Serialization to JSON succeeds and round-trips without loss.
- No backend call is made in this test; it inspects the payload before send.

## Tasks
- [x] Build wasm/integration harness that captures the assembled request body before dispatch.
- [x] Populate the fixture traces as specified above.
- [x] Assert: two entries exist with expected theta ranges, styles, modes, and ordering.
- [x] Assert: JSON serialization round-trips the document.
- [x] Wire into wasm test runner (per docs/a11y/wasm tests guidance) and ensure it is stable/flaky-free.

## Edge cases to cover
- Ensure ghost is false when K=1 so document is not empty.
- Verify color channel ordering (RGBA) matches frontend style mapping.

## Definition of Done
- [x] Test added and passing in wasm/integration suite.
- [x] Fixture documented here and in code comments if helpful.

