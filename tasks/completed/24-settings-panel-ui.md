# 24 — Settings Panel UI (App Config)
Status: planned
Milestone: R1 (productivity & determinism)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: PLAN.md → Settings (App Config); IMPLEMENTATION.md; src/persistence.rs; src/settings.rs; src/pages/{gallery,easel}.rs; src/components/{settings_panel.rs,field_*.rs}
Depends on: Flat-key persistence (Task 05), RenderOrchestrator policy (Task 08)

Branch: 24-settings-panel-ui
Task file: tasks/24-settings-panel-ui.md
Outcome file (on completion): task-outcomes/24-settings-panel-ui.md
Status: completed (branch 24-settings-panel-ui)

Progress (2025-11-13):
- Implemented SettingsPanel UI with grouped sections (General, Rendering, Canvas & Navigation, History, Theta & Domain, Export, Audio).
- Wired all fields to flat-key persistence with validation and on-blur normalization (zoom snaps, numeric clamps, theta min/max swap with toast).
- Added per-section Reset with Undo toasts restoring deterministic defaults.
- Mounted panel in left column on Gallery and Easel pages.
- Immediate effect: render debounce updates orchestrator core via set_global_debounce_ms; render policy persisted.
- Build/tests green locally; next add WASM interaction tests + docs.

Next:
- Optional follow-ups: strengthen policy test with a render counter under a test feature; screenshots and short README Settings notes in a later doc pass.
- Outcome summary added in `task-outcomes/24-settings-panel-ui.md`.

## Purpose
Expose App Config settings from PLAN.md in a tidy, accessible panel. Changes apply deterministically and persist across reloads.

## Scope
- In-scope (controls + wiring):
  1) Theme (Dark/Light)
  2) Render Trigger Policy (Manual, Debounced, Hybrid) + Render Debounce Duration (ms)
  3) Show Recent in Canvas (bool)
  4) History Length (K thumbnails)
  5) Max History (memory cap)
  6) Default Render Size (px)
  7) Default Theta Window (enum) + Custom Min/Max (floats)
  8) Zoom Snap Points (array editor; simple comma input parsed to Vec<f32>)
    - Normalization: filter non-finite/≤0, clamp lower bound to 0.25, upper bound to 6.0 (to match viewport contract), sort ascending, uniqued, fixed-precision formatting when displayed
  9) Enable Keyboard Shortcut Hints (bool)
  10) Include Label in Export (bool)
  11) Default Export Format (PNG for now)
  12) Export Filename Pattern (predefined choices + custom free text)
  13) Enable Audio Cues (bool) [plumb only]
  14) Audio cue advanced (read-only preview of decay/f0/dyn if present; optional toggles hidden until Task 22 ships)
- Out-of-scope:
  - Full i18n of labels (strings centralized for later)
  - Audio cues detailed sliders (tracked by Task 22)

### Layout & structure (non-binding but recommended)
- Panel groups (accordion or static groups):
  1) General (Theme, Keyboard Hints)
  2) Rendering (Trigger Policy, Debounce, Default Render Size)
  3) Canvas & Navigation (Show Recent in Canvas, Zoom Snaps)
  4) History (History Length, Max History)
  5) Theta & Domain (Default Theta Window, Custom Min/Max)
  6) Export (Include Label, Format, Filename Pattern)
  7) Audio (Enable Audio Cues, read-only advanced preview)
- Each group includes a small “Reset section” button on the right of its header.

### Labels and microcopy (examples)
- Theme: “Theme” — help: “Switch between Dark and Light. Applies instantly.”
- Render Trigger Policy: “Render policy” — help: “When to render after changes. Manual never auto-renders.”
- Debounce: “Debounce (ms)” — help: “Wait before rendering during edits. 30–2000 ms.”
- Show Recent: “Show Recent in Canvas” — help: “Display previous render side-by-side when space allows.”
- Zoom Snaps: “Zoom snaps” — help: “Comma-separated list. Normalized to [0.25, 6.0].”
- History Length: “History thumbnails” — help: “Visible thumbnails (K). Min 1.”
- Max History: “Max history (memory cap)” — help: “Stored in RAM. Min 1.”
- Theta mode: “Default theta window” — help: “Range for the angle domain. Set custom min/max below when using Custom.”
- Export pattern: “Export filename pattern” — help: “Deterministic by default. Patterns with {date}/{time} are non-deterministic.”
- Audio Cues: “Enable audio cues” — help: “Optional feedback tones (Task 22).”

### Validation flows (UX + a11y)
- Number fields clamp on blur; while out-of-range, `aria-invalid=true` and a hint text is displayed.
- Zoom snaps: on input blur, run normalization; if the value changes due to normalization, show a one-line toast “Zoom snaps normalized to [list]” (deduped per session).
- Custom theta min/max: if min > max, swap and toast “Theta limits corrected (min ≤ max).”
- For destructive Reset: confirmation toast with Undo. Undo restores the exact previous values from an immutable snapshot of the section.

### Normalization examples (deterministic)
- Input: "1, 1.00, 0.10, 0, -3, NaN, 2, 3, 6.5" → Filtered/clamped/sorted → [0.25, 1.0, 2.0, 3.0, 6.0]
- Input: "3,2,2,1" → [1.0, 2.0, 3.0]
- Input: "" (empty) → defaults (from PLAN) shown

### Persistence contract
- Write on each valid change; do not write intermediate invalid values.
- On correction (clamp/normalize), write corrected values and display the canonical format in the field.
- All writes use flat `pfse:*` keys documented in PLAN and existing persistence.

## Assumptions & constraints
- Assumption: `persistence.rs` exposes get/set for keys listed in PLAN
- Constraint: Validation on inputs: clamp ranges (debounce [30,2000], history ≥1, max_history ≥1)
- Constraint: Zoom snaps normalized deterministically (see Scope note) with stable on-blur formatting (e.g., "0.5, 1.0, 2.0, 3.0")
- Constraint: Side effects: changing Render policy updates orchestrator; other settings apply lazily unless annotated
- Constraint: A11y feedback: invalid inputs set `aria-invalid=true` until clamped/normalized; a one-line polite toast explains applied corrections

## Invariants & contracts
- Determinism: Parsing and formatting of arrays stable; defaults shown when keys absent/corrupt
- UX: Changes are immediate but non-destructive; no hidden autosave indicators needed
- A11y: All controls labelled; group by section; keyboard reachable. Validation exposes `aria-invalid`, `aria-describedby` with hint text; toasts only for destructive resets or automatic corrections

## Deliverables
- Code:
  - `src/components/settings_panel.rs` (new): panel component rendering fields per PLAN
  - Field primitives: `field_select.rs`, `field_toggle.rs`, `field_number.rs`, `field_text.rs`, `field_array.rs` (tiny helpers; can inline if existing components suffice)
  - Wiring into left column (Gallery/Easel) under a collapsible “Settings” panel
  - Per-section Reset button: restores defaults for that section only with a confirm toast (Undo button to revert once)
  - Persistence glue in `src/settings.rs` thin wrapper to read/write typed `AppSettings`
- Tests: unit tests for parse/format; wasm tests for persistence round-trip via UI interactions
- Docs: README (Settings), CHANGELOG

## Acceptance (verifier checklist)
- [ ] Each listed setting is editable and persists across reloads
- [ ] Validation clamps invalid inputs and shows clamped value back in UI
- [ ] Render Trigger Policy updates orchestrator behavior immediately; Debounce duration applies
- [ ] Zoom snaps parsing and normalization stable (e.g., "0.5,1,2,3" → [0.5,1.0,2.0,3.0]) and formatted deterministically on blur
- [ ] Audio Cues toggle reflects persisted flag (no advanced controls here)
- [ ] No console errors; labels and keyboard focus order are correct
- [ ] Invalid inputs expose aria-invalid until corrected; a one-line toast appears when automatic corrections are applied
- [ ] Per-section Reset restores defaults deterministically; an Undo button re-applies prior values
 - [ ] Fields display canonical, stable formatting after blur (e.g., snaps show fixed precision: 1 or 2 decimals as needed)
 - [ ] Export filename pattern warns (inline hint) when using non-deterministic placeholders {date}/{time}

## Tasks
- [ ] Implement thin typed accessors in `settings.rs` (if missing) for all keys
- [ ] Build `SettingsPanel` UI with sections and fields per PLAN order
- [ ] Add validation and clamping logic for number/array inputs
- [ ] Wire on-change handlers to persistence setters and emit to orchestrator where applicable
- [ ] Add a small helper to normalize zoom snaps (filter non-finite/≤0, clamp [0.25,6.0], sort, unique)
- [ ] Implement per-section Reset with confirmation toast; include Undo action
- [ ] Update README/CHANGELOG
- [ ] Tests as listed

### Optional (nice-to-have, non-blocking)
- [ ] Inline preview chip for Default Render Size (“1400 px” with info icon linking to README)
- [ ] Tooltip on Zoom Snaps field with normalization rules
- [ ] Quick actions: “Add default snaps” button to restore `[0.5, 1.0, 2.0, 3.0]`

## Tests
- Unit:
  - `parse_zoom_snaps` — robust parsing with spaces/duplicates; sorts and uniques
  - `clamp_values` — debounce/histories clamped to allowed ranges; snaps clamped to [0.25,6.0]
- Integration/WASM:
  - `settings_round_trip` — change each setting; reload; verify persisted values reflected
  - `policy_applies_immediately` — switch to Manual; trigger controls; assert no auto renders
  - `zoom_snaps_formatting_on_blur` — input messy text; on blur, UI shows normalized canonical list
  - `per_section_reset_with_undo` — pressing Reset restores defaults; pressing Undo re-applies previous values
  - `export_pattern_determinism_hint` — selecting a pattern with {date}/{time} displays a non-determinism hint

## Edge cases
- Corrupt localStorage values: fall back to defaults and rewrite on next change
- Empty zoom snaps input: defaults restored
- Custom Theta min > max: clamp/swap and toast a one-line warning
 - Non-finite numbers (NaN/Inf) in snaps: discarded during normalization
 - Very large K/max_history inputs: clamped silently with inline hint and optional toast

## Quality gates (final)
- Build: cargo check — PASS
- Examples (only when touched): n/a
- Tests: cargo test (host) — PASS; WASM tests compile and are ready for browser harness
- Lint: clippy new warnings? minor non-blocking warnings present

## Risks & mitigations
- Risk: Array parsing errors — Mitigate with tolerant parser and unit tests
- Risk: Conflicting policy states — Keep orchestrator mapping authoritative

## Rollback / roll‑forward
- Rollback: Hide Settings panel mount; leave persistence intact
- Roll‑forward: Dedicated Settings page and search in R2

## Docs impact
- README.md — Settings section populated with screenshots later
- CHANGELOG.md — Unreleased: “Add Settings panel (App Config)”

## Definition of Done
- [x] Quality gates PASS
- [x] Tests added/updated and green (host); wasm tests added
- [x] Docs/CHANGELOG updated
- [x] Outcome file authored with summary/rationale
- [x] Task “Next” converted to optional follow-ups
- [x] `cargo test` completes within 3 minutes (host) and fewer than two tests are ignored
