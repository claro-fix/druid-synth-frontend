# 04 — CSS base and components
Status: planned
Milestone: R0 (foundation)
Owner: single-agent
Related: PLAN.md → Styling Strategy & CSS Inventory; IMPLEMENTATION.md → 04
Depends on: 03

## Purpose
Provide minimal base styles and a few reusable component classes to style the scaffolded UI deterministically.

## Scope
- Add `style/base.css` (normalize-ish, typography, layout primitives) and `style/components.css` (panel, toolbar, buttons).
- Wire classes into existing scaffold as appropriate.

## Deliverables
- `style/base.css`
- `style/components.css`
- Updated `index.html` `<link>` references

## Acceptance
- New shell uses classes; focus ring is visible and meets contrast targets.
- No layout shifts; panels render with expected spacing.

## Tasks
- [ ] Author base.css using tokens: body, headings, links, reduced motion support.
- [ ] Create component classes: `.panel`, `.panel__header`, `.toolbar`, `.btn`, `.btn--primary`, `.grid`, `.visually-hidden`.
- [ ] Integrate classes in SplitLayout placeholders (non-functional, visual only).
- [ ] Link styles after `design_tokens.css` and before existing `style.css`.

## Tests
- [ ] Manual: tab through controls; focus ring present.
- [ ] Visual smoke: check `.panel` spacing/padding.

## Dependencies
- 03

## Rollback
- Remove new CSS files and link tags.

## Notes
- Keep specificity low; avoid global overrides that would impact legacy UI unexpectedly.

## Docs impact
- README.md
	- Mention `style/base.css` and `style/components.css` and how they are layered with tokens.
- pf_synth_preset_editor_frontend_spec.md
	- Add a short reference list of provided utility/component classes (panel, toolbar, btn) and usage conventions.
- PLAN.md
	- Update CSS inventory checklist to mark base/components delivered; note any class names solidified.
- CHANGELOG.md
	- Unreleased: "Added base and component styles for the new UI shell." 
