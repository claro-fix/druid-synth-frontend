use pf_synth_preset_editor::persistence::RenderTriggerPolicy as P;

#[test]
fn policy_code_roundtrip() {
    for (p, code) in [
        (P::AutoOnChange, "auto"),
        (P::AutoDebounced, "debounced"),
        (P::AutoImmediate, "auto_immediate"),
        (P::Manual, "manual"),
    ] {
        assert_eq!(p.code(), code);
        assert_eq!(P::from_code(code), p);
    }
}

#[test]
fn unknown_defaults_to_debounced() {
    let p = P::from_code("bogus");
    assert_eq!(p, P::AutoDebounced);
}
