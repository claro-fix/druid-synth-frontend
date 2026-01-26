//! Dynamic class management utility for PF Synth UI components.

/// Builds a space-separated class string from a list of optional class names.
pub fn classnames(classes: &[Option<&str>]) -> String {
    classes.iter().filter_map(|c| *c).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_classnames_multiple() {
        let result = classnames(&[Some("foo"), None, Some("bar")]);
        assert_eq!(result, "foo bar");
    }
    #[test]
    fn test_classnames_empty() {
        let result = classnames(&[]);
        assert_eq!(result, "");
    }
    #[test]
    fn test_classnames_all_none() {
        let result = classnames(&[None, None]);
        assert_eq!(result, "");
    }
    #[test]
    fn test_classnames_single() {
        let result = classnames(&[Some("baz")]);
        assert_eq!(result, "baz");
    }
    #[test]
    fn test_classnames_duplicates() {
        let result = classnames(&[Some("foo"), Some("foo"), Some("bar")]);
        assert_eq!(result, "foo foo bar");
    }
}
