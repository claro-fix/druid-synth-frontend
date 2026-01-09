/// Small A11y helpers (keep deterministic)
pub fn label_snapshot_current(hash8: &str, id_opt: Option<u64>) -> String {
    match id_opt {
        Some(id) => format!("Current snapshot #{} {}", id, hash8),
        None => "Current (none)".into(),
    }
}

pub fn label_snapshot_previous(hash8: &str, id_opt: Option<u64>, with_action: bool) -> String {
    let base = match id_opt {
        Some(id) => format!("Previous snapshot #{} {}", id, hash8),
        None => "Previous (none)".into(),
    };
    if with_action {
        format!("{}  Restore to Easel", base)
    } else {
        base
    }
}

/// Generic snapshot label (non-current/non-previous) used in history lists.
/// Format: "Snapshot #<id> <hash8>"; id omitted if None.
pub fn label_snapshot_generic(hash8: &str, id_opt: Option<u64>) -> String {
    match id_opt {
        Some(id) => format!("Snapshot #{} {}", id, hash8),
        None => format!("Snapshot (none) {}", hash8),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn labels_are_deterministic() {
        assert_eq!(label_snapshot_current("abcdef12", Some(3)), "Current snapshot #3 abcdef12");
        assert_eq!(label_snapshot_current("abcd", None), "Current (none)");
        assert_eq!(label_snapshot_previous("01234567", Some(9), true), "Previous snapshot #9 01234567  Restore to Easel");
        assert_eq!(label_snapshot_generic("ff00aa11", Some(42)), "Snapshot #42 ff00aa11");
    }
}
