# 65d — WASM two-trace pre-dispatch checkpoint
Status: in progress
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: GPT-5.1-Codex-Max)
Related: 65-frontend-doc-transform (epic), 65a/65b/65c
Depends on: 65a, 65b, 65c

Branch: 65d-wasm-two-trace-pre-dispatch
Task file: tasks/65d-wasm-two-trace-pre-dispatch.md
Outcome file: task-outcomes/65d-wasm-two-trace-pre-dispatch.md
## Purpose
Define the wasm-bindgen-test fixture (built/run per docs/wasm_tests_manual.md) that asserts the frontend emits a fully expanded `CanvasDocument` with two distinct traces before any backend call. Target runner = wasm-bindgen-test in browser manual mode (?manual=1), gated behind feature `force-webdriver` and compiled via scripts/build_wasm_tests.sh + static serve of target/wasm-tests.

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
- [ ] Build the wasm-bindgen-test harness following docs/wasm_tests_manual.md (feature `force-webdriver`, runner produced by scripts/build_wasm_tests.sh, manual browser mode with ?manual=1).
- [ ] Drive the UI dispatch path (not just pure helpers) and capture the pre-dispatch request body before any backend call.
- [ ] Populate the fixture traces as specified above.
- [ ] Assert: two entries exist with expected theta ranges, styles, modes, ordering, and replicator ghost=false at K=1.
- [ ] Assert: JSON serialization round-trips the assembled document.
- [ ] Keep the harness stable/flaky-free in browser manual runs; update docs/wasm_tests_manual.md if flow changes.

## Edge cases to cover
- Ensure ghost is false when K=1 so document is not empty.
- Verify color channel ordering (RGBA) matches frontend style mapping.

## Definition of Done
- [ ] Test added and passing under wasm-bindgen-test runner built via scripts/build_wasm_tests.sh and served from target/wasm-tests in manual browser mode.
- [ ] Fixture documented here and in code comments if helpful; docs/wasm_tests_manual.md updated if harness flow changes.

