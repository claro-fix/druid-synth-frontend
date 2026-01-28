
# Ideal Web Molecules (RFC)

## Purpose
This document defines the canonical set of UI "molecules" for the PF Synth Preset Editor and related projects. Molecules are functional, reusable interface patterns composed of atomic elements (see: Ideal Atomic Elements). This RFC is a persistent reference for all contributors—new and experienced—ensuring consistency, accessibility, and maintainability across the codebase.

---

## Table of Contents
1. [Principles](#principles)
2. [Molecule Reference](#molecule-reference)
3. [Accessibility & Semantics](#accessibility--semantics)
4. [Extending Molecules](#extending-molecules)
5. [FAQ](#faq)

---

## Principles
- **Atomic Foundation:** Molecules are built from atomic elements (see: Ideal Atomic Elements, items 1–17).
- **Minimalism:** Use the smallest, most semantic set of HTML elements for each molecule.
- **Accessibility:** All molecules must be accessible by default (labels, roles, keyboard, ARIA as needed).
- **Reusability:** Molecules are composable and context-agnostic.
- **Clarity:** Each molecule has a clear, focused purpose and usage guidance.

---

## Molecule Reference

### 1. Labeled Input
- **Atoms Used:** Label (3), Input Field (2: `<input>`, `<textarea>`, `<select>`)
- **HTML:**
	```html
	<label for="id">Label</label>
	<input id="id" type="text" />
	<!-- or <textarea id="id"></textarea> or <select id="id"></select> -->
	```
- **Accessibility:** Always associate label with input via `for`/`id`.
- **Variants:** With help text (add `<small>`), with icon (see Input with Icon).

### 2. Button Group
- **Atoms Used:** Button (1)
- **HTML:**
	```html
	<div role="group">
		<button>Action 1</button>
		<button>Action 2</button>
	</div>
	```
- **Accessibility:** Use `role="group"` for related actions.
- **Variants:** Segmented, toggle, or icon buttons.

### 3. Input with Icon
- **Atoms Used:** Input Field (2), Icon (4)
- **HTML:**
	```html
	<div class="input-icon">
		<svg><!-- icon --></svg>
		<input type="text" />
	</div>
	```
- **Accessibility:** Icon must not interfere with input labeling; use `aria-hidden` if decorative.
- **Variants:** Icon as suffix, validation state icon.

### 4. Form Row
- **Atoms Used:** Label (3), Input Field (2), Text (Small/Hint, 9), Text (Inline, 5)
- **HTML:**
	```html
	<div class="form-row">
		<label for="id">Label</label>
		<input id="id" />
		<small>Help or error message</small>
	</div>
	```
- **Accessibility:** Error/help text should be linked via `aria-describedby`.

### 5. Card
- **Atoms Used:** Section (container), Text (Heading, 7/8), Text (Paragraph, 6), Button (1)
- **HTML:**
	```html
	<section class="card">
		<h2>Title</h2>
		<p>Content</p>
		<button>Action</button>
	</section>
	```
- **Accessibility:** Use heading levels appropriate to document outline.

### 6. List Item
- **Atoms Used:** List Item (`<li>`), Text (Inline, 5), Icon (4), Checkbox (12), Button (1)
- **HTML:**
	```html
	<li>
		<span>Item</span>
		<svg><!-- icon --></svg>
		<input type="checkbox" />
		<button>Action</button>
	</li>
	```
- **Accessibility:** Use `<ul>` or `<ol>` as parent; label controls clearly.

### 7. Avatar with Status
- **Atoms Used:** Avatar/Image (15), Text (Inline, 5)
- **HTML:**
	```html
	<div class="avatar-status">
		<img src="avatar.png" alt="User" />
		<span class="status-dot" aria-label="Online"></span>
	</div>
	```
- **Accessibility:** Status dot should have an accessible label.

### 8. Modal Header
- **Atoms Used:** Text (Heading, 7/8), Button (1)
- **HTML:**
	```html
	<header class="modal-header">
		<h2>Dialog Title</h2>
		<button aria-label="Close">×</button>
	</header>
	```
- **Accessibility:** Close button must have an accessible label.

### 9. Progress Bar with Label
- **Atoms Used:** Progress Indicator (16), Text (Inline, 5)
- **HTML:**
	```html
	<div class="progress-group">
		<progress value="50" max="100"></progress>
		<span>50%</span>
	</div>
	```
- **Accessibility:** Use `aria-valuenow`, `aria-valuemax` if custom.

### 10. Toggle Row
- **Atoms Used:** Label (3), Switch/Toggle (14), Text (Small/Hint, 9)
- **HTML:**
	```html
	<div class="toggle-row">
		<label for="toggle">Enable feature</label>
		<input id="toggle" type="checkbox" />
		<small>Optional description</small>
	</div>
	```
- **Accessibility:** Label must be associated with toggle.

### 11. Alert/Message
- **Atoms Used:** Text (Paragraph, 6), Icon (4), Button (1) (optional)
- **HTML:**
	```html
	<div role="alert">
		<svg><!-- icon --></svg>
		<p>Message text</p>
		<button>Dismiss</button>
	</div>
	```
- **Accessibility:** Use `role="alert"` for urgent messages.

### 12. Tooltip
- **Atoms Used:** Text (Small/Hint, 9)
- **HTML:**
	```html
	<span role="tooltip">Tooltip text</span>
	```
- **Accessibility:** Tooltip must be linked to trigger via `aria-describedby`.

### 13. Badge
- **Atoms Used:** Text (Inline, 5)
- **HTML:**
	```html
	<span class="badge">New</span>
	```
- **Accessibility:** Provide context if badge meaning is not obvious.

---

## Accessibility & Semantics
- Always use semantic HTML for structure and meaning.
- Use ARIA roles and attributes only when native semantics are insufficient.
- Ensure all interactive elements are keyboard accessible.
- Link labels and descriptions using `for`, `id`, and `aria-*` as appropriate.

---

## Extending Molecules
- Propose new molecules via RFC or PR, referencing atomic elements by number and name.
- Molecules should be documented with:
	- Purpose and context
	- Atoms used (by number and name)
	- Example HTML
	- Accessibility notes

---

## FAQ

**Q: Can I add a new molecule?**
A: Yes, but follow the extension process above and ensure it meets the principles.

**Q: What if I need a variant?**
A: Document the variant under the base molecule, not as a new molecule, unless it is widely reused.

**Q: How do I know which atoms to use?**
A: Reference the Ideal Atomic Elements doc and use the most semantically appropriate atom for each part.

---

This RFC is a living document. All contributors are encouraged to propose improvements to keep our UI system robust, accessible, and easy to use.
