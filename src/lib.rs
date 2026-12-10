//! Exact cosine search with metadata filters and a validated binary snapshot.
pub mod evaluation;
pub mod graph;
pub mod concurrent;
use std::collections::BTreeMap;
use std::fs;
use std::io::{Cursor, Read, Write};
use std::sync::atomic::{AtomicU64, Ordering};
use std::path::Path;

const MAGIC: &[u8; 8] = b"VFORGE02";
const MAX_SNAPSHOT: usize = 64 * 1024 * 1024;
static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
const MAX_ROWS: u32 = 1_000_000;
const MAX_STRING: u32 = 1_048_576;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Dimension,
    NonFinite,
    ZeroNorm,
    EmptyId,
    EmptyMetadataKey,
    Io(String),
    CorruptSnapshot,
}

#[derive(Clone)]
pub struct Index {
    dimension: usize,
    rows: BTreeMap<String, Vec<f64>>,
    metadata: BTreeMap<String, BTreeMap<String, String>>,
}

impl Index {
    pub fn new(dimension: usize) -> Result<Self, Error> {
        if dimension == 0 || dimension > 65536 {
            return Err(Error::Dimension);
        }
        Ok(Self {
            dimension,
            rows: BTreeMap::new(),
            metadata: BTreeMap::new(),
        })
    }

    fn normalize(&self, vector: &[f32]) -> Result<Vec<f64>, Error> {
        if vector.len() != self.dimension {
            return Err(Error::Dimension);
        }
        if vector.iter().any(|x| !x.is_finite()) {
            return Err(Error::NonFinite);
        }
        let norm = vector.iter().map(|&x| f64::from(x).powi(2)).sum::<f64>().sqrt();
        if norm == 0.0 {
            return Err(Error::ZeroNorm);
        }
        Ok(vector.iter().map(|&x| f64::from(x) / norm).collect())
    }

    pub fn upsert(&mut self, id: String, vector: &[f32]) -> Result<(), Error> {
        self.upsert_with_metadata(id, vector, BTreeMap::new())
    }

    pub fn upsert_with_metadata(
        &mut self,
        id: String,
        vector: &[f32],
        metadata: BTreeMap<String, String>,
    ) -> Result<(), Error> {
        if id.is_empty() {
            return Err(Error::EmptyId);
        }
        if metadata.keys().any(|key| key.is_empty()) {
            return Err(Error::EmptyMetadataKey);
        }
        let normalized = self.normalize(vector)?;
        self.rows.insert(id.clone(), normalized);
        self.metadata.insert(id, metadata);
        Ok(())
    }

    pub fn remove(&mut self, id: &str) -> bool {
        self.metadata.remove(id);
        self.rows.remove(id).is_some()
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn search(&self, query: &[f32], k: usize) -> Result<Vec<(String, f64)>, Error> {
        self.search_filtered(query, k, &BTreeMap::new())
    }

    pub fn search_filtered(
        &self,
        query: &[f32],
        k: usize,
        filter: &BTreeMap<String, String>,
    ) -> Result<Vec<(String, f64)>, Error> {
        let q = self.normalize(query)?;
        let mut matches: Vec<_> = self.rows.iter().filter_map(|(id, vector)| {
            let attributes = self.metadata.get(id);
            let matches_filter = filter.iter().all(|(key, value)| {
                attributes.and_then(|map| map.get(key)).is_some_and(|actual| actual == value)
            });
            if !matches_filter {
                return None;
            }
            let score = vector.iter().zip(&q).map(|(a, b)| a * b).sum::<f64>();
            Some((id.clone(), score.clamp(-1.0, 1.0)))
        }).collect();
        matches.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        matches.truncate(k);
        Ok(matches)
    }

    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), Error> {
        let path = path.as_ref();
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent).map_err(|error| Error::Io(error.to_string()))?;
        }
        if self.rows.len()>MAX_ROWS as usize{return Err(Error::CorruptSnapshot)}
        // Preflight the complete encoded size before allocating.
        let mut size=16usize;
        for (id,vector) in &self.rows {
            let metadata=self.metadata.get(id).ok_or(Error::CorruptSnapshot)?;
            if metadata.len()>1024 || id.len()>MAX_STRING as usize{return Err(Error::CorruptSnapshot)}
            size=size.checked_add(8+id.len()+vector.len()*8).ok_or(Error::CorruptSnapshot)?;
            for (k,v) in metadata {
                if k.len()>MAX_STRING as usize||v.len()>MAX_STRING as usize{return Err(Error::CorruptSnapshot)}
                size=size.checked_add(8+k.len()+v.len()).ok_or(Error::CorruptSnapshot)?;
            }
            if size>MAX_SNAPSHOT{return Err(Error::CorruptSnapshot)}
        }
        let mut bytes = Vec::with_capacity(size);
        bytes.extend_from_slice(MAGIC);
        write_u32(&mut bytes, self.dimension as u32);
        write_u32(&mut bytes, self.rows.len() as u32);
        for (id, vector) in &self.rows {
            write_string(&mut bytes, id)?;
            for value in vector {
                bytes.extend_from_slice(&value.to_le_bytes());
            }
            let metadata = self.metadata.get(id).cloned().unwrap_or_default();
            write_u32(&mut bytes, metadata.len() as u32);
            for (key, value) in metadata {
                write_string(&mut bytes, &key)?;
                write_string(&mut bytes, &value)?;
            }
        }
        let temp = path.with_extension(format!("tmp-{}-{}", std::process::id(),NEXT_TEMP.fetch_add(1,Ordering::Relaxed)));
        let mut file=fs::OpenOptions::new().write(true).create_new(true).open(&temp).map_err(|e|Error::Io(e.to_string()))?;
        let result=file.write_all(&bytes).and_then(|_|file.sync_all());
        drop(file);
        let result=result.and_then(|_|fs::rename(&temp,path));
        if result.is_err(){let _=fs::remove_file(temp);}
        result.map_err(|e|Error::Io(e.to_string()))
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Self, Error> {
        let mut bytes=Vec::new();
        fs::File::open(path).map_err(|e|Error::Io(e.to_string()))?.take(MAX_SNAPSHOT as u64+1).read_to_end(&mut bytes).map_err(|e|Error::Io(e.to_string()))?;
        if bytes.len()>MAX_SNAPSHOT{return Err(Error::CorruptSnapshot)}
        let mut cursor = Cursor::new(bytes.as_slice());
        let mut magic = [0_u8; 8];
        cursor.read_exact(&mut magic).map_err(|_| Error::CorruptSnapshot)?;
        if &magic != MAGIC {
            return Err(Error::CorruptSnapshot);
        }
        let dimension = read_u32(&mut cursor)? as usize;
        if dimension == 0 || dimension > 65536 {
            return Err(Error::CorruptSnapshot);
        }
        let count = read_u32(&mut cursor)?;
        if count > MAX_ROWS {
            return Err(Error::CorruptSnapshot);
        }
        let mut index = Self::new(dimension).map_err(|_| Error::CorruptSnapshot)?;
        for _ in 0..count {
            let id = read_string(&mut cursor)?;
            if id.is_empty() || index.rows.contains_key(&id) {
                return Err(Error::CorruptSnapshot);
            }
            let mut vector = Vec::with_capacity(dimension);
            for _ in 0..dimension {
                let mut raw = [0_u8; 8];
                cursor.read_exact(&mut raw).map_err(|_| Error::CorruptSnapshot)?;
                let value = f64::from_le_bytes(raw);
                if !value.is_finite() {
                    return Err(Error::CorruptSnapshot);
                }
                vector.push(value);
            }
            let norm = vector.iter().map(|value| value * value).sum::<f64>().sqrt();
            if !norm.is_finite() || norm == 0.0 {
                return Err(Error::CorruptSnapshot);
            }
            for value in &mut vector {
                *value /= norm;
            }
            let metadata_count = read_u32(&mut cursor)?;
            if metadata_count > 1024 {
                return Err(Error::CorruptSnapshot);
            }
            let mut metadata = BTreeMap::new();
            for _ in 0..metadata_count {
                let key = read_string(&mut cursor)?;
                let value = read_string(&mut cursor)?;
                if key.is_empty() || metadata.insert(key, value).is_some() {
                    return Err(Error::CorruptSnapshot);
                }
            }
            index.rows.insert(id.clone(), vector);
            index.metadata.insert(id, metadata);
        }
        if cursor.position() as usize != bytes.len() {
            return Err(Error::CorruptSnapshot);
        }
        Ok(index)
    }
}

fn write_u32(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn write_string(bytes: &mut Vec<u8>, value: &str) -> Result<(), Error> {
    let encoded = value.as_bytes();
    if encoded.len() > MAX_STRING as usize {
        return Err(Error::CorruptSnapshot);
    }
    write_u32(bytes, encoded.len() as u32);
    bytes.extend_from_slice(encoded);
    Ok(())
}

fn read_u32(cursor: &mut Cursor<&[u8]>) -> Result<u32, Error> {
    let mut raw = [0_u8; 4];
    cursor.read_exact(&mut raw).map_err(|_| Error::CorruptSnapshot)?;
    Ok(u32::from_le_bytes(raw))
}

fn read_string(cursor: &mut Cursor<&[u8]>) -> Result<String, Error> {
    let length = read_u32(cursor)?;
    if length > MAX_STRING {
        return Err(Error::CorruptSnapshot);
    }
    let mut bytes = vec![0_u8; length as usize];
    cursor.read_exact(&mut bytes).map_err(|_| Error::CorruptSnapshot)?;
    String::from_utf8(bytes).map_err(|_| Error::CorruptSnapshot)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranked_and_stable() {
        let mut index = Index::new(2).unwrap();
        for (id, vector) in [("z", [1., 0.]), ("a", [2., 0.]), ("b", [0., 1.]), ("c", [-1., 0.])] {
            index.upsert(id.into(), &vector).unwrap();
        }
        let ids: Vec<_> = index.search(&[1., 0.], 3).unwrap().into_iter().map(|row| row.0).collect();
        assert_eq!(ids, vec!["a", "z", "b"]);
        assert!(index.remove("z"));
        assert_eq!(index.len(), 3);
        index.upsert("a".into(), &[0., 1.]).unwrap();
        assert_eq!(index.len(), 3);
    }

    #[test]
    fn validation_and_empty() {
        let mut index = Index::new(2).unwrap();
        assert_eq!(index.upsert("x".into(), &[0., 0.]), Err(Error::ZeroNorm));
        assert_eq!(index.search(&[f32::NAN, 1.], 1), Err(Error::NonFinite));
        assert_eq!(index.search(&[1.], 1), Err(Error::Dimension));
        assert!(index.search(&[1., 0.], 10).unwrap().is_empty());
    }

    #[test]
    fn metadata_filter_and_snapshot_round_trip() {
        let mut index = Index::new(2).unwrap();
        index.upsert_with_metadata("doc-a".into(), &[1., 0.],
            BTreeMap::from([("tenant".into(), "one".into()), ("kind".into(), "article".into())])).unwrap();
        index.upsert_with_metadata("doc-b".into(), &[0.9, 0.1],
            BTreeMap::from([("tenant".into(), "two".into()), ("kind".into(), "article".into())])).unwrap();
        let filter = BTreeMap::from([("tenant".into(), "one".into())]);
        assert_eq!(index.search_filtered(&[1., 0.], 10, &filter).unwrap()[0].0, "doc-a");
        let path = std::env::temp_dir().join(format!("vectorforge-{}.bin", std::process::id()));
        index.save(&path).unwrap();
        let loaded = Index::load(&path).unwrap();
        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded.search_filtered(&[1., 0.], 10, &filter).unwrap()[0].0, "doc-a");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn corrupt_snapshot_is_rejected() {
        let path = std::env::temp_dir().join(format!("vectorforge-corrupt-{}.bin", std::process::id()));
        fs::write(&path, b"not-a-snapshot").unwrap();
        assert_eq!(Index::load(&path).err(), Some(Error::CorruptSnapshot));
        let _ = fs::remove_file(path);
    }

    use std::fs;
}
