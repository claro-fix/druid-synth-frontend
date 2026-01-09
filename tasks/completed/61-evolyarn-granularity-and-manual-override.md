# 61 — Evol/Yarn Slider Granularity & Manual Override
Status: complete
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: README.md → Evol/Yarn panel section; AGENTS.md → frontend tasks
Depends on: none

Branch: 61-evolyarn-granularity-and-manual-override
Task file: tasks/61-evolyarn-granularity-and-manual-override.md
Outcome file (on completion): task-outcomes/61-evolyarn-granularity-and-manual-override.md
Next:
- (Follow-up) Add binary search optimization for large custom N (>256) if user demand.
- (Follow-up) Implement tooltip/help text clarifying tie-up snap behavior.
- Execute WASM interaction tests (dropdown, custom, override, snapping) — placeholder created.

## Purpose
Introduce configurable slider granularity and manual numeric override for Evolution & Yarn parameters to aid precise selection of stable values within [0,1].

## Scope
- In-scope: Enum, granularity computation, snapping, UI dropdown, custom N input, manual override interaction, persistence, tests, docs.
- Out-of-scope: Pair locking (separate task), backend changes, audio cues.

## Assumptions & constraints
- Sliders already range [0,1]; granularity provides snapping on release (does not restrict continuous drag).
- Custom N positive integer; clamp large N (e.g. >5000) for perf.
- Formatting uses `format_compact_f32`.

## Invariants & contracts
- Determinism: Breakpoints = { i/N | i = 0..N }, stable order.
- Performance: Precompute and memoize breakpoints vector; O(1) snap via binary search or linear if small N.
- Error handling: Invalid custom N rejected with inline error + toast; manual override rejects out-of-range or non-numeric.
- Public API: `pub enum GranularityUnits { Preset(u16), Custom(usize) }` (final shape TBD) + `to_value()`; helper `snap(value, &[f32])`.

## Deliverables
- Code: `src/granularity.rs`, updates to `evolyarn_panel.rs`.
- Tests: unit (breakpoints length, snap logic); wasm (dropdown options, custom input, override commit, snapping behavior).
- Docs: README granularity subsection; CHANGELOG entry.

## Acceptance (verifier checklist)
- [ ] Dropdown options: 2,3,5,6,7,11,15,35,77, Custom (data-testid `granularity-select`).
- [ ] Selecting preset updates breakpoints (len N+1) and future drag/blur snaps to nearest.
- [ ] Custom reveals input (data-testid `granularity-custom-input`) with validation.
- [ ] Manual override: clicking value display opens inline input (role=textbox) with Enter commit / Esc cancel.
- [ ] Snap logic: value at drag end/blur = nearest breakpoint (ties round up) within threshold.
- [ ] ARIA: dropdown has aria-label; override textbox has aria-invalid on error.
- [ ] No console errors.

## Tasks
- [ ] Implement enum + helper functions
- [ ] Persistence wiring (serialize preset/custom)
- [ ] Dropdown UI + custom input validation
- [ ] Manual override component & focus management
- [ ] Snapping integration with existing slider events
- [ ] Unit tests (breakpoints, snap tie, large N clamp)
- [ ] WASM tests (UI presence + interactions)
- [ ] Docs & CHANGELOG updates
- [ ] Outcome file

## Tests
- Unit:
  - `breakpoints_generation` — N=12 -> len 13 first=0 last=1
  - `snap_exact_breakpoint` — returns same value
  - `snap_midpoint_round_up` — tie rounds upward
  - `custom_large_clamped` — N=10_000 clamps to 5000 (if clamp implemented)
- WASM:
  - `granularity_dropdown_wasm`
  - `granularity_custom_input_wasm`
  - `manual_override_commit_wasm`
  - `slider_snap_wasm`

## Edge cases
- N=1 binary breakpoints {0,1}
- N large near clamp boundary
- Manual override blank/NaN/negative/>1

## Quality gates
- Build: cargo check PASS
- Tests: cargo test PASS
- Lint: clippy no new warnings (or justified)

## Risks & mitigations
- Large N performance → clamp & memoization
- Usability of snapping confusion → tooltip/help text

## Rollback / roll-forward
- Rollback: remove `granularity.rs` and UI references
- Roll-forward: add granular visual markers along slider or preview overlay

## Docs impact
- README.md — add Granularity subsection
- CHANGELOG.md — Unreleased line for granularity & override

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests green
- [ ] Docs updated
- [ ] Outcome file added
- [ ] Next cleared or follow-ups created
