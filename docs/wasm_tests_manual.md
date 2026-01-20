WASM Tests Manual – pf-synth-preset-editor
=========================================

Purpose
-------
Guide for running and troubleshooting the browser (wasm-bindgen-test) UI tests manually without wasm-pack.

Status
- Experimental harness only. These tests are not run in CI or considered release criteria; unit tests remain the source of truth until a supported wasm scaffolding is defined.

Prerequisites
-------------
- Rust toolchain with target `wasm32-unknown-unknown` installed.
- `wasm-bindgen-cli` (the build script auto-installs if missing).
- Python 3 (for quick static file serving) or any static HTTP server.
- Chrome or Firefox (headless WebDriver optional).

Build Pipeline Summary
----------------------
1. Compile all tests (no run): cargo test --target wasm32-unknown-unknown --no-run --features "force-webdriver test-api"
2. Filter test artifacts whose source files end with *_wasm.rs.
3. Run wasm-bindgen for each test artifact producing JS glue under target/wasm-tests/pkg/<test-stem>/.
4. Generate per-test index.html harness importing the generated JS directly (type="module").
5. Generate top-level index: target/wasm-tests/index.html linking each test with ?manual=1.

Running Tests (Manual Mode)
---------------------------
Manual mode bypasses WebDriver and lets assertions run directly in the browser.
You are in manual mode if either condition holds:
- URL query contains ?manual=1
- localStorage.NO_HEADLESS == "1" (e.g., via DevTools console: localStorage.NO_HEADLESS = "1")

With the `test-api` feature enabled, render requests are stubbed (no network) and the last posted params are captured for wasm tests; build/serve scripts already enable this feature for the browser harness.

Steps:
1. ./scripts/build_wasm_tests.sh
2. python3 -m http.server -d target/wasm-tests 8080
3. Open http://localhost:8080/index.html
4. Click a test link (already appends ?manual=1) to run. Check console + inline log div.

Headless / WebDriver Mode (CI-friendly)
---------------------------------------
Use the dedicated headless runner to avoid opening a browser window. Requirements: Chrome or Firefox plus the matching WebDriver (`chromedriver` or `geckodriver`) on PATH (or set `CHROMEDRIVER`/`GECKODRIVER`). The script auto-sets `WASM_BINDGEN_USE_BROWSER=1` and prefers headless mode by default.

Quick start:
1. Ensure a driver is installed (e.g., `sudo apt install chromium-browser chromium-chromedriver` or download from vendor).
2. Run: `./scripts/run_wasm_tests_headless.sh`
   - Optional overrides: `FEATURES="force-webdriver test-api"` (default), `NO_HEADLESS=1` to open a visible browser for debugging, `WASM_BINDGEN_TEST_TIMEOUT=180` to extend timeout.
3. The wasm-bindgen-test runner executes in headless Chrome/Firefox and streams output to stdout (`--nocapture`); failures include stack traces.

Manual fallback: set `NO_HEADLESS=1` to let the runner open a real browser window while still driving via WebDriver.

Common Issues & Fixes
---------------------
1. SyntaxError: Unexpected token ';'
   Cause: Earlier dynamic import expression build bug.
   Fix: Harness now imports generated JS file directly. Re-run build script.

2. Panic: invalid attribute key: r#type
   Cause: Browser DOM setAttribute call with a raw identifier (Rust raw identifiers use r# prefix). In our components this surfaced when Yew attempted to reflect a property named `type` onto an element but received `r#type` (edge case in older yew attribute normalization or an upstream macro). Removing explicit type="button" attributes (not required outside forms) avoids triggering this path.
   Resolution: Patch removed type="button" from SplitLayout buttons. Rebuild tests. If panic returns:
   - Ensure no raw identifiers (r#name) appear in html! macro attribute positions.
   - Search for `r#type` across src/ and generated glue: grep -R "r#type" .
   - Update yew crate if a known bug (consider >=0.21.x latest patch).

3. Missing Styles / Visual Assertions Fail
   Cause: Harness does not yet aggregate CSS assets.
   Workaround: For pure structural tests rely on classes/data-* attributes. Visual parity optional.
   Future: Add aggregation step copying ./style/*.css and linking them.

4. LocalStorage Flag Not Working
   Cause: Browser caching or domain mismatch.
   Fix: Confirm server root is target/wasm-tests (not parent). Clear localStorage or set again.

Adding New WASM Tests
---------------------
1. Create tests/<name>_wasm.rs with cfg gate: #![cfg(all(target_arch = "wasm32", feature = "force-webdriver"))]
2. Use wasm_bindgen_test and async for DOM polling.
3. Access public API via re-exports (e.g., pf_synth_preset_editor::run_app()).
4. Re-run build script; new test appears on index page.

Test Authoring Patterns
-----------------------
- Poll for elements: wait("selector", tries, delay_ms). Keep delays small (<50ms) for speed.
- Avoid brittle timing; prefer attribute or class state checks.
- Provide a sentinel final test named zzz_suite_completed_<area>() that always passes to verify harness didn't abort early.

Directory Layout
----------------
target/wasm-tests/
  index.html
  README.txt
  pkg/<test-stem>/index.html (per-test runner)
  pkg/<test-stem>/<test-stem>-<hash>.js (wasm-bindgen glue)
  pkg/<test-stem>/<test-stem>-<hash>_bg.wasm (compiled wasm)

Troubleshooting Checklist
-------------------------
- Build script errors: ensure wasm32 target installed (rustup target add wasm32-unknown-unknown).
- No tests listed: confirm *_wasm.rs naming and presence in tests/ directory.
- Module import fails: clear target/wasm-tests and rerun script.
- r#type panic persists: Inspect yew version; escalate by filing an upstream issue with reproduction.

Next Enhancements (Optional)
----------------------------
- Copy CSS assets into harness for style-dependent assertions.
- Add CLI driver to auto-open each test and collect pass/fail via console scraping.
- Introduce --features persist run path to test LocalStorage flows.
- Provide a diffable JSON summary of test pass/fail states.

Revision Log
------------
- v1: Initial manual authored after token-first shell layout refactor and r#type panic mitigation.

Maintainer Notes
----------------
Keep this doc deterministic: update when build script or harness strategy changes. Avoid including transient paths.
