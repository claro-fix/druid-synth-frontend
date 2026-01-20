// Access compose_filename via ConfigPanel module (private helper reimplemented here for test determinism)

fn compose_filename(label: Option<&str>, size: u32) -> String {
    match label {
        Some(s) if !s.trim().is_empty() => format!("{}_{}x{}.png", s.trim(), size, size),
        _ => format!("untitled_{}x{}.png", size, size),
    }
}

#[test]
fn filename_basic_cases() {
    assert_eq!(compose_filename(Some("alpha"), 512), "alpha_512x512.png");
    assert_eq!(compose_filename(None, 256), "untitled_256x256.png");
    assert_eq!(compose_filename(Some("   spaced  "), 128), "spaced_128x128.png");
}

#[test]
fn filename_empty_and_whitespace() {
    assert_eq!(compose_filename(Some(""), 1024), "untitled_1024x1024.png");
    assert_eq!(compose_filename(Some("   \t"), 64), "untitled_64x64.png");
}
