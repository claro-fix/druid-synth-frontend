# 103-add-download-button — Add Download button to sidebar with 500ms delay and single-download guard
Status: planned
Milestone: R1
Owner: claro-fix (implementation: principal engineer)
Related: AGENTS.md → render orchestration, docs/ux/auto_render_policy.md
Depends on: none

Branch: 103-add-download-button
Task file: tasks/103-add-download-button.md
Outcome file (on completion): task-outcomes/103-add-download-button.md
Next:
- Add a visible `Download` button in the sidebar (top area) near the canvas shape toggle.
- Implement guarded download logic that reuses the orchestrator `object_url` and waits 500 ms before triggering the browser download.
- Add tests and manual QA steps proving single-download guard and filename pattern.

## Purpose
Add a one-click `Download` button that saves the currently displayed image (already present in the browser via the orchestrator's object URL) to disk. The button should:
- Use a static prefix `cfix_pf_synth_image_$name` for filenames today (future work will make this templatable).
- Wait at least 500 ms before triggering the download to reduce accidental rapid spamming.
- Prevent concurrent downloads (only one download may be in progress at a time).

## Scope
- In-scope: UI and frontend-only download wiring in `src/components/split_layout.rs` (or a nearby shared component). No backend calls or new HTTP requests must be added.
- Out-of-scope: exposing prefix templating UI, persisting download counts, server-side export changes.

## Assumptions & constraints
- The orchestrator already places a downloadable object URL in its snapshot (`Snapshot.object_url`) and the UI can read it via `use_render_orchestrator()` / `svc.snapshot().object_url`.
- The download flow must not revoke or alter the orchestrator-managed object URL (do not call `Url.revoke_object_url` on it).
- Filename must include a timestamp (date+time including seconds) and the static prefix `cfix_pf_synth_image_` (the `$name` portion will be the timestamp for now).

## Invariants & contracts
- No HTTP should be emitted by the download button — we only reuse the existing in-memory blob URL.
- The button must be disabled while a download is in progress to avoid duplicates.
- User-visible toast feedback should be emitted on missing image, start-of-download, and completion/failure.

## Deliverables
- Code: update `src/components/split_layout.rs` to add the UI button and guarded download logic; optionally export a small helper for filename generation.
- Tests: add a unit/wasm test that stubs the orchestrator snapshot `object_url` and verifies the `download` anchor is created with the expected filename and that the 500 ms delay and single-download guard are enforced.
- Docs: task outcome note describing UX and reasoning.

## Acceptance (verifier checklist)
- [ ] `Download` button visible at the top of the sidebar (or sticky top) labeled exactly "Download".
- [ ] Clicking when no image exists shows a toast: "No image to download yet".
- [ ] When an image exists, clicking the button disables it, waits at least 500 ms, triggers a single anchor-download using the orchestrator `object_url`, and re-enables the button.
- [ ] Filename starts with `cfix_pf_synth_image_` and contains an ISO-like timestamp with seconds (colons replaced with `-` to be filesystem friendly), falling back to `.png` if no extension can be inferred.
- [ ] No network requests are emitted by this click (verify via devtools/network during manual QA if needed).

## Tasks
1. UI placement
	- Add a `button` with label "Download" to the top of the sidebar near the canvas-shape toggle in `src/components/split_layout.rs` (use `class="btn"` or `btn-primary` as appropriate). Add `data-testid="download-button-top"` and `aria-label="Download"`.
2. Download state & guard
	- Add `let download_in_progress = use_state(|| false);` to the component so the UI disables the button while a download is in flight.
3. Implement guarded download logic
	- Implement a callback that:
	  - Reads `svc_for_download.as_ref().and_then(|s| s.snapshot().object_url.clone())` and shows a toast if missing.
	  - Sets `download_in_progress` to `true`, then uses `gloo::timers::callback::Timeout::new(500, move || { ... })` to delay at least 500 ms before performing the download.
	  - Inside the delayed closure create an anchor element via `document.create_element("a")` -> `dyn_into::<HtmlAnchorElement>()`, set `href` to the orchestrator `object_url`, set `download` to a generated filename, call `click()`, and then set `download_in_progress` back to `false`.
	  - Do not call `Url::revoke_object_url` on the orchestrator-managed URL; only revoke transient URLs if you create any of your own (not needed in the normal path).
4. Filename generation
	- Implement a tiny helper (private to `split_layout.rs`) to produce the filename, for example:

```rust
// pseudo-code suggestion usable in wasm:
let prefix = "cfix_pf_synth_image_";
let iso = js_sys::Date::new_0().to_iso_string().as_string().unwrap_or_else(|| "now".into());
let safe = iso.replace(":", "-");
let fname = format!("{}{}.png", prefix, safe);
```

5. Tests & QA
	- Add a test that stubs `svc_for_download` snapshot to a fake blob URL and verifies the anchor `download` property equals the expected filename and that `setState(download_in_progress)` toggles correctly across the 500 ms boundary.
	- Manual QA: Trigger a render, confirm object URL is present, click `Download` and confirm browser download starts after ~500 ms and network panel shows no HTTP request.
6. Run `cargo check` and `cargo test`, fix issues, and update `task-outcomes/103-add-download-button.md`.

## Edge cases
- If the orchestrator provides an empty or non-URL string, show an informative toast and do nothing.
- If the object URL points at a data: URI that includes a MIME type, try to infer `.png`/`.jpg` extension; otherwise fall back to `.png`.

## Quality gates
- Build: `cargo check` — PASS
- Tests: `cargo test` — PASS

## Rollback
- Revert the UI button and the guarded callback to restore prior right-click-download behavior.

## Definition of Done
- All acceptance criteria met, `cargo check`/`cargo test` pass, and `task-outcomes/103-add-download-button.md` authored.

