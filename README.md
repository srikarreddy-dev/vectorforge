# VectorForge

[Product guide and edition roadmap](docs/product-guide.md) — usage, limits and planned commercial tiers.

**A Rust vector-search and snapshot-concurrency laboratory.**  
**Version:** 1.0.0-rc.1 · **Status:** Release candidate, not a production-certified database.

VectorForge provides an exact cosine-similarity reference index, metadata filters, a static graph-based approximate-search experiment, and immutable reader snapshots with generation-checked publication.

## Capabilities

- Exact cosine top-k search with deterministic tie ordering.
- Upsert, delete and exact key/value metadata filtering.
- Versioned binary snapshots with bounds, validation and corruption rejection.
- A static HNSW-inspired graph-search experiment with a bounded construction size.
- Immutable Arc reader generations and compare-and-publish updates.
- Bounded snapshot writes and reproducible concurrent-reader examples.

## Quick start

Requires stable Rust and Cargo.

\`\`\`bash
cargo test --all-targets
cargo run
cargo run --release --example recall
cargo run --release --example concurrent
\`\`\`

## Architecture and limits

The exact index is O(Nd) plus ranking. The graph prototype is static, has O(N²d) construction characteristics and is capped at 2,000 rows; it is not a complete incremental HNSW implementation. Graph persistence and metadata filtering are not implemented. Reader snapshots retain old generations while referenced. Disk snapshots are unauthenticated and must only be loaded from trusted sources. This is a single-process educational implementation, not a distributed vector database.

See [v0.9 implementation notes](docs/v0.9.md) and the [v1.0 release gate](docs/v1.0-release-checklist.md).

## License

MIT; see [LICENSE](LICENSE).
