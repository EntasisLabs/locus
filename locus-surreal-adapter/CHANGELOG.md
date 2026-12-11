# locus-surreal-adapter Changelog

All notable changes to `locus-surreal-adapter` are documented in this file.

The format is based on Keep a Changelog, and this project adheres to Semantic Versioning.

## [Unreleased]

### Changed

- `surrealdb` 4.1.0. The `wasm` feature enables `kv-surrealkv` instead of `kv-indxdb`, which SurrealDB 4 removed.
- Embedded connections honor `SURREAL_EXPERIMENTAL_UPGRADE_FROM_3X=true` (or `1`) and pass it to the engine as `experimental_upgrade_from_3x`. A 3.x SurrealKV directory is not opened, and is not rewritten, until that opt-in is set.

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
