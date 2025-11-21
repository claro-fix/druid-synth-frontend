# Task 55 – Sidebar Usability & Activations Grid Redesign

## Goal
Restore functional impact of Intensity C, Evolution (Eα/Eβ) and Yarn (Yα/Yβ) parameters on renders and modernize the Activations Grid for clarity and expressiveness. Introduce a compact 2×3 paged grid with per-cell float editing (including negatives) and action affordances (inc/dec, clear, mute), enabling removal of prime min/max inputs.

## Background / Problems
- Intensity C edits appear to have no effect on rendered output (suspect: not wired into render args/hash or shader pipeline).
- Evolution & Yarn sliders likewise produce no visible difference (potential missing propagation from preset to orchestrator/runtime or ignored in downstream math).
- Activations Grid UI is dense; current model only supports non-negative values (>=0). Need ability to express negative coefficients (e.g. -1.0, -3.14) for extended synth behavior.
- Prime min/max range inputs clutter sidebar; a paginated presentation can cover entire activation domain without manual range cropping.

## In-Scope Changes
1. Parameter Wiring Fixes:
   - Trace render pipeline (`render_orchestrator`, any args struct, backend request) and ensure C, evolution, yarn values are included in: hash, request payload, and any conversion steps to downstream rendering.
   - Update hashing / cache key to incorporate these parameters (maintaining determinism).
   - Add unit tests asserting different C/E/Y values produce distinct hash IDs / render args.
2. Activations Grid Redesign:
   - Switch layout to 2 rows × 3 columns = 6 cells per page.
   - Pagination: next/prev, page index display (`Page X of Y`), clamp on activation length changes.
   - Each cell card: shows prime index, editable float (text input), inc (+) / dec (−) buttons (configurable step: default 1.0), clear (set 0.0), mute toggle.
   - Support negative values: remove `.max(0.0)` clamps; adapt visual state classification (`Active` when value !=0? or use sign-based styling: Positive/Negative/Mute?).
   - Update batch operations logic to allow negative scales/additions and preserve sign.
3. Data Model Adjustments:
   - Remove non-negative enforcement in `apply_change` helpers; allow values in a configured range (initial: [-12.0, 12.0]). Clamp only on extreme out-of-range edits; toast on clamp event.
   - Extend `BatchChange` semantics (Scale/Add) to permit negative outcomes without forced zero.
4. UI/Accessibility:
   - Add per-cell input `aria-label` reflecting prime and value (including sign).
   - Maintain undo/redo histories; include negative transitions.
   - Pagination controls with `data-testid`: `pager-prev`, `pager-next`, `pager-label`.
   - New test IDs: `activation-cell-{prime}`; inc/dec buttons: `cell-inc-{prime}`, `cell-dec-{prime}`; clear: `cell-clear-{prime}`; mute: `cell-mute-{prime}`.
5. Sidebar Simplification:
   - Remove prime min/max UI elements (if present) once pagination confirmed.
   - Adjust README panel description to reflect redesigned grid and negative support.
6. Persistence & Hashing:
   - If activation values are persisted/have hashing, ensure negative values produce distinct stable hashes.
   - Document new normalization rules for activation values ([-12, 12] clamp only; no silent floor to 0).
7. Testing:
   - Unit: hash changes with C/E/Y variations; apply_change negative path; clamp extremes.
   - Integration (wasm): pagination navigation, negative value entry, inc/dec step, clear/mute behaviors, distinct render snapshots when parameters differ.
8. Docs Update:
   - README.md: update Activations Grid section; remove min/max range references.
   - AGENTS.md: add invariant about activation value range and negative support.
   - Panels spec / history docs if needed.

## Out-of-Scope
- Advanced batch edit tooling (multi-select negative scaling beyond existing operations).
- Dynamic step sizing UI (keep 1.0 step for this task).
- Domain/theta panel changes.

## Rationale
Improves expressiveness (negative coefficients), restores missing parameter influence on synthesis output, and declutters sidebar by replacing range cropping with intuitive pagination.

## Acceptance Criteria
- C, evolution, yarn values demonstrably affect render args/hash (tests show distinct hashes/args when they differ).
- Activations grid shows 6 cells per page with working pagination.
- Cell UI supports: edit float (positive/negative), inc, dec, clear, mute; updates state and triggers appropriate renders (policy-respecting).
- Negative activation values stored and rendered; visual state distinguishes Muted vs Positive vs Negative (specify CSS classes: `cell--pos`, `cell--neg`, `cell--muted`).
- Batch operations preserve sign; no forced zero unless explicitly cleared.
- Prime min/max inputs removed from sidebar UI.
- Updated docs and agent guide reflecting new behavior & constraints.
- All tests (unit + wasm) updated/passing.

## Risks & Mitigations
- Hash instability: ensure order & float formatting canonical (e.g., fixed precision or raw bits) to avoid false cache misses.
- Wide negative ranges could introduce unexpected synthesis extremes: start with conservative clamp [-12,12]; surface toast when clamped.
- Pagination could reduce discoverability of later primes: provide total pages indicator and keyboard shortcuts (future task).

## Implementation Phases
1. Trace & wire parameter influence (C/E/Y) into render args & hash; add tests.
2. Refactor grid data path to allow negatives; adjust apply_change & visual state; implement per-cell UI actions.
3. Pagination & layout update (2×3); remove prime min/max UI.
4. Add new CSS classes & accessibility labels; sign-based styling.
5. Tests (unit + wasm) for new behaviors.
6. Docs updates and outcome summary.

## Test Plan (Detail)
- Unit:
  - `hash_differs_on_param_change()` using several C/E/Y combinations.
  - `apply_change_negative_values()` ensures Scale/Add operations propagate sign.
  - `clamp_extremes()` sets value beyond bounds and clamps with returned previous state; check toast emission (mock or flag).
- WASM:
  - `grid_pagination_basic.rs`: asserts 6 cells, page label text, prev/next clamping.
  - `grid_negative_values.rs`: enters -3.14, verifies render trigger, status line update.
  - `grid_cell_actions.rs`: inc/dec mutual correctness, clear sets 0.0, mute toggles visual class.

## Next (initial checklist)
- [ ] Parameter wiring analysis (render path)
- [ ] Hash struct update & tests
- [ ] Grid negative value support
- [ ] Cell action buttons
- [ ] Pagination implementation
- [ ] Remove prime min/max UI
- [ ] Remove selection button (no batch selection; single-cell history remains)
- [ ] Docs update
- [ ] Outcome file
