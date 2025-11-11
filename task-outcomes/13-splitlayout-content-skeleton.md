# Outcome — Task 13 SplitLayout content skeleton

Date: 2025-11-11
Branch: 13-layout-skeleton
Related Task File: tasks/13-splitlayout-gating-and-content-skeleton.md

## Summary
Implemented the SplitLayout shell as the default (legacy gating removed in prior task) and delivered a settings‑driven layout variant. Added persistence via flat key `pfse:show_recent_in_canvas` behind `persist` feature with one‑time migration from legacy blob `pfse:settings:ui`. Provided placeholder panels (Gallery, Easel, Info) and right workspace regions (top canvas row, bottom history strip) with stable `data-testid` hooks.

## Key Changes
- Added `SettingsProvider` with `AppSettings { show_recent_in_canvas, version }` and SSR‑safe LocalStorage access.
- Implemented `SplitLayout` component (`splitlayout-root`, panel testids, variant classes `right-pane--current-only` / `right-pane--with-recent`).
- Added toggle control (`data-testid="toggle-recent"`) to flip layout variant and persist flag when enabled.
- Updated wasm test (`splitlayout_variant_wasm.rs`) to assert variant class flip and flat key persistence under `persist` feature; legacy blob fallback kept non‑assertive.
- Gated browser-dependent wasm tests behind feature `force-webdriver` to avoid WebDriver requirement in default runs.
- Updated README: SplitLayout now default; documented SettingsProvider, flat-key persistence, interactive wasm test invocation.
- Added design tokens browser tests with proper macro imports and gating.
- Low-hanging warning cleanup: made `LruCache` public (removes private_interfaces warning), prefixed unused variable `_url`, added `#[allow(dead_code)]` for `RealClock` with TODO, annotated inner test module with `#[allow(unnameable_test_items)]`.

## Migration Behavior
On first load with persistence enabled:
- If legacy `pfse:settings:ui` exists, its `show_recent_in_canvas` value is read, written to flat key `pfse:show_recent_in_canvas`, and the legacy key removed.
- Subsequent loads rely solely on the flat key.

## Testing
- Native tests: PASS (39 tests).
- Wasm (default, feature off): PASS (browser tests excluded; no WebDriver errors).
- Interactive browser wasm (feature on + NO_HEADLESS=1): design tokens and SplitLayout suites PASS (5/5 tokens + splitlayout variant tests).
- Persistence scenario verified manually and via wasm test.

## Quality Gates
- Build: PASS (`cargo check --quiet`).
- Tests: PASS (native + gated wasm). Headless browser dependency isolated.
- Docs: README adjusted; task file updated to ready-to-close.

## Remaining Warnings (Deferred)
Backend unused variables (`dbg_tmin`, `dbg_tmax`), multiple dead_code items in exploratory modules (core/view/api). These are acceptable under current roadmap; future cleanup tasks can prune or gate them.

## Rationale
Delivering a stable, default layout with deterministic variant behavior unblocks subsequent tasks (history strip population, metrics overlay, timeline foundations) and removes legacy branching complexity. Flat-key persistence aligns with Task 05 consistency and simplifies future settings expansions.

## Next Suggested Tasks
1. `persist-ui-indicators` – Surface loading + last render latency using existing orchestrator metrics.
2. `render-metrics-overlay` – Visualize metrics (executed, dropped_stale, latency window).
3. `activations-presets-evolution` – Extend activation model (counts/ranges) leveraging established grid.

## Completion Status
Task 13 requirements satisfied; branch ready for merge.
