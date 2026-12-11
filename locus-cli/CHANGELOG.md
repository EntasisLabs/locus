# locus-cli Changelog

All notable changes specific to locus-cli are documented in this file.

## [Unreleased]

## [0.6.0] - 2026-12-11

### Changed

- Embedded SurrealDB is 4.1.0 through `locus-surreal-adapter` 0.2.0 and `locus-core-rs` 0.5.3.
- Dependency alignment: `locus-core-rs` 0.5.3 and `locus-surreal-adapter` 0.2.0. `locus-sdk` 0.5.1 and `locus-sqlite-adapter` 0.1.0 are unchanged.
- No new CLI command.

### Migration

- A native SurrealKV directory written by SurrealDB 3.x does not open until `SURREAL_EXPERIMENTAL_UPGRADE_FROM_3X` is `true` or `1`. That upgrade rewrites the directory and cannot be opened by SurrealDB 3.x afterward. A new directory does not need the variable. SQLite and in-memory storage are unchanged.

## [0.5.0] - 2026-10-13

### Added

- SQLite file storage via `LOCUS_STORAGE=sqlite` and `LOCUS_SQLITE_PATH` (default `data/locus-cli.sqlite`).

### Changed

- Dependency alignment: `locus-sqlite-adapter` 0.1.0. `locus-core-rs` 0.5.1, `locus-sdk` 0.5.0, and `locus-surreal-adapter` 0.1.1 are unchanged.

## [0.4.1] - 2026-09-26

### Changed

- Dependency alignment: `locus-sdk` 0.5.0. `locus-core-rs` 0.5.1 and `locus-surreal-adapter` 0.1.1 are unchanged.
- No new CLI command. The SDK memory reflex stays on the library surface.

## [0.4.0] - 2026-09-22

### Changed

- `context --query-text` with two or more content words uses the SDK natural-language term overlap from `locus-sdk` 0.4.0. A single token still matches only as an exact phrase when fallback runs.
- Dependency alignment: `locus-core-rs` 0.5.1, `locus-sdk` 0.4.0, `locus-surreal-adapter` 0.1.1.

## [0.3.1] - 2026-08-25

### Changed

- Dependency alignment: `locus-core-rs` 0.5.1, `locus-sdk` 0.3.1, `locus-surreal-adapter` 0.1.1.

## [0.3.0] - 2026-08-22

### Changed

- SurrealDB client wiring moved to shared **`locus-surreal-adapter`** crate.
- Dependency alignment: `locus-core-rs` 0.5.0, `locus-sdk` 0.3.0, `locus-surreal-adapter` 0.1.0.

## [0.2.2] - 2026-06-23

### Fixed

- Rebuilt against `locus-core-rs` **0.4.2** so `store` and query commands accept nodes with null semantic fields and read legacy Surreal rows written before the `NONE`-aware semantic write path.

### Changed

- Dependency alignment: `locus-core-rs` 0.4.2, `locus-sdk` 0.2.2.

## [0.2.1] - 2026-06-23

### Fixed

- Rebuilt against `locus-core-rs` **0.4.1** so `store` / rollup ingest aligns tag-index sync keys with persisted nodes (same fix as gateway/MCP for `indexed_tags` retrieval).

### Changed

- Dependency alignment: `locus-core-rs` 0.4.1, `locus-sdk` 0.2.1.

## [0.2.0] - 2026-06-23

### Added

- **`locus graph`** — SDK-backed memory graph export with session scope, tag filters, and link filters.
- **`locus evict`** — explicit node deletion with `--sync-key`, `--tags`, `--dry-run`, `--force`, and `--purge-session` (plus optional calibration/checkpoint cleanup on purge).

### Changed

- `Nodes` and `Context` commands accept semantic tag and link filter flags aligned with gateway/MCP transport parity.
- Wired `MemoryGraphService` and `MemoryEvictService` with semantic index support.

## [0.1.0] - 2026-05-09

### Added

- Initial SDK-backed CLI for calibrate, store, context, nodes, moods, and monthly rollup against in-memory or SurrealDB backends.
