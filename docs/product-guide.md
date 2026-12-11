# VectorForge — product guide and edition specification

**Public engineering preview; no paid edition is available.** Product focus: Local vector-search accuracy experiments. Community and the merged preview are implemented; other tier descriptions are proposed requirements.

## Setup and first workflow

Stable Rust and Cargo. Run `cargo test` and `cargo run --release --example recall`.

In Rust, call `vectorforge::evaluation::recall_at_k(&["a".into(), "b".into()], &["a".into()], 2)`. Expected result: Ok(0.5). Use exact search output as ground truth; both lists are ordered IDs. Duplicate top-k IDs, empty truth, invalid k and oversized lists are rejected. For latency, use the existing recall example and report the hardware and query workload.

## Verification and troubleshooting

- Run the README verification commands on the checked-out revision.
- [Post-merge CI evidence](https://github.com/srikarreddy-dev/vectorforge/actions/runs/48640405095) is historical, not a warranty.
- Reproduce with synthetic inputs. Record commit, environment, configuration and sanitized errors in bug reports. Do not upload secrets or confidential data.
- If a report is incomplete or fails, investigate rather than assuming a safe or correct result.

## Edition specification

| Edition | Scope | Release requirement |
|---|---|---|
| Community | Existing documented core | Available; version and limitations in README |
| Pro | Bounded recall-at-k and batch worst-query gate; integrated comparison exports and configurable workloads | Preview available; remaining features require documented API, positive and negative tests, clean-install verification and versioned outputs |
| Team | Shared datasets, baseline registry and review approvals | Planned; demonstrate scope isolation, authorized collaboration, configuration history and conflict handling |
| Enterprise | Tenant-isolated retrieval, authenticated storage, recovery and reproducible independent workload evidence | Planned; threat model, least privilege, recovery/retention tests, independent review and support terms |
| Commercial/OEM | Support, integration and separately negotiated add-ons | Not offered; ownership, dependency and written agreement review required |

## Security and operational boundaries

Static approximate graph; no production HNSW or distributed service; snapshots are trusted-local inputs. No service-level agreement, hosted service or compliance certification is promised. Use only supported, trusted inputs.

## Licensing and distribution

Existing MIT grants remain unchanged. Publicly released preview code is not proprietary or paywalled. Future paid offerings may provide support, managed services or separately developed add-ons only after rights and dependency review. This guide sets no commercial terms, pricing, or entitlement service.

## Release checklist

- [ ] Complete remaining Pro functionality with end-to-end tests.
- [ ] Complete Team and Enterprise isolation, governance and audit controls.
- [ ] Confirm ownership and notices; obtain approval of commercial terms.
- [ ] Publish versioned artifacts, user/administrator guides and upgrade/rollback notes.
- [ ] Independently review and document support/security contact arrangements.

## Batch retrieval gate preview

Use `vectorforge::evaluation::evaluate_batch(&exact_ids, &candidate_ids, k, minimum_recall)` with equivalent ordered query lists. It reports query count, mean recall, worst recall and whether every query meets the requested threshold. Empty/mismatched query sets, invalid thresholds and invalid per-query results fail. The existing `cargo run --release --example recall` benchmark now reports both mean and worst recall. A synthetic gate is not evidence of performance on customer data.

## Versioned review profile (local collaboration preview)

Keep a reviewed Rust `EvaluationProfile { schema_version: 1, revision: 2, k: 10, minimum_recall: 0.95 }` in source control and call `profile.evaluate(&exact_ids, &candidate_ids)`. Unknown schemas, zero revisions and invalid thresholds fail. Retain the profile alongside the report for provenance. This is a typed local contract, not a file loader, registry or authenticated policy.

## Audit evidence preview

Call `vectorforge::evaluation::benchmark_evidence(&profile, &exact_ids, &candidate_ids)` to export a versioned binary record of ordered inputs, policy and recall results. Export is capped at 4 MiB. Write the returned bytes to a trusted local file and hash with `sha256sum evidence.bin` or an approved SHA-256 tool; retain the digest separately. Rust core remains dependency-free. This record contains document IDs; do not share confidential inputs. No embedded cryptographic verifier or signature.

## Release source inventory

Run `python3 tools/release_inventory.py > /tmp/source-inventory.json` from a clean repository root and `python3 tools/release_inventory.py --verify /tmp/source-inventory.json` against the same revision. CI tests the inventory tool and archives a bounded, deterministic manifest of tracked regular files, Git blob IDs and SHA-256 hashes of checkout bytes. Dirty tracked files and unsupported file types fail closed; untracked files are intentionally excluded. This requires a trusted checkout with no concurrent writer, and line-ending conversion can change hashes. It is a source inventory, not a dependency SBOM, signed provenance, reproducible binary build or security certification. Retain the manifest independently.

## Package verification

CI lists packaged files, runs `cargo package` with Cargo's default verification build enabled, and archives the `.crate` and SHA-256 checksum. No registry publication, version promotion or reproducible-build claim. The core remains dependency-free. Inspect the package contents before distribution.
