use vectorforge::Index;
fn main() {
    let mut index = Index::new(3).unwrap();
    index.upsert("alpha".into(), &[1., 0., 0.]).unwrap();
    index.upsert("beta".into(), &[0., 1., 0.]).unwrap();
    for (id, score) in index.search(&[0.9, 0.1, 0.], 2).unwrap() {
        println!("{id}: {score:.6}");
    }
}
