# Task: sidebar-ia-and-empty-state

Status: Open (awaiting approval)
Branch: sidebar-ia-and-empty-state
Owner: (unassigned)

Purpose
Clarify the left sidebar information architecture and provide a clear first-render path with an accessible empty state, without changing render outputs or backend contracts.

User stories
- As a new user, I can tell where to set size and parameters (Eα/Eβ/Yα/Yβ, C) because sections are clearly labeled.
- As a new user, I can get to my first render within three clicks and see visible feedback (spinner, status line).
- As a keyboard user, I can navigate all controls in the sidebar with clear focus indication and discover the “Render Now” button without guesswork.
- As a screen-reader user, I understand what Baseline does from the helper text and whether “Reset to Baseline” is available.
- As a returning user, I can immediately see whether the app is idle or busy and what the last render’s basic status is from the status line.

Quantifiable outcomes (acceptance metrics)
- First-render path ≤ 3 interactions from a fresh load: (1) choose size, (2) adjust parameter or click Render Now, (3) see a render.
- Empty state provides an explicit call-to-action with copy including “Render Now”.
- Section headers exist and are visible for: Render Size, Parameters, Baseline, Render Controls.
- Status line appears adjacent to Render Now and updates on success ("<size_px> px • <policy> • <debounc_ms> ms").
- No vertical/overflow debug text appears along the gutter or sidebar under default build.

Scope (in)
- Sidebar visual grouping (headers, spacing, tokens), helper text for Baseline, and status line placement.
- Empty state content + guidance in the main canvas when no render exists.
- Minor toolbar grouping copy and discovery hints (no structural changes to shortcuts).

Scope (out)
- New rendering features, hash changes, or backend API changes.
- Modal dialogs; stick to inline details/summary for metadata where needed.

Acceptance criteria
- Sidebar sections are labeled and visually distinct using existing tokens.
- “Intensity C” label replaces a lone “c”; range [0–1] is indicated with a short helper text.
- Baseline block includes a one-liner description; Reset is disabled when no baseline exists.
- Render Controls block contains Render Now, spinner during in-flight, and a static status line.
- Canvas empty state shows a CTA and brief guidance.
- Accessibility: headings are programmatic, buttons are focus-visible, and status line uses role=note or aria-hidden (no aria-live).

Tests (minimum)
- Unit: status line formatter produces expected string for size/policy/debounc_ms.
- Wasm (optional smoke): DOM contains section headers and empty-state CTA on first load; Render Now presence is asserted.

Risks & mitigations
- Visual churn: keep changes token-driven and isolated to the sidebar + empty state to minimize regressions.
- A11y regressions: run through a quick keyboard sweep; defer full audits to a future dedicated task if needed.

Definition of done
- Acceptance criteria satisfied; tests added/updated as above.
- Build and tests green; no new warnings where practical.
- CHANGELOG Unreleased updated with a short note under UI.
- Outcome file created under `task-outcomes/sidebar-ia-and-empty-state.md` on completion.

Next
- Approve this task scope and copy.
- Create the branch `sidebar-ia-and-empty-state`.
- Implement staged changes: headers/spacing → empty state copy → status line positioning.
