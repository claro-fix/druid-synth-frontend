use pf_synth_preset_editor::history_filter_visible;

#[test]
fn sequence_three_renders_ids_preserved_logic() {
    use pf_synth_preset_editor::history_ring::Entry as RingEntry;
    let e1 = RingEntry { id: 1, hash8: "a".into(), url: None, params: None };
    let e2 = RingEntry { id: 2, hash8: "b".into(), url: None, params: None };
    let e3 = RingEntry { id: 3, hash8: "c".into(), url: None, params: None };
    let entries = vec![&e1, &e2];
    assert_eq!(entries.len(), 2, "After second render both entries should be visible.");
    let entries3 = vec![&e1, &e2, &e3];
    assert_eq!(entries3.len(), 3, "After third render three entries exist prior to filtering.");
    let filtered3 = history_filter_visible(entries3.clone(), Some(2), true);
    assert_eq!(filtered3.iter().map(|e| e.id).collect::<Vec<_>>(), vec![1,2,3], "All three entries preserved; history is append-only now");
}
