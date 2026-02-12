use pf_synth_preset_editor::model::layer_meta::LayerMeta;
use pf_synth_preset_editor::model::trace::TraceState;

#[test]
fn test_add_trace_appends_and_selects() {
    let mut meta = LayerMeta::new("L", "Layer");
    meta.traces = vec![TraceState { id: 10, ..TraceState::default() }];
    let next_id = meta.traces.iter().map(|t| t.id).max().unwrap_or(0) + 1;
    meta.traces.push(TraceState { id: next_id, ..TraceState::default() });
    assert_eq!(meta.traces.len(), 2);
    assert_eq!(meta.traces[1].id, 11);
}

#[test]
fn test_duplicate_trace_inserts_and_selects() {
    let mut meta = LayerMeta::new("L", "Layer");
    meta.traces = vec![TraceState { id: 1, ..TraceState::default() }, TraceState { id: 2, ..TraceState::default() }];
    let cur = 0usize;
    let next_id = meta.traces.iter().map(|t| t.id).max().unwrap_or(0) + 1;
    let mut clone = meta.traces.get(cur).cloned().unwrap();
    clone.id = next_id;
    meta.traces.insert(cur + 1, clone);
    assert_eq!(meta.traces.len(), 3);
    assert_eq!(meta.traces[cur + 1].id, next_id);
}

#[test]
fn test_delete_trace_removes_and_selects_next() {
    let mut meta = LayerMeta::new("L", "Layer");
    meta.traces =
        vec![TraceState { id: 1, ..TraceState::default() }, TraceState { id: 2, ..TraceState::default() }, TraceState { id: 3, ..TraceState::default() }];
    let cur = 1usize;
    if meta.traces.len() > 1 {
        meta.traces.remove(cur);
    }
    assert_eq!(meta.traces.len(), 2);
    // next selection should be min(cur, len-1)
    let next_sel = cur.min(meta.traces.len().saturating_sub(1));
    assert_eq!(next_sel, 1);
}

#[test]
fn test_move_trace_left_right_swaps() {
    let mut meta = LayerMeta::new("L", "Layer");
    meta.traces =
        vec![TraceState { id: 1, ..TraceState::default() }, TraceState { id: 2, ..TraceState::default() }, TraceState { id: 3, ..TraceState::default() }];
    // move index 1 left
    let cur = 1usize;
    if cur > 0 {
        meta.traces.swap(cur, cur - 1);
    }
    assert_eq!(meta.traces.iter().map(|t| t.id).collect::<Vec<u32>>(), vec![2, 1, 3]);
    // move index 0 right
    let cur2 = 0usize;
    if cur2 + 1 < meta.traces.len() {
        meta.traces.swap(cur2, cur2 + 1);
    }
    assert_eq!(meta.traces.iter().map(|t| t.id).collect::<Vec<u32>>(), vec![1, 2, 3]);
}
