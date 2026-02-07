
### Disallowed Placements

- Inside buttons
- Inside menus or dropdowns
- Embedded in action icons
- As hover states for actions
- As hidden discoverability traps

---

## Iconography

### Approved Icons (in order of preference)

1. **ⓘ Info icon**
- Default choice
- Universally understood
- Neutral and non-actionable

2. **? Question mark**
- Acceptable for conceptual explanations
- Slightly more “help-oriented”

### Icon Requirements

- Must be visually secondary
- Must not resemble actionable controls
- Must be consistent across the product
- Must not animate or pulse

### Disallowed Icons

- Lightbulbs
- Books
- Tool icons
- Decorative glyphs
- Uncontained letters (bare “i”)

---

## Visual Design

- Small but legible
- Lower contrast than primary text
- Secondary color token
- No drop shadows or emphasis
- No hover animation beyond subtle highlight

The affordance must **never compete** with:
- Primary actions
- Validation states
- Error or warning indicators

---

## Interaction Model

### Desktop

- **Hover** reveals content
- **Click** pins content (optional)
- Hover-only implementations must have a keyboard equivalent

### Touch / Mobile

- **Tap** reveals content
- Dismiss on tap outside
- No swipe gestures required

### Keyboard & Accessibility

- Must be tabbable
- Must announce as “More information”
- Must expose content via screen readers
- Must not trap focus
- Must allow dismissal via keyboard

---

## Content Container Types

### Tooltip (Default)

Use when:
- Content ≤ 3 short sentences
- No scrolling required
- Dictionary-style definition

Characteristics:
- Auto-dismiss on blur
- No links
- No interactive elements

---

### Popover (Extended Context)

Use when:
- Content includes examples or bullets
- Multiple paragraphs required
- Clarification exceeds tooltip capacity

Characteristics:
- Explicit close behavior
- May include links (read-only)
- No actions or controls

---

## Content Guidelines

### Required Structure

1. **Definition first**
2. **Relevance or implication second**
3. **Concise and neutral tone**

Example:

```
Loudness Range (LRA)

Measures the variation in perceived loudness over time.
Higher values indicate greater dynamic contrast.   
```


### Content Restrictions

- No marketing language
- No implementation details
- No instructions unless unavoidable
- No historical background
- No calls to action

---

## Behavioral Expectations

Users must be able to assume:

- No application state change
- No navigation occurs
- No data mutation
- No workflow interruption
- No persistence unless explicitly pinned

Violating these expectations is considered a UX defect.

---

## Accessibility Requirements

- WCAG-compliant contrast
- Keyboard reachable
- Screen-reader discoverable
- Does not rely on hover alone
- Does not auto-dismiss while focused

Recommended ARIA usage:
- `aria-describedby`
- `role="tooltip"` or `dialog` (popover)
- Explicit focus management

---

## Taxonomy

| Scope      | Pattern              | Icon |
|-----------|----------------------|------|
| Term      | Definition Tooltip   | ⓘ |
| Field     | Inline Help          | ? |
| Section   | Context Popover      | ⓘ |
| Feature   | Learn More (Link)    | Text |

Mixing scopes is discouraged.

---

## Acceptance Criteria

A contextual information affordance is considered **correctly implemented** if:

- It is discoverable without instruction
- It does not interrupt task flow
- It does not alter state
- It is accessible via keyboard and screen reader
- It follows placement and icon rules
- It contains only relevant, scoped content

---

## Design Principle Summary

These elements function as:

- Inline footnotes
- Marginalia
- Local glossary entries

They should communicate:
> “You don’t need this now — but it’s here if you want it.”

That is the success condition.
