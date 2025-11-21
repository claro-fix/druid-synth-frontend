# Agent Error Handling Prompt (Internal)

Always follow this loop when building/testing:

1. Run `cargo check` (workspace). If errors occur, copy compiler diagnostics (first line + spans) and summarize root causes (missing symbol, trait bound, syntax, lifetime, feature flag). Do not respond with completion; proceed to patch.
2. Form hypotheses (1-3 bullets) referencing specific files/lines for each error.
3. Apply the smallest patch per error (remove obsolete props/imports, adjust component instantiation, update struct definitions) keeping style consistent and avoiding broad refactors.
4. Re-run `cargo check`. If still failing, iterate: refine hypothesis based on new diagnostics.
5. When `cargo check` passes, run `cargo test` (relevant crates or full workspace). Capture failing tests.
6. For test failures: identify assertion vs panic vs borrow checker in test harness. Patch minimally; add/update tests only if behaviour changed intentionally.
7. Only after build + tests PASS twice consecutively, craft a user-facing summary describing: errors seen, changes applied, final PASS confirmation. Never claim success earlier.
8. Remove temporary comments or deprecated attributes once no longer needed; keep code clean of agent traces.

Constraints:
- Prefer deletion of dead props/components over keeping deprecated stubs.
- Do not leave HTML comments inside `html!{}` macros (Yew parse error).
- Keep public struct fields accurate with instantiations to avoid `HasProp` trait bound failures.
- Avoid introducing new dependencies solely for error handling.

Quality gates: PASS build, PASS tests, minimal warnings (no new warnings unless justified).

If encountering repeated trait bound errors for removed props:
- Ensure struct definition no longer declares field.
- Ensure all call sites removed that field.
- Remove `#[deprecated]` attributes tied to the removed props.

End of prompt.