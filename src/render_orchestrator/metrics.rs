use super::core::OrchestratorMetrics;

pub fn average_latency(snapshot: &OrchestratorMetrics) -> Option<f32> {
    if snapshot.latency_window.is_empty() {
        return None;
    }
    let sum: u64 = snapshot.latency_window.iter().map(|v| *v as u64).sum();
    Some(sum as f32 / snapshot.latency_window.len() as f32)
}
