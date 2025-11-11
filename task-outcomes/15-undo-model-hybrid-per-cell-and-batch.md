# Outcome — Task 15: Hybrid Undo Model (per-cell + batch) with Toast Infra

Scope
- Implement a low-surprise hybrid undo system for the Activations Grid: per‑cell circular history (depth 16) plus batch history stack (cap 64) for multi‑selection edits.
- Provide conventional shortcuts (Ctrl/Cmd+Z, Ctrl/Cmd+Shift+Z, Ctrl/Cmd+Y) routed by last change kind + selection size.
- Add destructive Counts→Binary transform surfaced via toast with inline Undo action.
- Introduce global toast infrastructure and cover critical flows with unit + wasm integration tests.

Architecture & What Changed
- Per‑cell history: `CellHistory` ring buffer storing prior values; redo cursor resets on new push.
- Batch history: Replaced previous sentinel `BatchDiff` design with explicit `BatchChange` enum variants:
  - `Set(f32)`, `Toggle`, `Scale(f32)`, `Add(f32)`, `Clamp { min, max }`, `ToBinary`.
  This removes magic NaN sentinel logic and makes future extension (e.g., Normalize) straightforward.
- Change application: Unified `apply_change` logic (value mapping fn + variant semantics) enabling deterministic undo/redo reversals.
- Shortcut routing: If last applied change was batch OR current selection size > 1 → operate on batch stack; else operate on focused cell history.
- Counts→Binary transform: Converts all selected non‑zero counts to 1.0; publishes toast "Converted counts to binary (original counts lost)" exposing Undo callback restoring pre‑transform values.
- Toast infrastructure: Added `ToastHost` provider and `ToastApi` context (queue operations: add, dismiss, clear). Toasts render with `role="status"` and `aria-live="polite"` for accessibility; optional action button executes supplied closure then dismisses.
- Persistence: Kept activation value storage unchanged except using helper for clearing; undo state intentionally ephemeral (not serialized) per design.
- CSS test overrides: Injected (wasm tests only) rules to re‑enable text selection and reduce pointer interception, improving copy/paste & stability in browser harness.
- Error / race fixes: Added required `web-sys` features (`KeyboardEventInit`, `WheelEventInit`), corrected event constructor usage, avoided moving DOM nodes with `dyn_into` (using `dyn_ref`), converted viewport tests to async with polling (`wait_for_selector`) to eliminate mount races.

Files Touched (high level)
- `src/components/activations_grid.rs`: Hybrid undo core, `BatchChange` enum, Counts→Binary transform + toast trigger, keyboard routing.
- `src/components/toast.rs`: Toast provider, API types, rendering component, unit tests.
- `src/lib.rs`: Mounted `ToastHost` at root; re‑exports for test helpers.
- `tests/toast_wasm.rs`: Async integration test covering Counts→Binary + Undo toast workflow.
- `tests/viewport_interactions_wasm.rs`: Refactored to async, added polling helpers & CSS overrides (indirectly validating stability of undo shortcuts context environment).
- `Cargo.toml`: Added `web-sys` init dict feature flags; aligned wasm-bindgen versions.
- `tasks/15-undo-model-hybrid-per-cell-and-batch.md`: Updated status and task checklist (now completed).

Tests & Coverage
- Unit tests: Per‑cell history push/undo/redo (cap eviction); batch apply/undo/redo idempotency across all `BatchChange` variants; toast queue operations (add/dismiss/clear).
- Wasm tests:
  - `toast_wasm`: Verifies destructive transform shows toast, Undo restores values, toast dismissed.
  - `viewport_interactions_wasm`: (Adjacency from prior task) Ensures zoom/fit/snaps stable with new providers; async polling eliminates race conditions.
- All tests pass locally (native + wasm); build clean aside from existing benign warnings.

Acceptance Criteria Met
- Single‑cell undo cycles through that cell’s 16-depth history; independent of batch stack.
- Batch undo reverts entire multi‑selection operation atomically; redo reapplies in one render.
- Counts→Binary displays toast with Undo; Undo fully restores original counts and clears toast.
- No history corruption observed in mixed sequences (unit tests simulate interleaving per‑cell and batch changes).

Edge Cases & Handling
- Mixed mode precedence: Last change kind flag steers shortcut target; ensures intuitive immediate undo after batch even if selection now single.
- Hidden/filtered cells: Selection contraction does not mutate stored histories; undo operations skip cells no longer visible without panic.
- History caps: Oldest entries evicted deterministically; tests assert boundary behavior.

Accessibility & UX Notes
- Toast uses live region for screen readers; action buttons are focusable; ephemeral nature kept (auto-dismiss only via user action or subsequent state changes — no timeout yet, avoiding surprise).
- Destructive transform explicitly warns about loss and supplies direct reversal.

Deferred / Follow-ups
- Wasm test for multi‑select batch undo/redo & render count metric (verify single render on undo/redo) — TODO.
- Potential addition of focus management (auto focus Undo button) for first destructive toast — TODO.
- Optional new `BatchChange` variants (Normalize, Quantize) after user feedback — future.

Notes
- Undo/redo intentionally not persisted; histories reset on reload keeping deterministic initial state.
- Single render per batch maintained; per‑cell edits remain debounced (250 ms) via orchestrator unchanged.

Quality Gates
- Build: PASS
- Tests: PASS (unit + wasm)

Task Status
- Completed. Ready for squash merge into `main`.
