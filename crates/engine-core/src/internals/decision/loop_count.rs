//! Nonnegative decimal declarations; machine integer bounds are not rules limits.
use std::cmp::Ordering;

pub(in crate::internals) fn canonical(text: &str) -> Option<String> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let trimmed = text.trim_start_matches('0');
    Some(if trimmed.is_empty() { "0" } else { trimmed }.to_owned())
}

pub(in crate::internals) fn compare(left: &str, right: &str) -> Ordering {
    left.len().cmp(&right.len()).then_with(|| left.cmp(right))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declarations_keep_arbitrary_precision_and_reject_nonintegers() {
        for input in ["", "-1", "+1", "1.0", "1e3", " 1", "１", "NaN"] {
            assert_eq!(canonical(input), None);
        }
        assert_eq!(canonical("000"), Some("0".into()));
        assert_eq!(canonical("00023"), Some("23".into()));
        let large = "9".repeat(500);
        assert_eq!(canonical(&large), Some(large.clone()));
        assert_eq!(compare(&large, "2147483647"), Ordering::Greater);
        assert_eq!(compare("9", "10"), Ordering::Less);
        assert_eq!(compare("100", "101"), Ordering::Less);
    }
}
