# VectorForge

**Rust exact cosine search reference index.**

Version 0.1.0 — AI-assisted educational starter, not a production system.

## Run

Requires Rust stable.

    cargo test
    cargo run

## Implemented scope

Exact search over normalized vectors, deterministic tie ordering, upsert and delete. Rejects zero-length norms, non-finite values and dimension mismatch. Data is in memory only; each query scores all N vectors in O(Nd) time and sorts in O(N log N).

## Roadmap to v1.0

HNSW graph index, recall evaluation, snapshot persistence, metadata filters, concurrent reads, benchmark and release.

Milestones will be tested before being called complete. No paid services or credentials required.

MIT license.
