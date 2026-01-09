# 17 — Export filename resolver (Outcome)

Status: completed
Branch: 17-export-filename-resolver

Summary
- Added `src/export.rs` providing a deterministic filename resolver:
  - Tokens: {preset}, {size}, {label?}, {hash}, {hash8}
  - Non-deterministic tokens {date}/{time} detected for UI hinting (left unresolved)
  - Unknown tokens left as-is
  - Sanitization: safe preset component; trim leading/trailing hyphens after optional label removal
- Integrated Download button to use the resolver (pattern + include_label from settings; size from default render size).
- Settings Panel: existing hint for {date}/{time} remains; defaults to {label?}--{hash8}.png.

Files changed
- Added: `src/export.rs` (unit tests included)
- Updated: `src/components/split_layout.rs` (resolver wiring)
- Updated: `src/lib.rs` (public export module)
- Docs: README Deterministic exports section, CHANGELOG Unreleased entry

Tests
- Unit tests for resolver: token expansion, unknown token passthrough, nondeterminism detection
- Frontend crate tests: PASS locally

Quality gates
- Build: PASS
- Tests: PASS
- Lint: not run; minor warnings remain (non-blocking)

Notes
- A future enhancement could reuse the orchestrator’s actual last render hash when exposed, instead of recomputing.
- Patterns with {date}/{time} are permitted but discouraged; users see an inline hint in Settings.
