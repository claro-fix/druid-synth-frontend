 # Task 62 — Pointer & Interaction Consistency (Macro Group F)
Status: open
Owner: UI/Frontend
Branch: 62-pointer-and-interaction-consistency
Depends on: Tasks 57–61 (so new elements exist to audit)
Next:
- Cursor normalization across interactive elements
- Governance script for pointer affordances

Implementation line refs (planned edits):
- `style/components/buttons.css` (append utility classes near end of file): add `.cursor-pointer` & `.cursor-text`.
- `style/components/tabs-pips.css`: ensure pip selectors include `.cursor-pointer` (e.g., lines with `.pip-btn` or add a new rule `.pip-btn { cursor: pointer; }`).
- `style/components/activations.css`: add cursor to activation action buttons (mute/clear/zero) without affecting text inputs (keep `.coeff-input` cursor default/text).
- `style/components/history_strip.css`: add pointer to nav arrows / thumbnails (rules containing `.history-nav-btn`, `.thumb-btn`).
- `style/components/render-controls.css`: verify render/export buttons already have pointer via `.btn`; if not, add `.render-export-cluster .btn { cursor: pointer; }`.
- `src/components/pip_nav.rs`: confirm pip elements have `class="pip-btn cursor-pointer"`; add if missing around their `onclick`.
- `src/components/activation_card.rs`: coefficient input remains text; zero/mute/clear button containers get `cursor-pointer` appended to existing classes.
- `src/components/activation_pager.rs`: next/prev buttons get `cursor-pointer` if not native `<button>` with existing pointer.
- `src/components/history_nav_buttons.rs`: add `cursor-pointer` to thumbnail/button wrappers with click handlers.
- `src/components/render_export_cluster.rs`: Render & Download buttons are native `<button>` (pointer implicit); no change unless script flags.
- Governance script file: `scripts/check_pointer_affordances.sh` lines ~1-80 (new) scanning `.rs` for clickable tags lacking pointer class or whitelist comment.
- WASM test: `tests_wasm/cursor_affordance_wasm.rs` new file verifying computed style: use `window.get_computed_style(elem)?.get_property_value("cursor")` equals `pointer` for pip + activation zero button.


## Purpose
Ensure consistent cursor and hover affordances for all interactive UI elements (buttons, pips, activation actions, pagination controls), reducing ambiguity and improving perceived responsiveness. Introduce a guardrail script to prevent regression.

## Scope
- Audit and adjust cursor styles (`pointer` vs `text` vs default) for interactive vs static elements.
- Add governance script checking CSS/HTML for expected patterns.

## Invariants
- No change to underlying interaction semantics.
- Performance unaffected (simple style edits and script run in CI).

## Contracts
1. Cursor Normalization:
   - Input: user hovers interactive element.
   - Output: appropriate cursor (pointer for clickable, text for editable text fields).
2. Governance Script:
   - Input: CI run.
   - Output: fails if disallowed patterns (e.g., clickable element without pointer cursor class) detected.

## Files Expected to Change
- CSS component files: `style/components/tabs-pips.css`, `style/components/activations.css`, `style/components/history_strip.css`, `style/components/render-controls.css`, `style/components/buttons.css` (cursor declarations additions).
- Governance script: `scripts/check_pointer_affordances.sh` (new file; bash script scanning component `.rs` files for `onclick` / `Callback::from(` patterns lacking `cursor-pointer` class in proximate lines).
- HTML/Yew markup: add `class="cursor-pointer"` or reuse existing button classes; ensure inputs retain text cursor.
- CHANGELOG.md entry noting pointer affordance normalization + script guardrail.

## Style Selectors
Add (if absent) to `buttons.css` or dedicated utility file:
- `.cursor-pointer { cursor: pointer; }`
- `.cursor-text { cursor: text; }`
Disabled buttons policy: retain pointer cursor for consistent affordance (documented here) while visually muted.

## Detailed Subtasks
1. Grep inventory (`grep -R "Callback::from" src/components`).
2. Add `.cursor-pointer` class to pip buttons (`pip_nav.rs`), activation zero button (`activation_card.rs`), pagination controls (`activation_pager.rs`), thumbnail nav buttons (`history_nav_buttons.rs`).
3. Ensure coefficient input retains default or `.cursor-text`; do not override.
4. Implement script `scripts/check_pointer_affordances.sh` scanning `.rs` files; allow whitelist comment `// pointer-ok: implicit` for generated patterns.
5. Document script usage in `AGENTS.md` Quality gates section; optionally wire into CI task.
6. WASM test verifying computed style for representative elements (pip button & activation zero button).

## Acceptance Criteria
- All interactive UI elements show pointer cursor on hover (except textual input fields which use text cursor internally).
- Script passes; intentionally failing case triggers clear error message.
- Tests PASS; build PASS.

## Tests Plan
Unit/Script:
- Run governance script and assert zero violations.
WASM:
- `cursor_affordance_wasm.rs` – simulate hover (if doable) or inspect computed style for pip nav button and activation zero button.

## Edge Cases
- Disabled buttons: may retain pointer or switch to default; document chosen behavior (prefer pointer with disabled visual state for consistency or default cursor—define and implement).

## Risks & Mitigations
- Script false positives: tune regex; allow whitelist file if needed.

## Rollback
- Remove script and revert cursor utility classes.

## Definition of Done
- Outcome file: `task-outcomes/62-pointer-and-interaction-consistency.md`.
