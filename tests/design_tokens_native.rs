#![cfg(not(target_arch = "wasm32"))]

#[test]
fn token_source_contains_expected_variables_native() {
    // Host-only mirror of the static CSS token presence check.
    const CSS: &str = include_str!("../style/design_tokens.css");
    for needle in [
        "--pfse-surface-primary:",
        "--pfse-text-high:",
        "--pfse-border-primary:",
        "--pfse-accent-primary:",
        "--pfse-spacing-3:",
        "--pfse-radius-md:" ] {
        assert!(CSS.contains(needle), "Missing expected token '{}'", needle);
    }
}
