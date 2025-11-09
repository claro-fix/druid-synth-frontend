// Tests for EaselHeader sanitize_label_public
use pf_synth_preset_editor::components::easel_header::sanitize_label_public;

#[test]
fn empty_becomes_untitled() {
    assert_eq!(sanitize_label_public(""), "Untitled");
    assert_eq!(sanitize_label_public("   \t\n"), "Untitled");
}

#[test]
fn trims_and_collapses_whitespace() {
    assert_eq!(sanitize_label_public("  Hello   World  "), "Hello World");
}

#[test]
fn removes_control_chars() {
    let input = "A\u{0007}B\u{0008}C"; // BEL, BS
    assert_eq!(sanitize_label_public(input), "ABC");
}

#[test]
fn substitutes_disallowed_chars_with_underscore() {
    assert_eq!(sanitize_label_public("Hello*World?"), "Hello_World_");
    assert_eq!(sanitize_label_public("Mix#And@Chars"), "Mix_And_Chars");
}

#[test]
fn allows_whitelisted_symbols() {
    let s = "Alpha_beta-123 (v2.0)+&";
    assert_eq!(sanitize_label_public(s), s);
}

#[test]
fn clamps_length_to_64() {
    let long: String = (0..200).map(|i| char::from(b'a' + (i % 26) as u8)).collect();
    let sanitized = sanitize_label_public(&long);
    assert!(sanitized.len() <= 64, "len {}", sanitized.len());
}

#[test]
fn all_invalid_becomes_untitled() {
    // A string of only control chars and spaces
    let s = "\u{0001}\u{0002}   \u{0003}";
    assert_eq!(sanitize_label_public(s), "Untitled");
}
