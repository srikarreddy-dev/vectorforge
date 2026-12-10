//! Static hierarchical navigable graph experiment, not incremental HNSW.
//! Each layer has exact nearest-neighbor edges plus a ring for reachability.
use crate::{Error, Index};
use std::collections::{BTreeSet, BinaryHeap};
use std::cmp::Ordering;

#[derive(Clone, Copy)]
struct Candidate(usize, f64);
impl PartialEq for Candidate {
    fn eq(&self, other: &Self) -> bool { self.cmp(other) == Ordering::Equal }
}
impl Eq for Candidate {}
impl PartialOrd for Candidate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
}
impl Ord for Candidate {
    fn cmp(&self, other: &Self) -> Ordering {
        self.1.total_cmp(&other.1).then(other.0.cmp(&self.0))
    }
}

pub struct GraphIndex {
    ids: Vec<String>,
    vectors: Vec<Vec<f64>>,
    layers: Vec<Vec<Vec<usize>>>,
    dimension: usize,
    entry: Option<usize>,
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x,y)| x*y).sum::<f64>().clamp(-1.0,1.0)
}

fn level(id: &str) -> usize {
    let mut hash = 0xcbf29ce484222325u64;
    for b in id.bytes() {
        hash = (hash ^ u64::from(b)).wrapping_mul(0x100000001b3);
    }
    (hash.trailing_zeros() as usize / 2).min(5)
}

impl GraphIndex {
    /// Offline O(N²d) construction. Graph is immutable and must be rebuilt after edits.
    pub fn build(index: &Index, neighbors: usize) -> Result<Self, &'static str> {
        if neighbors == 0 || neighbors > 64 || index.len() > 2000 || index.dimension > 4096 {
            return Err("graph limits: 1..64 neighbors, 2000 rows, 4096 dimensions");
        }
        let ids: Vec<_> = index.rows.keys().cloned().collect();
        let vectors: Vec<_> = index.rows.values().cloned().collect();
        let levels: Vec<_> = ids.iter().map(|id| level(id)).collect();
        let top = levels.iter().copied().max().unwrap_or(0);
        let entry = levels.iter().position(|&l| l == top);
        let mut layers = Vec::new();
        for l in 0..=top {
            let members: Vec<_> = (0..ids.len()).filter(|&i| levels[i] >= l).collect();
            let mut edges = vec![Vec::new(); ids.len()];
            for (pos, &i) in members.iter().enumerate() {
                let mut scores: Vec<_> = members.iter().copied().filter(|&j| i != j)
                    .map(|j| (j, dot(&vectors[i], &vectors[j]))).collect();
                scores.sort_by(|a,b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
                edges[i].extend(scores.into_iter().take(neighbors).map(|s| s.0));
                if members.len() > 1 {
                    for j in [members[(pos+1)%members.len()],members[(pos+members.len()-1)%members.len()]] {
                        if !edges[i].contains(&j) { edges[i].push(j); }
                    }
                }
            }
            layers.push(edges);
        }
        Ok(Self { ids, vectors, layers, dimension:index.dimension, entry })
    }

    /// Bounded best-first exploration per layer. Visits count scored nodes.
    /// k may exceed budget: at most budget results are returned.
    pub fn search(&self, query: &[f32], k: usize, budget: usize) -> Result<Vec<(String,f64)>, Error> {
        let validator = Index::new(self.dimension)?;
        let q = validator.normalize(query)?;
        if k == 0 || budget == 0 { return Ok(Vec::new()); }
        let Some(mut entry) = self.entry else { return Ok(Vec::new()); };
        let mut final_scores = Vec::new();
        for edges in self.layers.iter().rev() {
            let mut visited = BTreeSet::from([entry]);
            let first = dot(&q, &self.vectors[entry]);
            let mut frontier = BinaryHeap::from([Candidate(entry,first)]);
            let mut scores = vec![(entry,first)];
            while visited.len() < budget && !frontier.is_empty() {
                let Candidate(node,_) = frontier.pop().expect("nonempty frontier");
                for &j in &edges[node] {
                    if visited.len() >= budget { break; }
                    if visited.insert(j) {
                        let score = dot(&q,&self.vectors[j]);
                        frontier.push(Candidate(j,score));
                        scores.push((j,score));
                    }
                }
            }
            scores.sort_by(|a,b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
            entry = scores[0].0;
            final_scores = scores;
        }
        Ok(final_scores.into_iter().take(k).map(|(i,s)| (self.ids[i].clone(),s)).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_budget_matches_exact_and_small_budget_is_bounded() {
        let mut idx = Index::new(2).unwrap();
        for i in 0..80 {
            let a = i as f32 * std::f32::consts::TAU / 80.0;
            idx.upsert(format!("v{i:03}"), &[a.cos(),a.sin()]).unwrap();
        }
        let graph = GraphIndex::build(&idx,4).unwrap();
        let mut hits = 0;
        for query in [[1.,0.],[0.,1.],[-1.,0.],[0.,-1.]] {
            let exact = idx.search(&query,5).unwrap();
            let full = graph.search(&query,5,80).unwrap();
            assert_eq!(full, exact);
            let approx = graph.search(&query,5,16).unwrap();
            assert!(approx.len() <= 5);
            hits += approx.iter().filter(|r| exact.iter().any(|e| e.0==r.0)).count();
        }
        println!("synthetic recall@5, budget=16 per layer: {hits}/20");
        assert!(graph.search(&[1.,0.],5,1).unwrap().len() <= 1);
    }
}
