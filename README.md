# VectorForge

## v0.9.0 development preview

Concurrent immutable snapshots, generation-checked publication, bounded snapshot files and a parallel reader benchmark. See [milestones and limits](docs/v0.9.md). AI-assisted educational implementation.

## v0.4.0 milestone

Graph exploration uses a binary heap for frontier selection rather than repeatedly sorting the frontier. Run `cargo run --release --example recall` for a seeded 500-row, 16-dimensional, 40-query comparison at multiple visit budgets. Full-budget output must equal exact search. The benchmark is synthetic and not a production performance claim. Static graph construction and the 2,000-row cap are unchanged.

## v0.3.0 milestone

`graph::GraphIndex` is an immutable hierarchical graph approximate-search prototype. Each layer has exact neighbor edges and a ring for reachability; deterministic ID hashing selects levels. Search descends with a per-layer visit budget. The full-budget test matches exact top-k; a small synthetic test prints recall@5. Construction is O(N²d) plus sorting and limited to 2,000 rows. This is HNSW-inspired, not a full incremental HNSW implementation; graph metadata filtering and persistence are absent. Rebuild after edits.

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
