//! Exact cosine-similarity reference implementation; no approximate index yet.
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
pub enum Error { Dimension, NonFinite, ZeroNorm, EmptyId }

pub struct Index { dimension: usize, rows: BTreeMap<String, Vec<f64>> }
impl Index {
    pub fn new(dimension: usize) -> Result<Self, Error> {
        if dimension == 0 || dimension > 65536 { return Err(Error::Dimension); }
        Ok(Self { dimension, rows: BTreeMap::new() })
    }
    fn normalize(&self, vector: &[f32]) -> Result<Vec<f64>, Error> {
        if vector.len() != self.dimension { return Err(Error::Dimension); }
        if vector.iter().any(|x| !x.is_finite()) { return Err(Error::NonFinite); }
        let norm = vector.iter().map(|&x| f64::from(x).powi(2)).sum::<f64>().sqrt();
        if norm == 0.0 { return Err(Error::ZeroNorm); }
        Ok(vector.iter().map(|&x| f64::from(x) / norm).collect())
    }
    pub fn upsert(&mut self, id: String, vector: &[f32]) -> Result<(), Error> {
        if id.is_empty() { return Err(Error::EmptyId); }
        let normalized = self.normalize(vector)?;
        self.rows.insert(id, normalized); Ok(())
    }
    pub fn remove(&mut self, id: &str) -> bool { self.rows.remove(id).is_some() }
    pub fn len(&self) -> usize { self.rows.len() }
    pub fn is_empty(&self) -> bool { self.rows.is_empty() }
    pub fn search(&self, query: &[f32], k: usize) -> Result<Vec<(String, f64)>, Error> {
        let q = self.normalize(query)?;
        let mut matches: Vec<_> = self.rows.iter().map(|(id, v)| {
            let score = v.iter().zip(&q).map(|(a,b)| a*b).sum::<f64>();
            (id.clone(), score.clamp(-1.0, 1.0))
        }).collect();
        matches.sort_by(|a,b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        matches.truncate(k); Ok(matches)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranked_and_stable() {
        let mut i = Index::new(2).unwrap();
        for (id,v) in [("z", [1.,0.]), ("a", [2.,0.]), ("b",[0.,1.]), ("c",[-1.,0.])] {
            i.upsert(id.into(), &v).unwrap();
        }
        let ids: Vec<_> = i.search(&[1.,0.], 3).unwrap().into_iter().map(|r| r.0).collect();
        assert_eq!(ids, vec!["a", "z", "b"]);
        assert!(i.remove("z")); assert_eq!(i.len(),3);
        i.upsert("a".into(), &[0.,1.]).unwrap(); assert_eq!(i.len(),3);
    }
    #[test]
    fn validation_and_empty() {
        let mut i = Index::new(2).unwrap();
        assert_eq!(i.upsert("x".into(), &[0.,0.]), Err(Error::ZeroNorm));
        assert_eq!(i.search(&[f32::NAN,1.], 1), Err(Error::NonFinite));
        assert_eq!(i.search(&[1.], 1), Err(Error::Dimension));
        assert!(i.search(&[1.,0.], 10).unwrap().is_empty());
    }
}
