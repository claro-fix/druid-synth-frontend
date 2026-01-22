//! Unit tests for pure OrchestratorCore state machine (Task 07 acceptance).
use pf_synth_preset_editor::render_orchestrator::{OrchestratorCore, RenderTrigger};

fn advance(core: &mut OrchestratorCore, now: u64) -> bool {
    core.should_execute(now)
}

#[test]
fn debounce_coalesces_multiple_requests() {
    let mut core = OrchestratorCore::new(250);
    core.request(0, RenderTrigger::ViewChanged, "h1".into());
    core.request(50, RenderTrigger::ViewChanged, "h2".into());
    core.request(100, RenderTrigger::ViewChanged, "h3".into());
    assert_eq!(core.metrics.total_requests, 3);
    // Trailing deadline follows the last request (100 + 250)
    assert_eq!(advance(&mut core, 300), false);
    assert!(advance(&mut core, 350));
    let (req_id, hash, _) = core.mark_executing().unwrap();
    assert_eq!(req_id, 1);
    assert_eq!(hash, "h3"); // last hash wins
}

#[test]
fn trailing_debounce_waits_for_gap() {
    let mut core = OrchestratorCore::new(250);
    // Continuous requests every 100ms for >600ms should keep pushing the trailing deadline.
    for t in (0..700).step_by(100) {
        core.request(t, RenderTrigger::ViewChanged, format!("h{t}"));
    }
    // Not ready until debounce after the last request at t=600 (debounce 250 => ready at >=850)
    assert!(!advance(&mut core, 700));
    assert!(advance(&mut core, 851));
    let (req_id, hash, _) = core.mark_executing().unwrap();
    assert_eq!(req_id, 1);
    assert_eq!(hash, "h600");
}

#[test]
fn hash_skip_when_idle_and_same_hash() {
    let mut core = OrchestratorCore::new(100);
    core.request(0, RenderTrigger::SettingsChanged, "same".into());
    assert!(advance(&mut core, 101));
    let (req_id, hash, _) = core.mark_executing().unwrap();
    core.complete(req_id, hash.clone(), Some(5));
    // Second identical request idle should increment skipped_hash_match
    core.request(200, RenderTrigger::SettingsChanged, hash.clone());
    assert_eq!(core.metrics.skipped_hash_match, 1);
    // No pending hash after skip
    assert!(core.pending_hash.is_none());
}

#[test]
fn stale_completion_increments_metric() {
    let mut core = OrchestratorCore::new(50);
    core.request(0, RenderTrigger::ViewChanged, "h1".into());
    assert!(advance(&mut core, 51));
    let (req_id, hash, _) = core.mark_executing().unwrap();
    // Simulate that a newer request supersedes before completion
    core.request(60, RenderTrigger::ViewChanged, "h2".into());
    // Completion of stale req_id uses old hash
    core.complete(req_id, hash.clone(), Some(10));
    assert_eq!(core.metrics.dropped_stale, 1);
    // New pending should still execute
    assert!(advance(&mut core, 120));
    let (req_id2, hash2, _) = core.mark_executing().unwrap();
    core.complete(req_id2, hash2.clone(), Some(8));
    assert_eq!(core.metrics.executed, 2);
}

#[test]
fn metrics_invariants_with_latency() {
    let mut core = OrchestratorCore::new(50);
    core.request(0, RenderTrigger::SettingsChanged, "h1".into());
    assert!(advance(&mut core, 51));
    let (id1, h1, _) = core.mark_executing().unwrap();
    core.complete(id1, h1, Some(7));
    // Idle identical skip
    core.request(100, RenderTrigger::SettingsChanged, core.last_render_hash.clone().unwrap());
    assert_eq!(core.metrics.skipped_hash_match, 1);
    // Another distinct render
    core.request(120, RenderTrigger::SettingsChanged, "h2".into());
    assert!(advance(&mut core, 171));
    let (id2, h2, _) = core.mark_executing().unwrap();
    core.complete(id2, h2, Some(9));
    assert_eq!(core.metrics.executed, 2);
    assert!(core.metrics.last_latency_ms.is_some());
    assert_eq!(core.metrics.total_requests, 3);
}
