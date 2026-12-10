use std::time::Instant;
use vectorforge::{Index, graph::GraphIndex, evaluation::evaluate_batch};

fn next(state: &mut u64) -> f32 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    ((*state >> 40) as f32 / 16777216.0) * 2.0 - 1.0
}
fn vector(state: &mut u64) -> Vec<f32> { (0..16).map(|_|next(state)).collect() }

fn main() {
    let mut seed = 42;
    let mut index = Index::new(16).unwrap();
    for i in 0..500 {
        index.upsert(format!("v{i:04}"), &vector(&mut seed)).unwrap();
    }
    let start = Instant::now();
    let graph = GraphIndex::build(&index, 12).unwrap();
    println!("seed=42 rows=500 dimensions=16 queries=40 neighbors=12 build_ms={:.3}",start.elapsed().as_secs_f64()*1000.0);
    let queries: Vec<_> = (0..40).map(|_|vector(&mut seed)).collect();
    let start = Instant::now();
    let exact: Vec<_> = queries.iter().map(|q|index.search(q,10).unwrap()).collect();
    println!("exact_total_ms={:.3}",start.elapsed().as_secs_f64()*1000.0);
    let exact_ids: Vec<Vec<String>> = exact.iter().map(|rows| rows.iter().map(|r| r.0.clone()).collect()).collect();
    for budget in [16,64,128,500] {
        let start = Instant::now();
        let got: Vec<_> = queries.iter().map(|q|graph.search(q,10,budget).unwrap()).collect();
        let elapsed = start.elapsed();
        let retrieved_ids: Vec<Vec<String>> = got.iter().map(|rows| rows.iter().map(|r| r.0.clone()).collect()).collect();
        let report = evaluate_batch(&exact_ids, &retrieved_ids, 10, 1.0).unwrap();
        println!("budget_per_layer={budget} recall_at_10={:.4} worst_recall={:.4} total_ms={:.3}",report.mean_recall,report.worst_recall,elapsed.as_secs_f64()*1000.0);
        if budget==500 { assert_eq!(got,exact); }
    }
}
