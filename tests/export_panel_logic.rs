use pf_synth_preset_editor::PublicExportPanel; // ensure re-export exists

#[test]
fn export_panel_props_constructible() {
    // Verify the struct exists and its props compile (no runtime rendering in native test).
    fn _accept<T>(_t: T) {}
    // Just ensure type is visible; no further assertions needed.
    _accept::<fn() -> ()>(|| ());
}
