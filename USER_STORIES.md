# PF Synth Preset Editor — User Stories and E2E Flows

For implementation notes and contributor workflow, see `AGENTS.md` and `LLM_CONTEXT.md`.

## Personas
- Editor: internal user designing PF synth presets; single-user environment.

## Definitions
- Preset: Valid PfSynthPreset JSON (structural fields only define identity).
- Hash: SHA-256 of canonicalized structural preset JSON.
- Index: name → hash mapping, stored at `data/index-local.json` (default).

## Global Acceptance
- Deterministic hashing and rendering (same input → same output).
- All API responses validated: correct status codes, typed JSON errors.
- Frontend accessible (keyboard, ARIA, WCAG AA) and responsive.

---

## Story 1: Browse and load existing presets
As an Editor, I can see the list of saved presets and load one by clicking its name.

Acceptance:
- GET /api/presets returns `{ entries: [{ name, hash }] }`.
- List displays names sorted by name; clicking loads `/api/presets/:hash`.
- Loaded preset populates all panels; preview triggers `POST /api/render_doc` (small).
- Error cases: 404 shows inline toast and disables preview.

E2E:
1) Start app → fetch list → display entries.  
2) Click an entry → fetch preset → render small PNG → show.

---

## Story 2: Edit activation coefficients (binary)
As an Editor, I can toggle binary activation coefficients and see the preview update.

Acceptance:
- Grid shows prime and value; binary toggle with Space/Click.
- Undo buffer per cell (depth 16); Ctrl+Z/Y works on focused cell.
- Debounced 250ms POST /api/render_doc; cancels in-flight on new change.

E2E:
1) Focus cell for prime 5 → Space toggles 0↔1.  
2) Ctrl+Z restores previous value.  
3) Preview updates to reflect current state.

---

## Story 3: Edit activation coefficients (counts)
As an Editor, I can edit count values and see the preview update.

Acceptance:
- Counts mode changes cell role to spinbutton with min=0.  
- Typing numbers validates client-side; invalid input blocked or corrected.  
- Undo per cell works; debounced render.

E2E:
1) Switch to Counts → set prime 7 to 3 → preview updates.  
2) Shift+Click zeros a cell.

---

## Story 4: Adjust evolution and yarn parameters
As an Editor, I can adjust Eα, Eβ, Yα, Yβ and see legend/preview update.

Acceptance:
- Sliders range [0,1] with 0.001 step; lock toggle pairs α/β.  
- Legend shows decimals truncated to 3 places; rational ≤24 shown as fraction.  
- Preview re-renders after debounce.

E2E:
1) Move Eα slider → legend updates (0.333).  
2) Optionally shows 1/3 if simplified.

---

## Story 5: New preset
As an Editor, I can create a fresh preset and start editing.

Acceptance:
- New resets to zeros (binary or counts) with expected L length prefilled.  
- Session state stored in localStorage with 3-day TTL for recovery.

E2E:
1) Click New → state reset → preview renders small.

---

## Story 6: Save preset with name
As an Editor, I can save the current preset under a chosen name.

Acceptance:
- POST /api/presets `{ preset, name }` returns 201 `{ hash, name }` on first save.  
- If `name` exists with same hash: 201 idempotent with same `{ hash, name }`.  
- If conflict: server either appends timestamp suffix or returns 409 if `?fail_on_conflict=1`.  
- Index updates and list refreshes.

E2E:
1) Click Save → prompt for name → POST → toast success → list shows entry.

---

## Story 7: Render and download large image
As an Editor, I can render a large image and download the PNG.

Acceptance:
- Render panel offers sizes S/M/L (512/1080/2160).  
- POST /api/render_doc with size → `image/png` download via blob URL.  
- Optional overlay label controlled by checkbox.

E2E:
1) Select Large → Render → download offered; image visually matches preview.

---

## Story 8: Reset and reload from disk
As an Editor, I can discard unsaved changes and reload the selected preset.

Acceptance:
- Reset button restores server copy; clears modified highlights.  
- Preview re-renders from server preset.

E2E:
1) Make changes → Reset → state equals GET /api/presets/:hash.

---

## Story 9: Delete preset
As an Editor, I can delete a preset by hash.

Acceptance:
- DELETE /api/presets/:hash returns 200 OK (no body).  
- Entry removed from index and UI list; editor clears if the active preset was deleted.

E2E:
1) Select preset → Delete → confirm → entry disappears.

---

## Story 10: Error handling
As an Editor, I see clear messages for invalid presets and server errors.

Acceptance:
- 400 invalid_preset shows field errors inline.  
- 404/409 show toasts with guidance.  
- 500 shows generic retry message; trace id logged to console.

E2E:
1) Try saving invalid preset → client blocks; if bypassed, server returns 400.

---

## Non-functional Scenarios
- Cold start (empty index): UI shows empty state with New/Import actions.  
- Large L (1000+ primes): grid remains performant with virtualization; 60fps scroll.  
- Accessibility: keyboard-only editing, visible focus, screen reader labels on cells and sliders.
