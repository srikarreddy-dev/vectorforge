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

#[derive(Debug, PartialEq)]
pub struct RecallReport {
    pub queries: usize,
    pub mean_recall: f64,
    pub worst_recall: f64,
    pub passed: bool,
}

/// Compare equivalent ordered query sets, gating on the worst query.
pub fn evaluate_batch(
    exact: &[Vec<String>],
    retrieved: &[Vec<String>],
    k: usize,
    minimum_recall: f64,
) -> Result<RecallReport, &'static str> {
    if exact.is_empty() || exact.len() != retrieved.len() || exact.len() > 10000
        || !minimum_recall.is_finite() || !(0.0..=1.0).contains(&minimum_recall)
    {
        return Err("invalid batch evaluation");
    }
    let mut total = 0.0;
    let mut worst: f64 = 1.0;
    for (truth, candidate) in exact.iter().zip(retrieved) {
        let score = recall_at_k(truth, candidate, k)?;
        total += score;
        worst = worst.min(score);
    }
    Ok(RecallReport {
        queries: exact.len(),
        mean_recall: total / exact.len() as f64,
        worst_recall: worst,
        passed: worst >= minimum_recall,
    })
}

#[derive(Debug, PartialEq)]
pub struct EvaluationProfile {
    pub schema_version: u32,
    pub revision: u32,
    pub k: usize,
    pub minimum_recall: f64,
}

impl EvaluationProfile {
    pub fn evaluate(&self, exact: &[Vec<String>], retrieved: &[Vec<String>])
        -> Result<RecallReport, &'static str>
    {
        if self.schema_version != 1 || self.revision == 0 {
            return Err("invalid profile version");
        }
        evaluate_batch(exact, retrieved, self.k, self.minimum_recall)
    }
}

/// Versioned binary input evidence for external SHA-256 hashing.
/// Ordered queries and rankings are significant; no crypto dependency is required.
pub fn benchmark_evidence(
    profile: &EvaluationProfile,
    exact: &[Vec<String>],
    retrieved: &[Vec<String>],
) -> Result<Vec<u8>, &'static str> {
    let report = profile.evaluate(exact, retrieved)?;
    const MAX: usize = 4 * 1024 * 1024;
    fn push(out: &mut Vec<u8>, bytes: &[u8]) -> Result<(), &'static str> {
        if bytes.len() > MAX.saturating_sub(out.len()).saturating_sub(4) || out.len() > MAX - 4 {
            return Err("evidence size limit");
        }
        out.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
        out.extend_from_slice(bytes);
        Ok(())
    }
    let mut out = b"vectorforge-benchmark-v1\0".to_vec();
    push(&mut out, &profile.revision.to_be_bytes())?;
    push(&mut out, &(profile.k as u64).to_be_bytes())?;
    push(&mut out, &profile.minimum_recall.to_bits().to_be_bytes())?;
    push(&mut out, &(exact.len() as u64).to_be_bytes())?;
    for (truth, candidate) in exact.iter().zip(retrieved) {
        for rows in [truth, candidate] {
            push(&mut out, &(rows.len() as u64).to_be_bytes())?;
            for id in rows {
                push(&mut out, id.as_bytes())?;
            }
        }
    }
    push(&mut out, &report.mean_recall.to_bits().to_be_bytes())?;
    push(&mut out, &report.worst_recall.to_bits().to_be_bytes())?;
    push(&mut out, &[u8::from(report.passed)])?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn batch_rejects_hidden_regression() {
        let exact = vec![vec!["a".into()], vec!["b".into()]];
        let retrieved = vec![vec!["a".into()], vec!["other".into()]];
        let report = evaluate_batch(&exact, &retrieved, 1, 0.5).unwrap();
        assert_eq!(report.mean_recall, 0.5);
        assert_eq!(report.worst_recall, 0.0);
        assert!(!report.passed);
        assert!(evaluate_batch(&exact, &exact, 1, 1.0).unwrap().passed);
        assert!(evaluate_batch(&exact, &[], 1, 0.5).is_err());
        assert!(evaluate_batch(&exact, &exact, 1, f64::NAN).is_err());
    }
    #[test]
    fn benchmark_evidence_binds_inputs() {
        let profile = EvaluationProfile {
            schema_version: 1, revision: 2, k: 1, minimum_recall: 1.0,
        };
        let exact = vec![vec!["a".into()]];
        let first = benchmark_evidence(&profile, &exact, &exact).unwrap();
        assert_eq!(first, benchmark_evidence(&profile, &exact, &exact).unwrap());
        let changed = vec![vec!["b".into()]];
        assert_ne!(first, benchmark_evidence(&profile, &changed, &changed).unwrap());
        let oversized = vec![vec!["x".repeat(4 * 1024 * 1024)]];
        assert!(benchmark_evidence(&profile, &oversized, &oversized).is_err());
    }

    #[test]
    fn reviewed_profile() {
        let exact = vec![vec!["a".into()]];
        let empty = vec![vec![]];
        let mut profile = EvaluationProfile {
            schema_version: 1, revision: 2, k: 1, minimum_recall: 1.0,
        };
        assert!(profile.evaluate(&exact, &exact).unwrap().passed);
        assert!(!profile.evaluate(&exact, &empty).unwrap().passed);
        profile.schema_version = 2;
        assert!(profile.evaluate(&exact, &exact).is_err());
    }

    #[test]
    fn partial_and_empty() {
        let truth = vec!["a".into(), "b".into()];
        assert_eq!(recall_at_k(&truth, &["a".into()], 2), Ok(0.5));
        assert_eq!(recall_at_k(&truth, &truth, 5), Ok(1.0));
        assert!(recall_at_k(&[], &truth, 2).is_err());
        assert!(recall_at_k(&truth, &["a".into(), "a".into()], 2).is_err());
    }
}
