//! Virtualization helpers for large activation grids (Task 17).
//!
//! Pure window calculation functions so we can unit test without DOM.
//! Strategy: treat grid as rows * columns. We derive the row window from
//! scroll position, viewport height, estimated row height, and an overscan
//! value to reduce pop-in during fast scroll.

/// Threshold after which virtualization activates.
pub const VIRTUALIZE_THRESHOLD: usize = 800;
/// Estimated row height (px). Keep in sync with CSS cell layout; adjust after profiling.
pub const EST_ROW_HEIGHT_PX: f64 = 150.0;
/// Overscan rows above/below the viewport.
pub const OVERSCAN_ROWS: usize = 2;

/// Compute total rows given item count and columns.
pub fn total_rows(len: usize, columns: usize) -> usize {
    if columns == 0 {
        0
    } else {
        (len + columns - 1) / columns
    }
}

/// Compute (start_row, end_row) inclusive-exclusive given scroll offset and viewport.
/// Ensures bounds within [0, total_rows]. Applies overscan.
pub fn compute_row_window(
    visible_len: usize,
    columns: usize,
    scroll_top_px: f64,
    viewport_height_px: f64,
    row_height_px: f64,
    overscan_rows: usize,
) -> (usize, usize) {
    if columns == 0 || visible_len == 0 {
        return (0, 0);
    }
    let total_rows = (visible_len + columns - 1) / columns;
    let first_row = (scroll_top_px / row_height_px).floor() as isize - overscan_rows as isize;
    let last_row = ((scroll_top_px + viewport_height_px) / row_height_px).ceil() as isize + overscan_rows as isize;
    let start = first_row.max(0) as usize;
    let mut end = last_row.max(0) as usize;
    if end > total_rows {
        end = total_rows;
    }
    (start, end)
}

/// Page stride = number of rows that approximately fill a viewport.
pub fn page_stride(viewport_height_px: f64, row_height_px: f64) -> usize {
    if viewport_height_px <= 0.0 || row_height_px <= 0.0 {
        return 1;
    }
    let rows = (viewport_height_px / row_height_px).floor() as usize;
    rows.max(1)
}

/// Produce the subset of visible indices that fall within the row window.
/// Preserves ordering. Rows are based on position within `visible_indices`.
pub fn window_indices(visible_indices: &[usize], columns: usize, start_row: usize, end_row: usize) -> Vec<usize> {
    if columns == 0 {
        return Vec::new();
    }
    let start = start_row * columns;
    let end = (end_row * columns).min(visible_indices.len());
    if start >= end || start >= visible_indices.len() {
        return Vec::new();
    }
    visible_indices[start..end].to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_window_basic_bounds() {
        let (s, e) = compute_row_window(1200, 6, 0.0, 600.0, 150.0, 2);
        assert!(s == 0);
        assert!(e > 0);
        // expect roughly (600/150)=4 viewport rows plus overscan => ~8 rows.
        assert!(e <= ((1200 + 5) / 6));
    }

    #[test]
    fn window_indices_slicing() {
        let vis: Vec<usize> = (0..100).collect();
        let (s, e) = compute_row_window(vis.len(), 10, 300.0, 500.0, 100.0, 1); // rows ~3..9 overscan
        let win = window_indices(&vis, 10, s, e);
        assert!(!win.is_empty());
        // start index should be start_row*columns
        assert_eq!(win.first().copied(), Some(s * 10));
        // end <= e*columns
        assert!(*win.last().unwrap() < e * 10);
    }

    #[test]
    fn empty_when_out_of_bounds() {
        let vis: Vec<usize> = (0..30).collect();
        let win = window_indices(&vis, 6, 10, 11); // start beyond total rows (~5)
        assert!(win.is_empty());
    }

    #[test]
    fn page_stride_minimum_one() {
        assert_eq!(page_stride(0.0, 150.0), 1);
        assert_eq!(page_stride(300.0, 150.0), 2);
    }

    #[test]
    fn total_rows_basic() {
        assert_eq!(total_rows(0, 6), 0);
        assert_eq!(total_rows(1, 6), 1);
        assert_eq!(total_rows(17, 6), 3); // 6+6+5
    }
}
