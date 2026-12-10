//! Immutable reader snapshots and generation-checked publication.
use crate::{Error, Index};
use std::sync::{Arc,RwLock};
#[derive(Clone)]
pub struct Snapshot {
    pub generation: u64,
    pub index: Arc<Index>,
}
pub struct Catalog { current: RwLock<Snapshot> }
#[derive(Debug,PartialEq,Eq)]
pub enum PublishError { Stale, Dimension, Exhausted, Poisoned }
impl Catalog {
    pub fn new(index: Index)->Self {
        Self{current:RwLock::new(Snapshot{generation:0,index:Arc::new(index)})}
    }
    pub fn snapshot(&self)->Result<Snapshot,PublishError> {
        self.current.read().map(|s|s.clone()).map_err(|_|PublishError::Poisoned)
    }
    pub fn publish(&self,expected:u64,index:Index)->Result<u64,PublishError> {
        let mut s=self.current.write().map_err(|_|PublishError::Poisoned)?;
        if s.generation!=expected{return Err(PublishError::Stale)}
        if s.index.dimension!=index.dimension{return Err(PublishError::Dimension)}
        let generation=expected.checked_add(1).ok_or(PublishError::Exhausted)?;
        *s=Snapshot{generation,index:Arc::new(index)};
        Ok(generation)
    }
    pub fn save_current(&self,path:impl AsRef<std::path::Path>)->Result<u64,Error>{
        let s=self.snapshot().map_err(|_|Error::Io("catalog lock poisoned".into()))?;
        s.index.save(path)?;
        Ok(s.generation)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn readers_keep_stable_generation() {
        let mut index=Index::new(2).unwrap();
        index.upsert("old".into(),&[1.,0.]).unwrap();
        let catalog=Arc::new(Catalog::new(index));
        let old=catalog.snapshot().unwrap();
        let reader=old.clone();
        let ready=std::sync::Barrier::new(2);
        std::thread::scope(|scope|{
            let ready=&ready;
            scope.spawn(move||{
                ready.wait();
                for _ in 0..100{assert_eq!(reader.index.search(&[1.,0.],1).unwrap()[0].0,"old")}
            });
            let mut replacement=(*old.index).clone();
            replacement.remove("old");
            replacement.upsert("new".into(),&[0.,1.]).unwrap();
            assert_eq!(catalog.publish(0,replacement),Ok(1));
            assert_eq!(catalog.publish(0,Index::new(2).unwrap()),Err(PublishError::Stale));
            ready.wait();
        });
        assert_eq!(catalog.snapshot().unwrap().index.search(&[1.,0.],1).unwrap()[0].0,"new");
        assert_eq!(old.index.len(),1);
    }
}
