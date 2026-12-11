# locus-surreal-adapter Changelog

All notable changes to `locus-surreal-adapter` are documented in this file.

The format is based on Keep a Changelog, and this project adheres to Semantic Versioning.

## [Unreleased]

## [0.2.0] - 2026-12-11

### Changed

- `surrealdb` 4.1.0. The `wasm` feature enables `kv-surrealkv` instead of `kv-indxdb`, which SurrealDB 4 removed.
- Embedded connections honor `SURREAL_EXPERIMENTAL_UPGRADE_FROM_3X=true` (or `1`) and pass it to the engine as `experimental_upgrade_from_3x`. A 3.x SurrealKV directory is not opened, and is not rewritten, until that opt-in is set.
- Dependency alignment: `locus-core-rs` 0.5.3.

### Migration

- Breaking engine upgrade. Dependents on `^0.1` do not resolve 0.2.0. The Rust connect API is unchanged, so this stays pre-1.0.
- A new datastore does not need `SURREAL_EXPERIMENTAL_UPGRADE_FROM_3X`. An existing native SurrealKV directory written by SurrealDB 3.x fails to open until that variable is `true` or `1`. The upgrade rewrites the directory and is one-way: SurrealDB 3.x cannot open it afterward.
- Browser storage moves from IndexedDB to SurrealKV in the origin private file system. Connect with `surrealkv://<name>`. `indxdb://<name>` is still accepted and opens the same SurrealKV engine. The first open of either scheme copies an IndexedDB database of the same name into the origin private file system and leaves the IndexedDB database in place. A persistent browser database has to be opened from a dedicated worker, one tab at a time.

## [0.1.1] - 2026-08-25

### Changed

- Dependency alignment: `locus-core-rs` 0.5.1.

## [0.1.0] - 2026-08-22

### Added

- Initial release of shared **`RuntimeSurrealDbClient`** implementing [`locus_core_rs::SurrealDbClient`].
- **`native` feature** (default for hosts): `protocol-http`, `kv-surrealkv`, `kv-mem`, `rustls`, and tracing-backed query logs.
- **`wasm` feature** for browser/WASM consumers: `kv-indxdb`, `kv-mem`, and `protocol-ws`.
- Endpoint helpers (`is_embedded_endpoint`, `is_remote_endpoint`, `effective_use_remote`) for `indxdb://`, `mem://`, and WebSocket URLs.

### Changed

- Deduplicated Surreal client implementations previously copied across `locus-cli`, `locus-mcp`, and `locus-gateway`.
