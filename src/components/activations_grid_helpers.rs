//! Pure helpers for ActivationsGrid: page/window math, selection overlap, and CSS class assembly.
//! These are extracted to reduce monolith complexity and enable unit testing.

/// Return a 1-D page slice over the visible indices.
/// - `visible`: full list of visible cell indices (in order)
/// - `page`: 0-based page index
/// - `size`: max number of items per page
/// Returns a subslice within `visible` bounded to its length.
pub fn page_slice<'a>(visible: &'a [usize], page: usize, size: usize) -> &'a [usize] {
    if size == 0 || visible.is_empty() {
        return &visible[0..0];
    }
    let start = page.saturating_mul(size).min(visible.len());
    let end = (start + size).min(visible.len());
    &visible[start..end]
}

/// Count how many selected indices fall within the provided slice.
pub fn derive_selection_on_page(selection: &[usize], slice: &[usize]) -> usize {
    if selection.is_empty() || slice.is_empty() {
        return 0;
    }
    // Both are sorted in practice; if not guaranteed, we can still use a set-less two-pointer scan.
    let mut count = 0;
    let mut i = 0usize;
    let mut j = 0usize;
    while i < selection.len() && j < slice.len() {
        match selection[i].cmp(&slice[j]) {
            core::cmp::Ordering::Less => i += 1,
            core::cmp::Ordering::Greater => j += 1,
            core::cmp::Ordering::Equal => {
                count += 1;
                i += 1;
                j += 1;
            }
        }
    }
    count
}

/// Build the CSS class string for a cell given its base visual-state class and flags.
/// `base_state_class` should be one of: "cell--active" (nonzero), "cell--inactive"/"cell--zero" (zero value), "cell--muted".
/// Returns a space-separated class string including the base "cell" class.
pub fn build_card_classes(base_state_class: &str, selected: bool, focused: bool) -> String {
    let mut classes = Vec::with_capacity(4);
    classes.push("cell".to_string());
    classes.push(base_state_class.to_string());
    if selected {
        classes.push("cell--selected".to_string());
    }
    if focused {
        classes.push("cell--focused".to_string());
    }
    classes.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_slice_basic() {
        let v = (0..25).collect::<Vec<_>>();
        assert_eq!(page_slice(&v, 0, 10), &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert_eq!(page_slice(&v, 1, 10), &[10, 11, 12, 13, 14, 15, 16, 17, 18, 19]);
        assert_eq!(page_slice(&v, 2, 10), &[20, 21, 22, 23, 24]);
        assert_eq!(page_slice(&v, 3, 10), &[] as &[usize]); // beyond end
        assert_eq!(page_slice(&[], 0, 10), &[] as &[usize]);
        assert_eq!(page_slice(&v, 0, 0), &[] as &[usize]);
    }

    #[test]
    fn selection_overlap() {
        let selection = vec![1, 3, 5, 7, 9];
        let slice = vec![0, 1, 2, 3, 4];
        assert_eq!(derive_selection_on_page(&selection, &slice), 2);
        let slice2 = vec![6, 7, 8, 9];
        assert_eq!(derive_selection_on_page(&selection, &slice2), 2);
        let slice3 = vec![10, 11];
        assert_eq!(derive_selection_on_page(&selection, &slice3), 0);
    }

    #[test]
    fn classes_builder() {
        assert_eq!(build_card_classes("cell--active", false, false), "cell cell--active");
        assert_eq!(build_card_classes("cell--inactive", true, false), "cell cell--inactive cell--selected");
        assert_eq!(build_card_classes("cell--muted", true, true), "cell cell--muted cell--selected cell--focused");
    }
}
