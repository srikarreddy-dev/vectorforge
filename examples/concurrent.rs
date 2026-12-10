use std::sync::Arc;
use std::time::Instant;
use vectorforge::{Index,concurrent::Catalog};
fn main(){
    let mut index=Index::new(8).unwrap();
    for i in 0..1000{index.upsert(format!("v{i}"),&[1.,2.,3.,4.,5.,6.,7.,8.]).unwrap();}
    let catalog=Arc::new(Catalog::new(index));
    let start=Instant::now();
    std::thread::scope(|scope|{
        for _ in 0..4{
            let c=Arc::clone(&catalog);
            scope.spawn(move||{
                for _ in 0..100{
                    let s=c.snapshot().unwrap();
                    assert_eq!(s.index.search(&[1.,2.,3.,4.,5.,6.,7.,8.],10).unwrap().len(),10);
                }
            });
        }
    });
    println!("rows=1000 readers=4 queries=400 elapsed_ms={:.3}",start.elapsed().as_secs_f64()*1000.);
}
