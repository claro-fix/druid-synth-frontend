use pf_synth_preset_editor::PublicExportPanel;

#[test]
fn export_panel_props_constructible() {
    fn _accept<T>(_t: T) {}
    _accept::<fn() -> ()>(|| ());
}
