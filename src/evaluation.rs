//! Offline macro recall over explicit exact-search ground truth.
use std::collections::HashSet;

pub fn recall_at_k(exact: &[String], retrieved: &[String], k: usize) -> Result<f64, &'static str> {
    if k == 0 || k > 10000 || exact.len() > 10000 || retrieved.len() > 10000 {
        return Err("invalid evaluation size");
    }
    let truth: HashSet<_> = exact.iter().take(k).collect();
    let got: HashSet<_> = retrieved.iter().take(k).collect();
    if truth.len() != exact.len().min(k) || got.len() != retrieved.len().min(k) {
        return Err("duplicate ranked IDs");
    }
    if truth.is_empty() {
        return Err("empty ground truth");
    }
    Ok(truth.intersection(&got).count() as f64 / truth.len() as f64)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partial_and_empty() {
        let truth = vec!["a".into(), "b".into()];
        assert_eq!(recall_at_k(&truth, &["a".into()], 2), Ok(0.5));
        assert_eq!(recall_at_k(&truth, &truth, 5), Ok(1.0));
        assert!(recall_at_k(&[], &truth, 2).is_err());
        assert!(recall_at_k(&truth, &["a".into(), "a".into()], 2).is_err());
    }
}
