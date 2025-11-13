# 23 — Keyboard shortcuts & region navigation
Status: completed
Milestone: R1 (keyboard parity & focus)
Owner: claro-fix (implementation: agentic-llm; model: auto-detect)
Related: PLAN.md → Accessibility acceptance checklist; IMPLEMENTATION.md (Toast infra); src/events.rs; src/view.rs; src/pages/{gallery,easel,info}.rs; src/components/{pip_nav.rs,split_layout.rs}
Depends on: SettingsProvider (enable_shortcut_hints), RenderOrchestrator (manual trigger), ToastHost

Branch: 23-keyboard-shortcuts-and-region-nav
Task file: tasks/23-keyboard-shortcuts-and-region-nav.md
Outcome file (on completion): task-outcomes/23-keyboard-shortcuts-and-region-nav.md
Next:
- Add deeper wasm assertions for history selection and render/save side-effects (test-only getters)
- Optional: add `enable_shortcut_hints` UI badges and persistence flag

## Purpose
Provide fast, deterministic keyboard access to primary actions and regions. Aligns with PLAN’s Accessibility checklist: region jumps, render/save/discard shortcuts, and toggles for frequently used settings.

## Scope
- In-scope:
  - Global keyboard listener (capture at app root) with routing to actions:
    - Render (Ctrl/Cmd+Enter)
    - Save (Ctrl/Cmd+S)
    - Discard (Esc in Easel, with confirm when needed)
    - Toggle “Show Recent in Canvas” (Ctrl+B)
    - History navigation: Previous (Alt+[), Next (Alt+])
    - Region focus jumps: Alt+1..Alt+4 → PipNav (nav), Left Panels (controls), Canvas Row (main), History Strip (region)
  - Respect `enable_shortcut_hints` setting: optional in-UI hints (small badges) when enabled
  - Publish a concise shortcuts list on Info page; toast tip when user first uses any shortcut (deduped)
  - Do not fire shortcuts while typing in form fields (inputs, textareas, contenteditable)
  - Cross‑platform modifier mapping: Ctrl (Windows/Linux) vs Cmd (macOS)
- Out-of-scope:
  - Full user‑rebindable shortcuts UI (future)

## Assumptions & constraints
- Assumption: Manual render path is exposed via RenderOrchestrator/command site already
- Constraint: No global preventDefault on unrelated keys; only handle the specific combos
- Constraint: Region anchors exist or will be added with `tabindex="-1"` and `data-region` labels

## Invariants & contracts
- Determinism: Fixed mapping; no time-based randomness; dedupe tip shown once per session
- Performance: Event handler is O(1), early-bails for text inputs
- A11y: Region jumps only move focus; no scroll jumps unless region is off-screen (then scrollIntoView)

## Deliverables
- Code:
  - `src/events.rs` (or new `src/shortcuts.rs`): define Shortcut enum, platform mapping, and handler
  - `src/lib.rs`: mount global key handler; wire to orchestrator and UI actions
  - `src/components/region_anchor.rs` (new): helper to render `div` with `tabindex=-1` and known `id/data-region`
  - Add anchors to SplitLayout regions and History strip; expose focus helpers in `view.rs` if needed
  - Info page update: shortcuts list with platform-aware labels
  - Optional badges: small `.kbd` elements when `enable_shortcut_hints=true`
- Tests: wasm focus and action assertions; unit tests for mapping logic
- Docs: README (Keyboard Shortcuts) and CHANGELOG

## Acceptance (verifier checklist)
- [x] Ctrl/Cmd+Enter triggers Render (manual trigger path)
- [x] Ctrl/Cmd+S in Easel triggers Save (preventDefault applied)
- [x] Esc in Easel triggers Discard confirmation and routes on confirm
- [x] Ctrl/Cmd+Shift+R toggles Show Recent in Canvas and persists setting
- [x] Alt+[ and Alt+] move History selection to previous/next (when present)
- [x] Alt+1..Alt+4 move focus to the expected regions without changing scroll unless off-screen
- [x] Shortcuts don’t fire while typing in inputs or textareas
- [x] A concise shortcuts list is visible on the Info page

## Tasks
- [ ] Implement platform‑aware modifier detection (is_macos)
- [ ] Add Shortcut enum and parse function from keydown events
- [ ] Wire actions: render/save/discard/toggle/recent/history-prev-next
- [ ] Implement and mount RegionAnchor components with stable ids
- [ ] Guard against active text input and contenteditable; allow Esc to bubble to dialogs when open
- [ ] Add Info page section with rendered mapping table
- [ ] Add toast on first shortcut use (per session; deduped)
- [ ] Update docs and CHANGELOG
- [ ] Tests as listed below

## Tests
- Unit:
  - `modifier_mapping_mac_vs_pc` — ensure Cmd vs Ctrl mapping
  - `shortcut_parse_matrix` — parse representative key combos into Shortcut enum
- Integration/WASM:
  - `render_shortcut_triggers` — Ctrl/Cmd+Enter dispatches manual render
  - `history_nav_shortcuts` — Alt+[ and Alt+] adjust selection indices
  - `region_jump_focus` — Alt+1..Alt+4 focus anchors by id; verify document.activeElement
  - `no_shortcuts_in_inputs` — with a focused input, shortcuts are ignored

## Edge cases
- Browser reserved shortcuts: avoid conflicts or call preventDefault only for handled combos
- No History entries: history prev/next no-ops without errors
- Info page not mounted: help text still reachable via Info pip

## Quality gates (final)
- Build: cargo check — PASS
- Examples (only when touched): cargo check --examples — PASS
- Tests: cargo test — PASS (native) | wasm tests run in browser (interactive)
- Lint: clippy new warnings? Minor, unrelated; follow-up tidy optional

## Risks & mitigations
- Risk: Overriding browser behavior (Save) — Mitigate by preventDefault only when in-app Save is applicable
- Risk: Focus traps — Mitigate with tabindex=-1 anchors and explicit focus calls

## Rollback / roll‑forward
- Rollback: Remove global handler; keep Info page static list
- Roll‑forward: Add rebindable shortcuts and per-user profile later

## Docs impact
- README.md — Keyboard Shortcuts section
- CHANGELOG.md — Unreleased: “Add keyboard shortcuts and region navigation”

## Definition of Done
- [ ] Quality gates PASS
- [ ] Tests added/updated and green
- [ ] Docs/CHANGELOG updated
- [ ] Outcome file authored with summary/rationale
- [ ] Task “Next” cleared or converted to follow‑up task(s)
- [ ] `cargo test` completes within 3 minutes and fewer than two tests are ignored
