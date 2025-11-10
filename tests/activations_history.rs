// Integration-ish unit tests for activations batch/history helpers.
// Import via crate root re-exports (components module kept private).
use pf_synth_preset_editor::{apply_batch_values, BatchOp};

#[test]
fn single_batch_is_single_refresh_semantics_doc() {
    // This test documents the expectation that we coalesce UI triggers and only emit once.
    // Here we only validate the pure helper part; the wasm test will assert orchestrator metrics.
    let mut vals = vec![0.0; 10];
    let idx = vec![2, 3, 4, 5];
    let prev = apply_batch_values(&mut vals, &idx, BatchOp::Activate);
    assert_eq!(prev, vec![0.0, 0.0, 0.0, 0.0]);
    assert!(idx.iter().all(|&i| vals[i] == 1.0));
}
