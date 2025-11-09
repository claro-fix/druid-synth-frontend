# PF Synth Preset Editor — Product & Engineering Plan (UI/UX management layer)

This document specifies the desktop-only SPA management and presentation layer on top of the existing data-oriented actions. It formalizes goals, layout, states, settings, data shapes, components, and phased delivery. No functional compute changes are introduced in V1; we reorganize and augment the UI to make the app easier, faster, and more pleasant to use.

Audience
- PM: source-of-truth for product scope, user journeys, and acceptance.
- Principal Engineer: architectural constraints, determinism notes, contracts, and sequencing.

Motivation (succinct)
- Users need a fast, predictable way to explore contour parameters (E, Y, C, V), compare recent results, and curate snapshots. The UI should emphasize the most used controls and keep the outcome image always visible alongside controls.
- History should encourage non-destructive exploration with simple restore & branch. Organization by activation signature b supports pattern-driven navigation.

Determinism & scope
- Rendering remains deterministic based on parameters and size. The management layer adds transient UI state (history, pips, layout). No server or core algorithm changes are required for V1.

---

## UX overview

Layout
- Fixed desktop layout with a vertical split: 30% (left Controls), 70% (right Workspace). The right side is further split horizontally into 50% top (Primary Canvas Row) and 50% bottom (History Strip & details). Each region is independently scrollable.

Top pips (left column header)
- Three large, clickable pips (icon + label):
  1) 🗂️ Gallery — read-only management view (snapshot browser grouped by b)
  2) 🎛️ Easel — editing view (mutable working set of parameters)
  3) ❓ Info — onboarding, help, keyboard shortcuts
- Only one pip is active at a time; switching pip changes the left column content. The right workspace remains as specified by the “Show recent in canvas” setting.

Modes & dependent states
- Gallery: read-only. You can select and preview snapshots, group by b, and enter Easel.
- Easel: editable “working set” (the Easel). Save creates an immutable Snapshot at the head of history; Discard returns to Gallery without saving.
- Info: documentation & tips (non-modal page).

Primary Canvas Row (right-top)
- Toggleable via App Config → Show recent in canvas (default: true).
  - When true: shows Current (Easel or Selected) and Previous (most recent saved snapshot) side-by-side at equal size.
  - When false: shows only Current; History strip displays K thumbnails instead of K-1.
- Clicking Previous (in Easel mode) restores those parameters into a new Easel (non-destructive; a new snapshot is created only on Save).

History strip (right-bottom)
- Displays thumbnails for the most recent snapshots.
- K (window) controls how many are visible; the window resets to the newest snapshot when history changes.
- Max history caps how many snapshots are retained in RAM (ring buffer). Eviction is “trim oldest” only.

---

## Settings (user-accessible)

App Config
1) Theme
	- key: theme; enum {Dark, Light}; default: Dark; persist: local.
2) Render Trigger Policy
	- key: render_trigger_policy; enum {OnDemand, Debounced, OnRelease}; default: Debounced; persist: local.
	- Behavior:
	  - OnDemand: render only when user presses Render (or keyboard shortcut equivalent).
	  - Debounced: render after the user stops changing a control for the debounce duration.
	  - OnRelease: render when pointer/button released; keyboard adjustments render per key action (may also use a short debounce).
3) Render Debounce Duration (ms)
	- key: render_debounce_ms; integer; default: 300; min 30; max 2000; persist: local.
	- Used for policies B (Debounced) and C (OnRelease) to throttle renders during adjustments.
2) Show Recent in Canvas
	- key: show_recent_in_canvas; bool; default: true; persist: local.
4) History Length (Thumbnails)
	- key: history_k; integer; default: 6; min 1; persist: local.
5) Max History (Memory cap)
	- key: max_history; integer; default: 64; min 1; persist: local. Eviction policy is always Trim Oldest.
6) Default Render Size
	- key: default_render_px; enum {512,700,1400,2100,2800,5600}; default: 1400; persist: local.
7) Default Theta Window
	- key: default_theta_mode; enum {HalfSdLeft, HalfSdFull, HalfSdRight, FullSdLeft, FullSdFull, FullSdRight, Custom}; default: FullSdFull; persist: local.
8) Custom Theta Min / Max (for Custom mode)
	- keys: custom_theta_min, custom_theta_max; floats; defaults 0.0; persist: local; min <= max guard.
9) Zoom Snap Points
	- key: zoom_snaps; array<float>; default: [1.0, 2.0, 3.0]; persist: local.
10) Enable Keyboard Shortcut Hints
	- key: enable_shortcut_hints; bool; default: true; persist: local.
11) Enable Audio Cues
	- key: audio_cues_enabled; bool; default: false; persist: local.

Contour Selection (pfsynth args and local editing aids)
1) Evolution Alpha (Eα) / Evolution Beta (Eβ)
	- keys: evolution_alpha, evolution_beta; floats 0..1; defaults 1.0; scope: Easel.
2) Yarn Alpha (Yα) / Yarn Beta (Yβ)
	- keys: yarn_alpha, yarn_beta; floats 0..1; defaults 1.0; scope: Easel.
3) C (integer slider/knob)
	- key: c_int; integer 1..12; default: 1; scope: Easel.
4) Radius Bias / Scale (px)
	- keys: r_bias_px ≥0 (default 1.0), r_scale_px ≥0 (default 100.0); scope: Easel.
5) Activations Resolution (frontend-only)
	- key: activations_resolution; integer 1..100; default: 12; scope: local+Easel.
	- Behavior: changing to a smaller resolution mutes any entries that would fall outside the new range (they are not deleted; they become muted/unselected). Increasing resolution unmutes nothing by default.
6) Activations Values (V) (frontend editing vector)
	- key: activations_values; array<float>; default derived from resolution (exact policy below); scope: Easel.
7) Activations Muted (frontend editing vector)
	- key: activations_muted; array<bool>; default false; scope: Easel.
8) Theta Window Mode (per Easel)
	- key: theta_mode; enum as above; default from App Config; scope: Easel. Custom min/max attached to Easel if chosen.
9) Render Size (per Easel)
	- key: render_px; enum as above; default from App Config; scope: Easel.

Clear behavior (activations)
- Clear resets the editing vectors to a minimal state:
	- resolution := 1
	- activations_values := [1.0]
	- activations_muted := [false]
	The user can immediately increase resolution afterward.

Defaults for activations
- For a new Easel: set resolution to App Config or 12; set activations_values to V=[0, 1.0, 1.0] (first index zero, next two active at 1.0);
- activations_muted default to false except as impacted by resolution downsize rule.

Contour Persistence / Saving
1) Snapshot Label / Note
	- keys: snapshot_label (string), snapshot_note (string multiline). Stored per snapshot.
2) b Signature Storage
	- keys: b_signature_bits (Vec<bool>), b_signature_hash (String). Both stored on snapshot for fast search and grouping without recomputing.
3) Duplicate Label Behavior
	- key: duplicate_label_behavior; enum {IncrementNumber}; default and only behavior: increment trailing number (or append “-2”, “-3”, …).
4) History Eviction Policy
	- Single path: Trim Oldest when exceeding max_history (no enum). Documented here for clarity.

Contour Image Export
1) Include Label in Export
	- key: export_include_label; bool; default: true. (Moved here from selection.)
2) Default Export Format
	- key: export_format; enum {PNG}; default: PNG.
3) Export Filename Pattern
	- key: export_filename_pattern; choice or custom. Default is the first option.
	- Built-in options:
	  - "{label}-{size}{unit}"
	  - "{$token}"
	  - "{$token}-{index}-{size}{unit}"
	  - "{label}-{date}-{time}-{size}{unit}"
	  - "{label}-{hash}-{size}{unit}"
	- Tokens:
	  - {label} (sanitized), {hash} (params hash), {size} (numeric), {unit} (defaults to "px", can be "in"), {index} (session/batch counter), {theta} (optional), {$token} (user batch token), {date} (YYYYMMDD), {time} (HHMMSS.microseconds6).
	- Note: {date}/{time} introduce non-determinism; use intentionally. Defaults avoid them.

---

## Data shapes

Snapshot
```
Snapshot {
  id: String,
  label: Option<String>,
  note: Option<String>,
  b_signature_bits: Vec<bool>,
  b_signature_hash: String,
  params: {
	 evolution: { alpha: f32, beta: f32 },
	 yarn: { alpha: f32, beta: f32 },
	 c_int: u8, // 1..=12
	 activations: Vec<f32>,
	 muted: Vec<bool>,
	 resolution: u32, // 1..=100 (frontend dimension; preserved for UI reproducibility)
	 theta_mode: DomainMode,
	 theta_min: Option<f64>,
	 theta_max: Option<f64>,
	 render_px: u32,
	 r_bias_px: f64,
	 r_scale_px: f64,
	 include_label: bool, // for export; part of request when enabled
  },
  render_meta: {
	 pixels: u32,
	 object_url: Option<String>, // or a deterministic key to reconstruct via cache
	 created_at: String, // ISO-8601 or omitted if strict determinism required
  }
}
```

History (RAM-only)
```
History {
  ring: VecDeque<Snapshot>, // capped at max_history via Trim Oldest
  window_k: u8,             // history_k
}
```

Settings
```
AppSettings {
  theme: Theme,
  show_recent_in_canvas: bool,
  history_k: u8,
  max_history: u16,
  default_render_px: u32,
  default_theta_mode: DomainMode,
  custom_theta_min: f64,
  custom_theta_max: f64,
  zoom_snaps: Vec<f32>,
  enable_shortcut_hints: bool,
  export_include_label: bool,
  export_format: ExportFormat,
  export_filename_pattern: String,
}
```

---

## State & transitions

Modes: Gallery | Easel | Info

Transitions
- Gallery → Easel: Open snapshot (clone params) or New Easel. Auto-render Easel.
- Easel → Gallery: Discard (confirm if unsaved). Save stays in Easel and appends snapshot to history head.
- Any → Info: switch via pip; back returns to prior mode.

History rules
- On Save: append snapshot to ring; if > max_history, trim oldest. Reset window to newest.
- Show Recent in Canvas = true: Primary Canvas shows Current/Previous; thumbs show K-1. If false: Primary shows Current; thumbs show K.
- Clicking Previous or a thumb: create a new Easel from clicked snapshot (non-destructive). New snapshot appears only after Save.
- Render keyboard shortcut: independent of trigger policy, shortcut (e.g. Ctrl+Enter or custom) invokes the same pathway as pressing Render.

Resolution change rules
- When decreasing resolution, any activations indices outside the new resolution become muted (not deleted). When increasing, new indices initialize to 0.0 and muted=true unless edited.
- Clear sets a single activation to 1.0 (index 1), unmuted; all others 0.0 muted=true.

---

## Components (Yew)

Layout & Navigation
- SplitLayout (30/70; 50/50 on right)
- PipNav (🗂️ Gallery | 🎛️ Easel | ❓ Info)

Gallery
- SnapshotList (grouped by b_signature_hash)
- SnapshotMeta (readonly)
- SettingsPanel (App Config subset: show_recent_in_canvas, history_k, max_history, defaults)

Easel
- EaselHeader (Back, Label, Save, Discard, Note)
- EvolYarnPanel (Eα/Eβ, Yα/Yβ)
- CParam (integer 1..12)
- ActivationsPanel (Resolution slider/int 1..100, Grid, Clear)
- DomainSizePanel (theta mode, custom min/max, render size, radius, include label)
- RenderControls (Render, Download, Export, Zoom)
- EaselCanvasRow (current vs previous)
- HistoryStrip (K or K-1 thumbnails)

Info
- InfoContent (onboarding & shortcuts)

Atoms/Molecules
- Buttons, Selects, Inputs, SliderField, Toggle, Panel, Popover, Toast, Badge

Accessibility
- Roles for lists, groups, dialogs; focus management; keyboard parity. High-contrast defaults maintained.

Accessibility acceptance checklist
- Focus order: fundamental order (Foc1) left-to-right regions → PipNav (nav) → Left Panels (controls) → Canvas Row (main) → History Strip (region) → Footer/Toasts. Provide region jump shortcuts (e.g., Alt+1..Alt+4) to move focus to the start of each region. Within each region, tab order follows DOM (Foc1); no roving tabindex used for thumbnails.
- Thumbnails: every thumbnail is tabbable; the number of thumbnails is user-configured (history_k). Optional arrow-key navigation may be added in addition to tab.
- Target sizes & spacing: minimum 44×44 px interactive targets; minimum 12 px spacing between adjacent interactive elements.
- Contrast: WCAG AA for all text; aim for AAA on primary surfaces for body text where feasible.
- Reduced motion: respect prefers-reduced-motion; disable nonessential transitions/animations.
- Keyboard parity: shortcuts for Render, Save, Discard, Toggle “Show Recent in Canvas”, and Navigate History (prev/next).
- Live regions: aria-live=polite for toasts and status updates (render start/finish); avoid interrupting typing.

---

## Theming (Color Palette)

Dark Theme (default)
- Background: #0B0D10
- Surface Primary: #111418
- Surface Secondary: #161A20
- Border Primary: #222831
- Border Secondary: #2A313B
- Text High: #E6E9EE
- Text Muted: #A8B0BD
- Accent Primary: #3DA9FF (focus ring + primary interactive)
- Accent Secondary: #FF8A3D
- Success: #2EA043
- Warning: #F5A524
- Danger: #FF5A5F
- Overlay Scrim: rgba(0,0,0,0.6)

Light Theme (toggle)
- Background: #F7F9FC
- Surface Primary: #FFFFFF
- Surface Secondary: #F0F4F8
- Border Primary: #D1D9E2
- Border Secondary: #C2CBD6
- Text High: #13181F
- Text Muted: #5E6A75
- Accent Primary: #006DCC
- Accent Secondary: #CC5E00
- Danger: #D92D3A
- Success: #2F8F41

Notes
- Provide `.theme-dark` / `.theme-light` class at root to swap CSS variable sets.
- Maintain WCAG AA contrast for all text; body text aims for AAA on dark backgrounds.
- Elevation (optional future): add subtle shadow for dialogs and popovers.

## Typography System

Font Stacks
- Sans (UI): system-ui,-apple-system,Segoe UI,Roboto,Ubuntu,Cantarell,Noto Sans,Arial
- Mono (numbers, hashes): ui-monospace,SFMono-Regular,Menlo,Consolas,"Liberation Mono",monospace

Hierarchy (16px root)
- H1 (App Title): 32px / 1.15, weight 700
- H2 (Section/Dialog): 20px / 1.25, weight 600
- Panel Title: 14px uppercase or tracked +1%, weight 600
- Body Primary: 15–16px / 1.4, weight 400
- Body Secondary: 14px / 1.4, weight 400
- Metadata / Badges: 12px / 1.3, weight 500
- Micro Captions: 11px / 1.2 (limit usage; ensure contrast)

Numeric Display
- Use mono stack for activations, E/Y/C values, hashes, bitmasks.
- Precision: 3 decimals for floats; radius scale 2 decimals.

Styles
- Bold reserved for hierarchy & active pip.
- Italic minimal (placeholder or note hint).
- Underline only for links.
- Focus: rely on ring/outline, not weight changes.

Accessibility
- Minimum interactive text size 14px.
- Provide ARIA labels for icons (pips, action buttons).

Rationale
- System stacks avoid font loading penalties and maintain consistent metrics across platforms.


---

## Render policy contract (detailed)

Modes
- OnDemand: render only when the user explicitly presses Render (or the shortcut). No automatic renders from control changes.
- Debounced: render after the user stops changing a control for `render_debounce_ms` (default 300 ms), with a hard `maxWait` to allow occasional updates during long interactions.
- OnRelease: render when the user commits the change (keyup, pointerup, Enter/blur), not during the interaction.

Event sources → commit behavior
- Keyboard (arrows/page on sliders/number fields):
	- Debounced: fire on idle (trailing). If the user pauses ≥ debounce, dispatch.
	- OnRelease: dispatch on keyup.
	- OnDemand: no auto render.
- Pointer drag (sliders/knobs):
	- Debounced: trailing-only with `maxWait=1200 ms` to provide periodic updates on long drags.
	- OnRelease: dispatch on pointerup.
	- OnDemand: no auto render.
- Text inputs (float/int):
	- Debounced: trailing on idle and also on blur (leaving the field).
	- OnRelease: Enter or blur dispatches.
	- OnDemand: explicit Render only.

Debounce semantics
- Edges: trailing-only (no leading).
- Duration: `render_debounce_ms` (default 300, min 30, max 2000). Max wait: 1200 ms.
- Shared debouncer: all controls share the same debounce timer so successive tweaks coalesce (M1).

Coalescing and dispatch
- Parameter hashing: skip dispatch if params are unchanged vs the last committed render (C1).
- Global throttle: none beyond debounce (R2).
- Latest-wins: each dispatch carries a monotonic request id; stale responses are ignored (R1).
- In‑flight policy: new changes may dispatch while a render is in-flight; older responses will be dropped via latest‑wins (I1).

Out of scope for now
- Zoom/Pan do not trigger renders and are not implemented yet; no policy applies until those features exist.

Acceptance checks
- Debounced: during a slider drag, previews update no more often than every `maxWait` and within ~`render_debounce_ms` after the user stops.
- OnRelease: a render occurs exactly once per commit action (keyup, pointerup, Enter/blur).
- OnDemand: no renders occur from control changes; explicit Render produces one dispatch; stale responses never overwrite newer ones.

---

## Persistence & migration (localStorage)

Namespace and granularity
- Prefix all keys with `pfse:` and keep flat names (no version in key names). Example keys:
	- `pfse:theme`, `pfse:render_trigger_policy`, `pfse:render_debounce_ms`, `pfse:show_recent_in_canvas`,
	- `pfse:history_k`, `pfse:max_history`, `pfse:default_render_px`, `pfse:default_theta_mode`,
	- `pfse:custom_theta_min`, `pfse:custom_theta_max`, `pfse:zoom_snaps`, `pfse:enable_shortcut_hints`,
	- `pfse:export_include_label`, `pfse:export_format`, `pfse:export_filename_pattern`,
	- `pfse:version` (schema version scalar, e.g., 1).

Storage format
- Separate keys per setting (no single mega JSON blob). Values are JSON scalars/arrays where natural (e.g., `zoom_snaps` array).

Migration policy (Option A: keep flat keys forever)
- On version bump (e.g., 1 → 2):
	1) Read existing flat `pfse:*` keys and transform in-memory to the new schema.
	2) Write transformed values back to the same flat keys (no `v2` namespace).
	3) Also write a one-session backup of prior values under `pfse:backup:v1:*` (read-only; not live).
	4) Set `pfse:version` to the new version.
	5) On next launch, delete any `pfse:backup:*` keys.
- Missing/unknown keys: fall back to defaults and write back normalized values lazily on first save.

Corruption handling (Cx2)
- If a value fails to parse, fall back to defaults and immediately copy the corrupted raw value to `pfse:corrupt:<key>` for the current session (debug visibility). Clean up `pfse:corrupt:*` on next launch.

Quotas and limits (Q2)
- No explicit byte cap; typical browser quotas apply. History and snapshots remain RAM-only.

User-visible behavior
- On migration, no dialogs are shown. If a setting cannot be migrated, defaults apply and a non-blocking toast may inform the user.

Acceptance checks
- Fresh profile: defaults load and persist across reloads.
- Migration: bumping `pfse:version` transforms values, writes flat keys, creates `pfse:backup:vX:*`, and removes backups on the next launch.
- Corruption: invalid JSON is quarantined under `pfse:corrupt:*`, app continues with defaults.

---

## Blob URL lifecycle (preview & export)

Creation (U1)
- Generate an object URL only after a successful render completes. In‑flight renders do not allocate interim URLs.

Replacement (Rr1)
- On re-render: create the new Blob & object URL, update UI to reference it, then revoke the previous URL (drop order prevents flicker if creation fails).

Eviction (E1)
- When trimming oldest snapshot from history (ring eviction), revoke its `object_url` immediately.

Revocation cadence (V2)
- Use a deferred revoke (microtask / next tick) after UI swap to avoid race conditions where React/Yew diffing might still reference the old URL momentarily.

Download/export (D1)
- Reuse the preview’s Blob/object URL for export/download actions. No duplicate Blob allocation; avoid extra memory.

Error resilience (Er1)
- If Blob creation fails: keep prior preview visible, emit a toast (“Render failed; prior image retained”). Do not revoke the old URL in this case. Provide a retry shortcut.

Memory hygiene
- Maintain a counter of active URLs; optional debug panel may list them in development.
- Upper bound expectation: active URLs <= history_k + (1 current) (e.g., 7 when K=6 with Show Recent). Any excess triggers a warning log and forced revoke sweep.

Acceptance checks
- After a sequence of N renders (N>5), only the latest preview plus history thumbnails have active URLs; no orphaned URLs remain.
- Evicting a snapshot decrements active URL count by 1 within the next tick.
- Export reuses preview URL; no additional URL appears in the list.

---

## Export unit & DPI policy

Goal
Provide meaningful physical size metadata when `{unit}` resolves to `in` so external design tools interpret exported images at a predictable scale.

Semantic units (Ufmt2)
- `{unit}` token supports `px` (default) and `in`. When `in` is selected in a filename pattern, the export embeds DPI metadata.

DPI configuration (Dpi2)
- New setting: `export_dpi` (integer; default 300; min 72; max 1200) stored under `pfse:export_dpi`.
- Changing `export_dpi` affects subsequent exports only (no retroactive mutation of existing snapshots).

Physical size derivation
- width_inches = render_px / export_dpi.
- Height derived from square or actual aspect (future). Current assumption: square images (height = width). If aspect support is added, apply same formula independently.

Embedding metadata
- For PNG: if the image generation path can set pHYs chunk, encode pixels per meter = round(export_dpi / 0.0254). If not supported, fallback is labeling only (log a warning once per session).
- Determinism: export_dpi is deterministic user input; no time-based metadata added.

Inline UI hint (H1)
- When `{unit}` pattern includes `in`, show: “Export will be tagged at <export_dpi> DPI (~<width_inches> in)” with width_inches rounded to two decimals.
- If the encoder cannot embed DPI, append “(metadata unsupported; naming only)” and suppress repeated notices after first toast.

Validation & clamping
- On input: clamp to [72, 1200]; invalid parse resets to previous value; toast on clamp.

Acceptance checks
- Default export (px) contains no DPI metadata chunk.
- Switching to a pattern with `in` and export_dpi=300 produces a PNG whose reported DPI in a supporting tool ≈300.
- Adjusting export_dpi updates the inline hint immediately.
- If metadata embedding unsupported, users see a one-time toast; inline hint includes fallback note.

---

## Audio cues (optional, accessible feedback)

Goal
Provide lightweight audio feedback for critical event types to aid accessibility and reinforce status changes, without introducing nondeterminism to visual outputs.

Enable/disable
- Controlled by `audio_cues_enabled` (default false). When disabled, no audio nodes are created.

Event types and tones
- success → 100 Hz
- info → 200 Hz
- warning → 300 Hz
- alert/error → 400 Hz
- delete/trash → 500 Hz

Synthesis
- Web Audio API; sine wave oscillator; duration 1.0s; amplitude envelope `a(t) = e^(-5t)` for t in [0, 1].
- Master gain scaled to a comfortable default; a future per-type gain map can be added if necessary.

Trigger points
- Render finished (success/fail), snapshot saved, export completed, invalid input clamped, destructive actions (delete/clear) after confirmation.

Accessibility
- Audio cues complement—not replace—visual indicators and aria-live announcements.
- Respect user settings: if system “reduced motion/sounds” is detectable, suppress by default (future-friendly; currently gated only by app toggle).

Determinism
- Audio playback does not affect render outputs; it’s purely side-effect UI feedback. Timing is user/input-driven.

Acceptance checks
- With audio disabled, no audio context is created and no audio starts.
- With audio enabled, each event triggers a single tone with the specified frequency and envelope; multiple rapid events queue or de-duplicate to avoid cacophony.

## Styling strategy (CSS + tokens)

Decision
- Use plain CSS custom properties (design tokens) with an optional Rust-based generator to emit a single `design_tokens.css`. No PostCSS/Sass/Tailwind/CSS-in-JS. Keep the chain simple and transparent.

Artifacts (no build complexity)
- style/design_tokens.css — token definitions via `:root { --pfse-* }`; theme overrides via `.theme-dark` / `.theme-light` blocks.
- style/base.css — reset + base elements + layout primitives (stack/row/grid) referencing tokens.
- style/components.css — reusable components (panel, toolbar, btn, input, pip-nav, cards, grids, toast, overlay) that consume tokens.
- style/theme.light.css — optional split for light theme; may be merged into `design_tokens.css` as a `.theme-light` block.

Token conventions
- Prefix all tokens with `--pfse-` (deterministic and grep-friendly). Examples:
	- Colors: `--pfse-color-bg`, `--pfse-color-surface`, `--pfse-color-text-hi`, `--pfse-color-text-muted`, `--pfse-accent`, `--pfse-danger`.
	- Spacing scale: `--pfse-space-0`, `--pfse-space-1`, `--pfse-space-2`, `--pfse-space-3`, ...
	- Radii: `--pfse-radius-sm`, `--pfse-radius-md`, `--pfse-radius-lg`.
	- Borders: `--pfse-border`, `--pfse-border-muted`.
	- Typography: `--pfse-font-ui`, `--pfse-font-mono`, `--pfse-text-size`, `--pfse-line-height`.
	- Effects: `--pfse-shadow-1`, `--pfse-shadow-2`, `--pfse-z-overlay`.

Theming and runtime swap
- Add `.theme-dark` or `.theme-light` on the `<body>`; those classes override a subset of tokens. No JS/CSS framework needed.
- Accessibility: Tokens must maintain WCAG AA contrast at a minimum for text and controls in both themes.

Programmatic generation (optional)
- A tiny Rust generator (build script or separate tool) can emit `design_tokens.css` from a typed map of tokens to prevent drift between code and styles. The generated file remains human-readable and can be committed for visibility.
- No minification step is required at this stage; file sizes will be small. We can optionally add a minify step later with a single self-contained CLI if needed.

Ownership: components and systems
- We will author and maintain the CSS for: grid layouts, cards/panels, buttons, inputs/selects/sliders, toolbar, navigation pips, history strip, gallery grid, canvas frame, overlays/popovers/toasts.
- Scope explicitly excludes third-party utility frameworks; everything uses tokens and a small set of predictable classes.

Determinism & performance
- Tokens and class names are stable and deterministic. No time-based content or randomization in stylesheets.
- Prefer GPU-friendly properties (transform/opacity) when animating; disable nonessential animations by default; respect `prefers-reduced-motion` via token or media query.

---

## CSS primitives and components (inventory)

Utilities (layout/spacing/visual)
- Layout: `.stack` (vertical stack with `gap`), `.row` (horizontal flex row with `gap`), `.cluster` (wrap row with `gap`), `.grid` (generic CSS grid; columns via modifiers), `.scroll-y` (overflow-y auto), `.center` (center content), `.fill` (flex:1), `.grow` (flex-grow:1).
- Spacing: `.pad-sm|md|lg`, `.gap-sm|md|lg` (minimal set; prefer component-internal spacing via tokens to avoid utility bloat).
- Surface & borders: `.surface`, `.surface-2`, `.border`, `.border-muted`, `.radius-sm|md|lg`.
- Typography helpers: `.text-muted`, `.text-mono`, `.label`, `.caption`.
- Visual: `.elev-1` (shadow), `.scrim` (overlay background using `--pfse-z-overlay`).

Structural blocks
- `.app-shell` — fixed desktop layout container.
- `.split-layout` — implements 30/70 vertical split; right side subdivides 50/50 horizontally.
- `.pip-nav` / `.pip` — top pips (Gallery/Easel/Info); `.pip--active` modifier.
- `.workspace` — right side wrapper.
- `.canvas-row` — primary canvas row; variants `.canvas-row--single` (Current only) and `.canvas-row--dual` (Current/Previous side-by-side).
- `.history-strip` — bottom thumbnails grid/row.

Components
- `.panel` — card-like container for control groups; `.panel__title`, `.panel__body`; modifiers `.panel--accent`, `.panel--inline`.
- `.toolbar` — row with grouped controls; responsive gaps; focus ring via token.
- `.btn` — base button; modifiers `.btn--primary`, `.btn--ghost`, `.btn--danger`, `.btn--icon`.
- `.input`, `.select`, `.slider`, `.toggle` — form controls with consistent height, padding, and focus outline.
- `.card` — visual container for snapshots; `.card--snapshot` adds image ratio and footer.
- `.badge`, `.chip` — small metadata indicators.
- `.thumbnail` — for history/galleries; keyboard-focusable; shows active/hover outline.
- `.grid-gallery` — gallery layout; auto-fit columns.
- `.grid-history-strip` — K-thumbnail row with stable sizing.
- `.easel-controls` — left column controls stack for Easel.
- `.easel-canvas-frame` — image frame; includes background, border, and zoom fit handling.
- `.settings-list` — vertical list of labeled controls with consistent spacing.
- `.popover`, `.toast`, `.overlay` — lightweight feedback containers.

Naming
- Use a light BEM style: `block__element--modifier`. Keep blocks terse and consistent with the component names above.
- All sizes/colors/spacing derive from tokens; avoid hard-coded literals in component rules.

Acceptance notes
- Each block lists predictable elements/modifiers; keyboard focus state is visible (token-driven ring) and passes contrast checks.

---

## Roadmap (single track)

R0 — Baseline snapshot
- verify render orchestrator baseline (cache, download, zoom, view state) is stable (tests pass).
- Tag: ui-legacy-baseline.

R1 — Dual UI scaffolding (behind flag)
- Add SplitLayout (30/70; right 50/50) and PipNav; mount Gallery/Easel/Info as empty panels.
- Add a runtime “Use New UI” gate (localStorage: ui:new=true) to flip between UIs without removing legacy.
- Acceptance: Both UIs mount without errors; legacy Render works.

R2 — Renderer switchover (minimum viable new UI)
- Wire new Easel to existing state & orchestrator with the minimum set:
	- SplitLayout, PipNav
	- EaselHeader (Label), RenderControls (Render/Download/Zoom)
	- EvolYarnPanel (Eα/Eβ, Yα/Yβ), CParam (1..12)
	- DomainSizePanel (Theta/Size/Radius)
	- ActivationsPanel (Resolution 1..100 input/slider + Grid + Clear → resolution=1; V=[1.0]; M=[false])
	- EaselCanvasRow (Current only)
	- SettingsPanel (Show recent, Render Trigger Policy, render_debounce_ms)
- Acceptance: With flag on, Easel adjusts params and renders; previews match legacy.

R3 — Make new UI default; retain legacy fallback briefly
- Default to new UI; provide hidden toggle to return to legacy during soak.
- Remove legacy-only controls from DOM (keep code path for one milestone).
- Acceptance: Parity for daily usage (render, download, zoom, size, theta, E/Y/C, V editing + Clear).

R4 — Primary Canvas Row toggle
- Implement Show Recent in Canvas: when true, Current/Previous equal-size; when false, Current only and K thumbs.
- Acceptance: Layout responds to setting; no regressions.

R5 — History ring + window (K) and Max History
- Add RAM-only history ring with Trim Oldest; implement K windowing and reset-to-latest behavior.
- Thumbnail click → spawn Easel non-destructively; Previous shows last committed.
- Acceptance: History behaves as specified; memory bounded by max_history.

R6 — Gallery grouping by b + management actions
- Compute and store b_signature_bits/hash on snapshots; group in Gallery.
- Actions: Open in Easel, Duplicate (label increment), Download.
- Acceptance: Group list is performant and consistent.

R7 — Export patterns UI
- Implement export filename patterns and {$token}; include {unit} (default px).
- Acceptance: Filenames render per template; deterministic unless date/time chosen.

R8 — Info page + A11y polish & remove legacy
- Fill onboarding & shortcuts; audit focus and contrast; remove legacy fallback after soak passes.

Rollback & safety
- R1–R3 keep a runtime flag for instant UI switch if issues arise.
- Remove the flag at R8 after acceptance.

Quality gates
- cargo check/test green; no functional regressions.
- Lint/format; zero new warnings where practical.

### CSS deliverables and verification by milestone

- R0 — Baseline snapshot
	- Capture existing `style.css` as reference; identify initial token set mapping from Theming/Typo to `--pfse-*` names.
	- Verification: manual visual baseline for current app; note hotspots to convert to tokens.

- R1 — Dual UI scaffolding (behind flag)
	- Add `style/design_tokens.css` (Dark + Light blocks) and `style/base.css` with layout primitives (`.split-layout`, `.pip-nav`, `.stack`, `.row`).
	- Seed `style/components.css` with `.panel`, `.btn`, `.toolbar` minimal definitions.
	- Verification: DOM has expected classes; tokens resolve; focus outlines visible for buttons/links.

- R2 — Renderer switchover (minimum viable new UI)
	- Flesh out `.easel-controls`, `.easel-canvas-frame`, `.canvas-row--single`, `.input/.select/.slider/.toggle`, `.activations-grid` minimal styling.
	- Ensure consistent control sizing; align labels; define error/disabled states tokens.
	- Verification: Easel renders cleanly; keyboard navigation across controls shows token-driven focus; canvas frame scales without overflow.

- R3 — New UI default; legacy fallback brief
	- Remove legacy-only CSS; consolidate rules; ensure no unused selectors remain for legacy controls.
	- Verification: CSS audit shows no obvious dead rules; bundle size roughly stable or reduced.

- R4 — Primary Canvas Row toggle
	- Implement `.canvas-row--dual` equal sizing and responsive collapse logic; adjust history strip counts.
	- Verification: Toggling setting swaps class and layout instantly; images remain pixel-aligned.

- R5 — History ring + window
	- Style `.grid-history-strip` with fixed-height thumbnails and keyboard focus/active state.
	- Verification: K window changes adjust grid without layout shift; scroll performance remains smooth.

- R6 — Gallery grouping by b
	- Add `.grid-gallery`, `.card--snapshot`, group headers, and metadata badges.
	- Verification: Grouping headings readable; cards align; selection affords clear.

- R7 — Export patterns UI
	- Style export pattern list/editor; introduce `.badge` and `.chip` for tokens/units; reinforce mono numerics class usage.
	- Verification: Example filename preview reflects tokens; accessibility labels present.

- R8 — Info + A11y polish & remove legacy
	- Complete Info styles; run a11y pass: focus rings, contrast, target sizes; remove leftover legacy CSS.
	- Verification: Keyboard-only flow works; contrast meets AA; no legacy selectors remain.

---

## Product acceptance metrics (R2–R5)

R2 — Renderer switchover
- First render latency: from commit (keyup/pointerup/blur) to image swap ≤ 800 ms at 1400 px.
- Keyboard-only flow (open → adjust → render → download) completes ≤ 30 s without mouse.
- Debounced policy: during a 2 s continuous slider drag, ≤ 2 renders fire (due to maxWait), and the final render arrives ≤ 400 ms after release.

R3 — New UI default
- Cold load to interactive (SplitLayout + PipNav visible) ≤ 1500 ms.
- Shortcuts: Render, Save, Discard, Toggle Canvas Recent recognized and functional.
- Memory: active object URLs ≤ 7 at default K=6.

R4 — Primary Canvas Row toggle
- Toggle Show Recent in Canvas updates layout in ≤ 50 ms (class swap + repaint).
- Dual canvas correctness: both images equal the corresponding single renders’ pixel hashes.
- Focus stability: toggling 5× preserves focus region each time.

R5 — History ring + window
- Render latency growth with history up to 64 < 10%.
- Thumbnail navigation: tabbing across K items is responsive (no visible lag) and focus outline always visible.
- Eviction: saving snapshot #65 revokes #1’s URL within ≤ 100 ms.

---

## Info page structure (outline)

Sections
- Quick Start
	- What is the Easel; how to adjust E/Y/C/V; Render trigger policies; Clear behavior; Save vs Discard.
- Snapshots & History
	- How snapshots are created; K window; Previous in canvas; restore as new Easel; grouping by b.
- Shortcuts
	- Render, Save, Discard, Toggle Show Recent, Navigate History; region jump keys.
- Determinism & Exports
	- Deterministic rendering; filename tokens; unit/DPI policy; when to avoid date/time tokens.
- Troubleshooting
	- Common errors (invalid ranges), where to find toasts, resetting settings to defaults.

Acceptance
- A new user can complete: open → adjust → render → save → export in under 1 minute following the page.
- All shortcuts listed match the actual bindings; examples reflect current defaults.

---

## Snapshot IDs & label rules

ID scheme
- Use deterministic content hash (SHA-256 truncated to 16 hex chars) of the snapshot params (excluding render_meta and label/note) for `id`. This ensures identical param sets produce the same id, aiding deduplication.
- If a collision occurs due to identical params but distinct label/note desired, a second snapshot is still allowed (UI groups by id; label differentiates). Collision probability negligible.

Params hash input order
1) evolution.alpha, evolution.beta
2) yarn.alpha, yarn.beta
3) c_int
4) activations vector values (resolution count only)
5) muted vector bits (resolution count only)
6) resolution
7) theta_mode + optional theta_min, theta_max
8) render_px
9) r_bias_px, r_scale_px
10) include_label

Label sanitization
- Allow letters, numbers, space, underscore, dash. Replace other characters with dash. Collapse multiple dashes to one. Trim leading/trailing spaces/dashes. Max length 48 characters.
- Empty label after sanitize → treat as None.

Duplicate label increment
- When saving a snapshot with a label that already exists (case-insensitive) among current history entries, append or increment a numeric suffix with a dash delimiter: `Label`, `Label-2`, `Label-3`, ...
- If label already ends with `-<n>` where `<n>` is an integer, increment `<n>`.
- Cap suffix at 999; beyond that revert to using hash tail (`Label-ab12`).

Display fallback
- If label None: show `∅` or first 6 chars of id (configurable future). Export filename pattern `{label}` uses sanitized label or falls back to id prefix.

Acceptance checks
- Two identical param sets produce same id.
- Label with illegal chars (`My*Label%Test`) sanitizes to `My-Label-Test`.
- Saving `Frame` repeatedly: `Frame`, `Frame-2`, `Frame-3`.
- Suffix increments properly (`Image-7` → `Image-8`).

---

## Testing plan notes

Unit tests
- Filename pattern resolver: tokens expansion (`{label}`, `{size}`, `{unit}`, `{hash}`, `{index}`, `{theta}`, `{$token}`) with DPI logic when unit=in.
- Label sanitizer & duplicate incrementer (cases: illegal chars, existing suffix, max suffix rollover).
- Settings persistence round-trip (each pfse:* key, corruption fallback path using injected bad JSON).
- Render policy timing: simulate rapid slider changes, assert ≤2 renders for 2s drag (Debounced), exactly one for OnRelease event.
- Snapshot id hash stability: identical params yield identical id; changing any param alters id.

Integration tests (wasm/browser harness)
- Keyboard-only full flow: create snapshot, restore from history, export image; verify URL count constraints.
- History ring eviction: fill to max_history +1 and assert oldest preview revoked.
- DPI export: when unit=in and export_dpi=300, PNG reports expected pHYs value (if encoder path supports it).
- Audio cues: enabling audio triggers oscillator on success; disabled mode emits none.

A11y checks
- Programmatic focus order matches declared region order; thumbnails all tabbable.
- Contrast snapshot: sample computed styles for text/border tokens and assert ratios meet AA.
- Reduced motion: with prefers-reduced-motion simulated, transitions duration=0.

Performance smoke
- Measure first render latency at default size; assert under threshold (800 ms) in test harness (approximate via mocked timer or instrumentation hooks).

Non-goals (for testing scope now)
- Visual diffing of full images (future regression harness). Rely on param hash + sanity size.
- Multi-tab synchronization.

Acceptance
- All unit tests pass; integration scenarios green; no orphaned object URLs after test suite run.

## Component readiness matrix

Must-have for renderer switchover (S2)
- SplitLayout (30/70; right 50/50)
- PipNav (🗂️/🎛️/❓)
- EaselHeader (Label; Save/Discard can be placeholders initially if snapshot store is not live)
- EvolYarnPanel (E, Y)
- CParam (integer 1..12)
- ActivationsPanel (Resolution 1..100 input/slider, Grid, Clear → resolution=1; V=[1.0]; M=[false])
- DomainSizePanel (Theta mode + Size + Radius bias/scale)
- RenderControls (Render/Download/Zoom)
- EaselCanvasRow (Current image; Previous optional in S2)
- SettingsPanel (Show recent in canvas; Render Trigger Policy; render_debounce_ms)

Can ship after facelift (post-S2)
- EaselCanvasRow with Previous equal-size (S4)
- HistoryStrip with thumbnails up to K (S5)
- Gallery SnapshotList grouped by b_signature_hash (S6)
- SnapshotMeta (Note editor, extended label tools) (S6+)
- Export pattern selector with {$token}, unit chooser (S7)
- Preferences page with all App Config (broader surface) (S7+)
- Info page content and tutorials (S8)

Defer / optional
- Advanced zoom snap customization UI
- Light theme visual tuning pass
- Extended numeric formatting preferences

## Notes for PM & Principal Engineer

PM
- The UI encourages quick exploration through a stable split and a first-class Easel. History is simple, visual, and non-destructive. Grouping by b supports thematic browsing. Export patterns enable batch workflows with predictable filenames; date/time is optional and labeled as non-deterministic.

Principal Engineer
- No core API changes in V1; we build a thin, deterministic management layer. History is RAM-only with Trim Oldest; visible K is just a window. We precompute and store b_signature_hash on snapshot to support fast future search. Include Label is considered an export decision (and request parameter when enabled). Activations resolution/muted are treated as frontend controls; we retain them in snapshots for reproducibility of UI state. All new tokens (e.g., {unit}, {$token}) are resolved client-side before download.

---

## Legacy UI Removal Plan

Goal
Remove all legacy toolbar/layout code and assets once the new UI (Easel/Gallery/Info + SplitLayout) reaches parity (roadmap stage R3 complete) without retaining dead branches or feature flags.

What to delete
1. Legacy toolbar container and inline action blocks in `lib.rs` (the previous monolithic flex "toolbar" div).
2. Old Halves Debug Box component (`components/halves_debug_box.rs`) if not already deleted and its export in `components/mod.rs`.
3. Legacy layout CSS classes specific to toolbar density (e.g., `.toolbar` if no longer used, plus contiguous inline style helpers that only made sense for the old single-row grouping).
4. Unused spacing utility classes that were only referenced by legacy clusters (confirm no reuse before deletion).
5. Any persistence shim keys that exist solely for legacy view state snapshots (replace with consolidated settings keys).
6. Documentation references describing the legacy toolbar flow (e.g., old README sections referencing the flat toolbar) — update to point to PipNav + SplitLayout.

Safe sequencing
1. Mark legacy blocks with `// LEGACY_REMOVE_R3` comments prior to deletion (temporary instrumentation one commit before removal for clear review).
2. Capture a final snapshot of functional parity (render, download, zoom, activations editing) using the new UI in an outcome doc.
3. Delete code paths and run: `cargo check --examples` + `cargo test` to ensure no dangling imports.
4. Prune CSS: remove classes; run a grep of removed selectors to confirm zero references.
5. Remove feature flag gate (localStorage ui:new) and fallback toggle.
6. Update `PLAN.md` and `README.md` to strike legacy references and confirm R3 completion.

Verification checklist
- Build passes without references to `toolbar` or `HalvesDebugBox`.
- No warnings about unused modules previously powering legacy layout.
- Visual regression: compare a controlled parameter set in old vs new before deletion (stored render hashes matching).
- All settings (Render Trigger Policy, debounce, show_recent_in_canvas, history_k, max_history) accessible via new SettingsPanel.

Post-removal cleanup
- Consolidate imports in `lib.rs` (remove unused use-lines).
- Re-run Clippy to catch stale allowances.
- Ensure tests referencing legacy IDs/ARIA labels updated to new semantic roles.

Rollback note
After deletion there is no in-repo rollback path; recovery would require git history checkout. Acceptable since parity + soak established at R3.


