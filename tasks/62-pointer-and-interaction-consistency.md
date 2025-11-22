# Task 62 — Pointer & Interaction Consistency (Macro Group F)
Status: open
Owner: UI/Frontend
Branch: 62-pointer-and-interaction-consistency
Depends on: Tasks 57–61 (so new elements exist to audit)
Next:
- Cursor normalization across interactive elements
- Governance script for pointer affordances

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
