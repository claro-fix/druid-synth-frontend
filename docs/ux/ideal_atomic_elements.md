
# Ideal Atomic Elements (RFC)

## Purpose
This RFC defines the canonical set of atomic UI elements for the PF Synth Preset Editor and related projects. Atoms are the indivisible, reusable building blocks of user interfaces, each mapped to a clear, accessible, and semantically appropriate HTML structure. This document is a persistent reference for all contributors—new and experienced—ensuring consistency, accessibility, and maintainability across the codebase.

---

## Table of Contents
1. [Principles](#principles)
2. [Atomic Reference Table](#atomic-reference-table)
3. [Atomic Elements](#atomic-elements)
4. [Integration & Extension](#integration--extension)
5. [FAQ](#faq)

---

## Principles
- **Atomicity:** Each element is self-contained, with minimal dependencies.
- **Semantics:** Use the most semantically appropriate HTML element for each atom.
- **Accessibility:** Always provide labels, roles, and ARIA attributes as needed.
- **Styling:** Atoms should be styleable via CSS variables/tokens for color, animation, and spacing.
- **Reusability:** Atoms are designed to be composed into molecules and organisms.

---

## Atomic Reference Table

| #  | Name                | HTML Element(s)         | Typical Use                                  |
|----|---------------------|------------------------|-----------------------------------------------|
| 1  | Button              | `<button>`             | Actions, triggers                             |
| 2  | Input Field         | `<input>`, `<textarea>`, `<select>` | Data entry, forms                  |
| 3  | Label               | `<label>`              | Input labeling                                |
| 4  | Icon                | `<svg>`                | Visual symbol, status, action                 |
| 5  | Text (Inline)       | `<span>`               | Short, inline text                            |
| 6  | Text (Paragraph)    | `<p>`                  | Body copy, long text                          |
| 7  | Text (Outer Heading)| `<h1>`, `<h2>`, `<h3>` | Major section/page headings                   |
| 8  | Text (Inner Heading)| `<h4>`, `<h5>`, `<h6>` | Subsection/local headings                     |
| 9  | Text (Small/Hint)   | `<small>`              | Help, hint, secondary info                    |
| 10 | Text (Code/Mono)    | `<code>`, `<pre>`      | Code, monospace text                          |
| 11 | Link                | `<a>`                  | Navigation                                    |
| 12 | Checkbox            | `<input type="checkbox">` | Binary selection                        |
| 13 | Radio Button        | `<input type="radio">`    | Single selection from group              |
| 14 | Switch/Toggle       | `<input type="checkbox">` | On/off toggle (styled)                   |
| 15 | Avatar/Image        | `<img>`                | User/object image                             |
| 16 | Progress Indicator  | `<progress>`           | Activity/progress feedback                    |
| 17 | Divider/Separator   | `<hr>`                 | Visual separation                             |

---

## Atomic Elements

### 1. Button
- **Scope:** Triggers an action or event; can be standalone or within forms, toolbars, dialogs, etc.
- **HTML:** `<button>`
- **Notes:** Use `<button>` for all interactive actions; only use `<a>` for navigation. Ensure accessible labeling and keyboard focus.
- **Scope:** Triggers an action or event; can be standalone or within forms, toolbars, dialogs, etc.
- **HTML:** `<button>`
- **Scope:** Captures user text or data input; used in forms, search bars, settings, etc.
- **HTML:** `<input>`, `<textarea>`, `<select>`
- **Notes:** Use `<input>` for single-line, `<textarea>` for multi-line, and `<select>` for dropdowns. Use type attributes for specificity (e.g., `type="text"`, `type="email"`).
- **Notes:** Use `<button>` for all interactive actions; only use `<a>` for navigation.

- **Scope:** Describes or names another element, usually an input.
- **HTML:** `<label>`
- **Notes:** Always associate with a form control for accessibility.
## 2. Input Field
- **Scope:** Captures user text or data input; used in forms, search bars, settings, etc.
- **Scope:** Visual symbol representing an action, state, or object; used in buttons, lists, toolbars.
- **HTML:** `<svg>`
- **Notes:** Use inline SVG for all icons; provide `aria-label` or `title` as needed.
- **HTML:** `<input>`, `<textarea>`, `<select>`
- **Notes:** Use `<input>` for single-line, `<textarea>` for multi-line, and `<select>` for dropdowns. Use type attributes for specificity (e.g., `type="text"`, `type="email"`).
- **Scope:** Displays non-interactive, inline text content.
- **HTML:** `<span>`
- **Notes:** Use for short, inline text or labels.

## 3. Label
- **Scope:** Displays a block of text as a paragraph.
- **HTML:** `<p>`
- **Notes:** Use for body copy and longer text blocks.
- **Scope:** Describes or names another element, usually an input.
- **HTML:** `<label>`
- **Scope:** Section or page headings (major document structure).
- **HTML:** `<h1>`, `<h2>`, `<h3>`
- **Notes:** Use for top-level and major section headings. Use the appropriate level for document outline and accessibility.
- **Notes:** Always associate with a form control for accessibility.

- **Scope:** Local or subordinate headings within sections; breaks up long blocks of text with local context.
- **HTML:** `<h4>`, `<h5>`, `<h6>`
- **Notes:** Use for sub-sections, callouts, or to provide structure within a section. Maintains accessibility and semantic outline.
## 4. Icon
- **Scope:** Visual symbol representing an action, state, or object; used in buttons, lists, toolbars.
- **Scope:** Supplementary or hint text, such as descriptions or help.
- **HTML:** `<small>`
- **Notes:** Use for less prominent, secondary information.
- **HTML:** `<svg>`
- **Notes:** Use inline SVG for all icons; provide `aria-label` or `title` as needed.
- **Scope:** Inline or block code snippets.
- **HTML:** `<code>`, `<pre>`
- **Notes:** Use `<code>` for inline, `<pre>` for blocks.

## 5. Text (Inline)
- **Scope:** Navigates to another location or resource.
- **HTML:** `<a>`
- **Notes:** Use only for navigation; do not use for actions.
- **Scope:** Displays non-interactive, inline text content.
- **HTML:** `<span>`
- **Scope:** Binary selection control; used in forms, settings, lists.
- **HTML:** `<input type="checkbox">`
- **Notes:** Always pair with a `<label>`.
- **Notes:** Use for short, inline text or labels.

- **Scope:** Single selection from a group of options.
- **HTML:** `<input type="radio">`
- **Notes:** Group by `name` attribute; always pair with a `<label>`.
## 6. Text (Paragraph)
- **Scope:** Displays a block of text as a paragraph.
- **Scope:** Binary on/off control, often styled as a switch.
- **HTML:** `<input type="checkbox">`
- **Notes:** Use ARIA roles if custom; ensure clear state indication.
- **HTML:** `<p>`
- **Notes:** Use for body copy and longer text blocks.
- **Scope:** Displays a user or object image, often circular or square.
- **HTML:** `<img>`
- **Notes:** Provide `alt` text for accessibility.

## 7. Text (Outer Heading)
- **Scope:** Shows ongoing activity or completion status.
- **HTML:** `<progress>`
- **Notes:** Use `<progress>` for determinate/indeterminate progress; use ARIA attributes for custom implementations only if necessary.
- **Scope:** Section or page headings (major document structure).
- **HTML:** `<h1>`, `<h2>`, `<h3>`
- **Scope:** Visually separates content or groups.
- **HTML:** `<hr>`
- **Notes:** Use `<hr>` for thematic breaks and separators.
- **Notes:** Use for top-level and major section headings. Use the appropriate level for document outline and accessibility.

## Integration & Extension
- Atoms are composed into molecules and organisms (see: Ideal Web Molecules RFC).
- When extending or proposing new atoms:
	- Ensure the element is truly atomic (cannot be split further without losing meaning).
	- Document scope, HTML, accessibility, and usage notes.
	- Reference this RFC in PRs or design docs.

---

## FAQ

**Q: Can I add a new atomic element?**
A: Only if it is not already represented and meets the atomicity and accessibility principles. Propose via RFC or PR.

**Q: How do I know which atom to use?**
A: Use the most semantically appropriate element for the content or interaction. Reference the table above.

**Q: What if I need a variant?**
A: Use the closest matching atom and extend with classes or attributes. Do not create new atoms for style-only differences.

---

This RFC is a living document. All contributors are encouraged to propose improvements to keep our atomic design system robust, accessible, and easy to use.
## 8. Text (Inner Heading)
- **Scope:** Local or subordinate headings within sections; breaks up long blocks of text with local context.
- **HTML:** `<h4>`, `<h5>`, `<h6>`
- **Notes:** Use for sub-sections, callouts, or to provide structure within a section. Maintains accessibility and semantic outline.


## 9. Text (Small/Hint)
- **Scope:** Supplementary or hint text, such as descriptions or help.
- **HTML:** `<small>`
- **Notes:** Use for less prominent, secondary information.

## 10. Text (Code/Monospace)
- **Scope:** Inline or block code snippets.
- **HTML:** `<code>`, `<pre>`
- **Notes:** Use `<code>` for inline, `<pre>` for blocks.

## 11. Link
- **Scope:** Navigates to another location or resource.
- **HTML:** `<a>`
- **Notes:** Use only for navigation; do not use for actions.

## 12. Checkbox
- **Scope:** Binary selection control; used in forms, settings, lists.
- **HTML:** `<input type="checkbox">`
- **Notes:** Always pair with a `<label>`.

## 13. Radio Button
- **Scope:** Single selection from a group of options.
- **HTML:** `<input type="radio">`
- **Notes:** Group by `name` attribute; always pair with a `<label>`.

## 14. Switch/Toggle
- **Scope:** Binary on/off control, often styled as a switch.
- **HTML:** `<input type="checkbox">`
- **Notes:** Use ARIA roles if custom; ensure clear state indication.

## 15. Avatar/Image
- **Scope:** Displays a user or object image, often circular or square.
- **HTML:** `<img>`
- **Notes:** Provide `alt` text for accessibility.

## 16. Progress Indicator
- **Scope:** Shows ongoing activity or completion status.
- **HTML:** `<progress>`
- **Notes:** Use `<progress>` for determinate/indeterminate progress; use ARIA attributes for custom implementations only if necessary.

## 17. Divider/Separator
- **Scope:** Visually separates content or groups.
- **HTML:** `<hr>`
- **Notes:** Use `<hr>` for thematic breaks and separators.

---

## Integration Principles
- **Atomicity:** Each element is self-contained, with minimal dependencies.
- **Semantics:** Use the most semantically appropriate HTML element for each atom.
- **Accessibility:** Always provide labels, roles, and ARIA attributes as needed.
- **Styling:** Atoms should be styleable via CSS variables/tokens for color, animation, and spacing.

---

This list forms the foundation for building molecules and organisms in the atomic design system. Each atom should be implemented with accessibility, reusability, and clarity in mind.
