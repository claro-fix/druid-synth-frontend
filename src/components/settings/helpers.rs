//! Helpers for settings parsing/formatting kept decoupled for unit testing.

// Public default snaps used across UI and view config glue.
pub const DEFAULT_ZOOM_SNAPS: &[f32] = &[0.5, 1.0, 2.0, 3.0];

/// Parse a user-entered comma/space separated list of zoom snaps into a canonical Vec<f32>.
/// Rules:
/// - tolerate commas and whitespace as separators
/// - parse f32 entries; drop non-parsable, non-finite, and non-positive
/// - clamp each value to [0.25, 6.0]
/// - sort ascending and dedup within epsilon 1e-6
/// - if empty after normalization, fall back to DEFAULT_ZOOM_SNAPS
pub fn parse_zoom_snaps_str(input: &str) -> Vec<f32> {
    let mut v: Vec<f32> = input
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter_map(|s| s.trim().parse::<f32>().ok())
        .map(|x| if x.is_finite() { x } else { 0.0 })
        .map(|x| x.max(0.0))
        .filter(|x| *x > 0.0)
        .map(|x| x.clamp(0.25, 6.0))
        .collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    if v.is_empty() {
        DEFAULT_ZOOM_SNAPS.to_vec()
    } else {
        v
    }
}

/// Canonical formatting for zoom snaps to a string: values clamped to [0.25, 6.0],
/// using one decimal for multiples of 0.5 and two decimals otherwise; joined by ", ".
pub fn format_zoom_snaps(v: &[f32]) -> String {
    let mut out: Vec<String> = Vec::with_capacity(v.len());
    for &x in v {
        let x = x.clamp(0.25, 6.0);
        // multiples of 0.5 keep one decimal place
        let s = if ((x * 2.0).round() - x * 2.0).abs() < 1e-6 {
            format!("{:.1}", x)
        } else {
            format!("{:.2}", x)
        };
        out.push(s);
    }
    out.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_tolerant_and_canonicalizes() {
        let s = " 1 , 0.5, 2.0, 2.0000001, -3, NaN, inf, 7 ";
        let v = parse_zoom_snaps_str(s);
        // -3 dropped; NaN/inf dropped; 7 clamped to 6.0; near-duplicate deduped
        assert_eq!(v, vec![0.5, 1.0, 2.0, 6.0]);
    }

    #[test]
    fn empty_falls_back_to_default() {
        let v = parse_zoom_snaps_str(" , ,   ");
        assert_eq!(v, DEFAULT_ZOOM_SNAPS);
    }

    #[test]
    fn format_canonical_rules() {
        let s = format_zoom_snaps(&[0.5, 1.0, 1.25, 2.3333, 10.0]);
        // 10.0 clamped to 6.0 and shown with one decimal (multiple of 0.5? no -> two decimals),
        // but 6.0 is multiple of 0.5 so one decimal.
        assert_eq!(s, "0.5, 1.0, 1.25, 2.33, 6.0");
    }
}
