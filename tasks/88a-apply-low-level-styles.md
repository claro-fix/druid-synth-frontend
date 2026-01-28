
# 88a — Apply Low-Level Styles: Canonical Atoms
Status: planned
Milestone: R1
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: PLAN.md → Design System Migration; IMPLEMENTATION.md → Styling Overhaul; AGENTS.md → Frontend
Depends on: 88b-apply-mid-level-styles

Branch: 88a-apply-low-level-styles
Task file: tasks/88a-apply-low-level-styles.md
Outcome file (on completion): task-outcomes/88a-apply-low-level-styles.md
Next:
- For each canonical atomic element, refactor or implement styles as specified in the canonical RFC.
- Ensure all atomic elements are visually and semantically consistent with the design system.
- Validate accessibility and interaction states for each atom.

## Purpose
To implement and refine the styles for all canonical atomic (low-level) UI elements in the PF Synth UI, ensuring full alignment with the design system’s playful, tactile, and accessible ethos. This task enumerates each atomic element as defined in the canonical RFC and requires explicit mapping and traceability for each.

## Canonical Atomic Elements (from [ideal_atomic_elements.md](../docs/ux/ideal_atomic_elements.md))

Enumerate and address each of the following atoms, referencing the canonical RFC:

1. **Button**
   - `.btn`, `.btn--primary`, `.btn--secondary`, `.btn--icon`, `.btn--disabled`
   - States: hover, focus, active, disabled
   - [See canonical: Button — ideal_atomic_elements.md]

2. **Toggle**
   - `.toggle`, `.toggle--active`, `.toggle--disabled`
   - States: hover, focus, active, disabled
   - [See canonical: Toggle — ideal_atomic_elements.md]

3. **Slider**
   - `.slider`, `.slider-thumb`, `.slider-track`, `.slider--disabled`
   - States: hover, focus, active, disabled
   - [See canonical: Slider — ideal_atomic_elements.md]

4. **Input**
   - `.input`, `.input--focused`, `.input--valid`, `.input--invalid`, `.input--disabled`
   - States: hover, focus, active, disabled, validation
   - [See canonical: Input — ideal_atomic_elements.md]

5. **Label**
   - `.label`, `.label--disabled`, `.label--error`
   - States: default, error, disabled
   - [See canonical: Label — ideal_atomic_elements.md]

6. **Icon**
   - `.icon`, `.icon--button`, `.icon--active`, `.icon--disabled`
   - States: default, active, disabled
   - [See canonical: Icon — ideal_atomic_elements.md]

7. **Checkbox**
   - `.checkbox`, `.checkbox--checked`, `.checkbox--indeterminate`, `.checkbox--disabled`
   - States: checked, indeterminate, disabled, focus
   - [See canonical: Checkbox — ideal_atomic_elements.md]

8. **Radio**
   - `.radio`, `.radio--checked`, `.radio--disabled`
   - States: checked, disabled, focus
   - [See canonical: Radio — ideal_atomic_elements.md]

9. **Switch**
   - `.switch`, `.switch--on`, `.switch--off`, `.switch--disabled`
   - States: on, off, disabled, focus
   - [See canonical: Switch — ideal_atomic_elements.md]

10. **Progress Bar**
    - `.progress`, `.progress--indeterminate`, `.progress--error`
    - States: default, indeterminate, error
    - [See canonical: Progress Bar — ideal_atomic_elements.md]

11. **Tooltip**
    - `.tooltip`, `.tooltip--visible`, `.tooltip--error`
    - States: visible, error
    - [See canonical: Tooltip — ideal_atomic_elements.md]

12. **Divider**
    - `.divider`, `.divider--vertical`, `.divider--horizontal`
    - States: default
    - [See canonical: Divider — ideal_atomic_elements.md]

13. **Avatar**
    - `.avatar`, `.avatar--small`, `.avatar--large`, `.avatar--disabled`
    - States: default, disabled
    - [See canonical: Avatar — ideal_atomic_elements.md]

14. **Badge**
    - `.badge`, `.badge--success`, `.badge--warning`, `.badge--error`, `.badge--disabled`
    - States: success, warning, error, disabled
    - [See canonical: Badge — ideal_atomic_elements.md]

15. **Spinner**
    - `.spinner`, `.spinner--small`, `.spinner--large`, `.spinner--disabled`
    - States: default, disabled
    - [See canonical: Spinner — ideal_atomic_elements.md]

For each atom above:
- Refactor or implement styles in the appropriate file under `style/components/` (e.g., `buttons.css`, `toggles.css`, etc.).
- Ensure all states and variants are covered as per the canonical RFC.
- Validate accessibility (focus rings, contrast, ARIA where needed).
- Remove redundant or legacy selectors.
- Add or update utility classes in `style/utilities/` as needed.

## References
- [Canonical Atoms RFC: ideal_atomic_elements.md](../docs/ux/ideal_atomic_elements.md)
- [Design System RFC](../docs/ux/design_system_rfc.md)
- [Canonical Molecules Task: 88b-apply-mid-level-styles.md](88b-apply-mid-level-styles.md)