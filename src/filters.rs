//! Filters and visibility computation for Activations Grid.
//! Pure helpers used by UI layer to derive visible indices and adjust selection deterministically.

#[derive(Debug, Clone, PartialEq, Default)]
pub struct FilterState {
    pub value_min: Option<f32>,
    pub value_max: Option<f32>,
    pub prime_min: Option<u32>,
    pub prime_max: Option<u32>,
}

/// Compute ascending visible indices for given values and prime IDs under filters.
/// Rules:
/// - Bounds are inclusive when present.
/// - If min > max for a dimension, that dimension is treated as "no filter".
/// - Fast path: when all filters are None, returns 0..N.
pub fn compute_visible_indices(values: &[f32], primes: &[u32], f: &FilterState) -> Vec<usize> {
    let n = values.len();
    debug_assert_eq!(n, primes.len(), "values and primes length mismatch");

    // Normalize bounds: if invalid (min > max), drop that filter.
    let val_bounds = match (f.value_min, f.value_max) {
        (Some(min), Some(max)) if min <= max => Some((min, max)),
        (Some(min), None) => Some((min, f32::INFINITY)),
        (None, Some(max)) => Some((f32::NEG_INFINITY, max)),
        _ => None,
    };
    let prime_bounds = match (f.prime_min, f.prime_max) {
        (Some(min), Some(max)) if min <= max => Some((min, max)),
        (Some(min), None) => Some((min, u32::MAX)),
        (None, Some(max)) => Some((0u32, max)),
        _ => None,
    };

    if val_bounds.is_none() && prime_bounds.is_none() {
        return (0..n).collect();
    }

    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let v = values[i];
        let p = primes[i];
        if let Some((min, max)) = val_bounds {
            if !(v >= min && v <= max) {
                continue;
            }
        }
        if let Some((minp, maxp)) = prime_bounds {
            if !(p >= minp && p <= maxp) {
                continue;
            }
        }
        out.push(i);
    }
    out
}

/// Shrink selection to visible indices.
/// Both inputs are treated as sets; output preserves ascending order matching `visible`.
pub fn shrink_selection(selection: &mut Vec<usize>, visible: &[usize]) {
    if selection.is_empty() || visible.is_empty() {
        selection.clear();
        return;
    }
    selection.sort_unstable();
    let mut i = 0usize;
    let mut j = 0usize;
    let mut out: Vec<usize> = Vec::with_capacity(selection.len());
    while i < selection.len() && j < visible.len() {
        let a = selection[i];
        let b = visible[j];
        match a.cmp(&b) {
            std::cmp::Ordering::Equal => {
                out.push(a);
                i += 1;
                j += 1;
            }
            std::cmp::Ordering::Less => {
                i += 1; // advance selection
            }
            std::cmp::Ordering::Greater => {
                j += 1; // advance visible
            }
        }
    }
    *selection = out;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_filters_returns_all() {
        let vals = vec![0.0, 0.5, 1.0];
        let primes = vec![2, 3, 5];
        let f = FilterState::default();
        let idx = compute_visible_indices(&vals, &primes, &f);
        assert_eq!(idx, vec![0, 1, 2]);
    }

    #[test]
    fn value_min_only() {
        let vals = vec![0.0, 0.5, 1.0];
        let primes = vec![2, 3, 5];
        let f = FilterState { value_min: Some(0.5), ..Default::default() };
        let idx = compute_visible_indices(&vals, &primes, &f);
        assert_eq!(idx, vec![1, 2]);
    }

    #[test]
    fn invalid_value_bounds_treated_as_none() {
        let vals = vec![0.0, 0.5, 1.0];
        let primes = vec![2, 3, 5];
        let f = FilterState { value_min: Some(1.0), value_max: Some(0.5), ..Default::default() };
        let idx = compute_visible_indices(&vals, &primes, &f);
        assert_eq!(idx, vec![0, 1, 2]);
    }

    #[test]
    fn prime_bounds_only() {
        let vals = vec![0.0, 0.5, 1.0, 0.2];
        let primes = vec![2, 3, 5, 11];
        let f = FilterState { prime_min: Some(3), prime_max: Some(5), ..Default::default() };
        let idx = compute_visible_indices(&vals, &primes, &f);
        assert_eq!(idx, vec![1, 2]);
    }

    #[test]
    fn combined_bounds() {
        // Index 1 passes both value and prime filters; index 3 fails prime filter (11 > prime_max=5)
        let vals = vec![0.0, 0.5, 1.0, 0.2];
        let primes = vec![2, 3, 5, 11];
        let f = FilterState { value_min: Some(0.2), value_max: Some(0.8), prime_min: Some(2), prime_max: Some(5) };
        let idx = compute_visible_indices(&vals, &primes, &f);
        assert_eq!(idx, vec![1]);
    }

    #[test]
    fn shrink_selection_basic() {
        let mut sel = vec![4, 2, 0];
        let visible = vec![1, 2, 3, 4];
        shrink_selection(&mut sel, &visible);
        assert_eq!(sel, vec![2, 4]);
    }
}
