# locus-wasm Changelog

All notable changes to `locus-wasm` are documented in this file.

The format is based on Keep a Changelog, and this project adheres to Semantic Versioning.

## [Unreleased]

## [0.2.0] - 2026-12-11

### Changed

- `version()` DTO reports `core` 0.5.3 and `sdk` 0.5.1.
- `connect_indxdb_client` and `surrealIndxdbConfig` open `surrealkv://<name>`. SurrealDB 4 persists that database in the origin private file system and copies a same-named IndexedDB database on first open.
- Dependency alignment: `locus-core-rs` 0.5.3 and `locus-surreal-adapter` 0.2.0. `locus-sdk` 0.5.1 is unchanged.

### Migration

- Browser persistence moved from IndexedDB to SurrealKV in the origin private file system. The first open copies a same-named IndexedDB database and does not modify or delete it. Open that database from a dedicated worker, one tab at a time. `connect_indxdb_client` keeps its name; the endpoint is `surrealkv://<name>`.

## [0.1.3] - 2026-09-26

### Changed

- `version()` DTO now reports `core` 0.5.1 and `sdk` 0.5.0.
- Dependency alignment: `locus-sdk` 0.5.0. `locus-core-rs` 0.5.1 and `locus-surreal-adapter` 0.1.1 are unchanged. The memory reflex is not exported from the WASM surface in this release.

## [0.1.2] - 2026-09-22

### Changed

- `version()` DTO now reports `core` 0.5.1 and `sdk` 0.4.0.
- Dependency alignment: `locus-sdk` 0.4.0. `locus-core-rs` 0.5.1 and `locus-surreal-adapter` 0.1.1 are unchanged. In-browser `recall` picks up the SDK natural-language `query_text` behavior.

## [0.1.1] - 2026-08-25

### Changed

- `version()` DTO now reports `core` 0.5.1 and `sdk` 0.3.1.
- Dependency alignment: `locus-core-rs` 0.5.1, `locus-sdk` 0.3.1, `locus-surreal-adapter` 0.1.1.

## [0.1.0] - 2026-08-22

### Added

- Initial **`wasm-bindgen` cdylib** exposing Locus SDK capabilities to browsers.
- Sync exports: `parse_sttp`, `validate_sttp`, `memory_schema`, `compress_text`, `version`.
- **`WasmLocusClient`** with in-memory `store`, `find`, and `recall` workflows.
- Surreal backends (`surreal` feature):
  - `connect_surreal_client` — generic endpoint connect
  - `connect_indxdb_client` — persistent IndexedDB via `indxdb://`
  - `connect_mem_surreal_client` — embedded `mem://` engine
  - WebSocket remote via `wss://` / `ws://` endpoints
- `locus-web` integration: TypeScript facade, `npm run build:wasm`, Vitest smoke test.

### Dependencies

- `locus-core-rs` 0.5.0, `locus-sdk` 0.3.0 (no default features), `locus-surreal-adapter` 0.1.0 (`wasm` profile).
