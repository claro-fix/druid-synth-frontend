//! Granularity utilities for Evol/Yarn sliders (Task 61).
//! Provides enum representation of preset/custom unit counts and snapping helpers.

use serde::{Serialize, Deserialize};

pub const GRANULARITY_PRESETS: &[usize] = &[2, 3, 5, 6, 7, 11, 15, 35, 77, 10000];
pub const GRANULARITY_MAX_CUSTOM: usize = 10000; // soft clamp for performance (supports four decimal places)

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GranularityUnits {
    Preset(usize),
    Custom(usize),
}
impl GranularityUnits {
    pub fn to_value(&self) -> usize {
        match self {
            Self::Preset(n) | Self::Custom(n) => *n,
        }
    }
    pub fn from_raw(n: usize, custom: bool) -> Self {
        if custom {
            GranularityUnits::Custom(n)
        } else {
            GranularityUnits::Preset(n)
        }
    }
    pub fn clamp(self) -> Self {
        match self {
            GranularityUnits::Preset(n) => GranularityUnits::Preset(n.min(GRANULARITY_MAX_CUSTOM)),
            GranularityUnits::Custom(n) => GranularityUnits::Custom(n.min(GRANULARITY_MAX_CUSTOM)),
        }
    }
}

/// Compute breakpoints { i / N | i = 0..N } for slider snapping. N >= 1.
pub fn compute_breakpoints(n: usize) -> Vec<f32> {
    let n = n.max(1); // ensure at least binary
    let inv = 1.0f32 / (n as f32);
    // Preallocate N+1
    let mut v = Vec::with_capacity(n + 1);
    for i in 0..=n {
        v.push((i as f32) * inv);
    }
    v
}

/// Snap value to nearest breakpoint; ties (exact midpoint) round up.
pub fn snap(value: f32, breakpoints: &[f32]) -> f32 {
    if breakpoints.is_empty() {
        return value;
    }
    if value <= breakpoints[0] {
        return breakpoints[0];
    }
    if value >= *breakpoints.last().unwrap() {
        return *breakpoints.last().unwrap();
    }
    // Use binary search for large sets to locate upper bound.
    if breakpoints.len() > 256 {
        // Find first breakpoint >= value
        let mut lo = 0usize;
        let mut hi = breakpoints.len() - 1;
        while lo < hi {
            let mid_idx = (lo + hi) / 2;
            if breakpoints[mid_idx] < value {
                lo = mid_idx + 1;
            } else {
                hi = mid_idx;
            }
        }
        // lo is first >= value; previous is lower neighbor
        let upper = breakpoints[lo];
        let lower = breakpoints[lo - 1];
        let mid = (lower + upper) * 0.5;
        return if value < mid { lower } else { upper };
    }
    // Small: linear scan
    for w in breakpoints.windows(2) {
        let a = w[0];
        let b = w[1];
        if value >= a && value <= b {
            let mid = (a + b) * 0.5;
            return if value < mid { a } else { b }; // ties (>= mid) go up
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakpoints_generation_len_and_bounds() {
        let bp = compute_breakpoints(12);
        assert_eq!(bp.len(), 13);
        assert!((bp[0] - 0.0).abs() < 1e-6);
        assert!((bp[12] - 1.0).abs() < 1e-6);
    }
    #[test]
    fn snap_exact_breakpoint_returns_same() {
        let bp = compute_breakpoints(12);
        assert_eq!(snap(bp[3], &bp), bp[3]);
    }
    #[test]
    fn snap_midpoint_rounds_up() {
        let bp = compute_breakpoints(4); // breakpoints: 0,0.25,0.5,0.75,1
        let mid = (bp[1] + bp[2]) * 0.5; // 0.375
        assert!((mid - 0.375).abs() < 1e-6);
        let snapped = snap(mid, &bp);
        assert!((snapped - bp[2]).abs() < 1e-6); // rounds up
    }
    #[test]
    fn clamp_large_custom() {
        let g = GranularityUnits::Custom(10_000).clamp();
        assert_eq!(g.to_value(), GRANULARITY_MAX_CUSTOM);
    }
}
