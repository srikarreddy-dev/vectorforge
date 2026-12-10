# VectorForge

A Rust exact vector-search reference index with metadata filtering and a validated binary snapshot format.

## Run

    cargo test
    cargo run

## v0.2.0

- Exact cosine similarity search with deterministic tie ordering.
- Upsert/delete and dimension, zero-norm and non-finite validation.
- Exact metadata filters on key/value attributes.
- Versioned binary snapshots with length bounds, duplicate checks and corruption rejection.
- Snapshot round-trip and filter tests.

Search remains exact O(Nd) plus result sorting, not approximate HNSW. The index is in-memory between snapshots. There is no distributed storage, vector quantization, GPU kernel, tenant isolation or production retrieval-quality claim. Snapshot files are unauthenticated and must not be trusted if supplied by an attacker.
