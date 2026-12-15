# locus-sqlite-adapter Changelog

All notable changes to `locus-sqlite-adapter` are documented in this file.

The format is based on Keep a Changelog, and this project adheres to Semantic Versioning.

## [Unreleased]

## [0.1.1] - 2026-12-15

### Changed

- `rusqlite` 0.37 → 0.43. That line links `libsqlite3-sys` 0.40.0 (RUSTSEC-2026-0459, patched in >=0.39). `rusqlite` 0.44 needs `libsqlite3-sys` ^0.41, which sqlx-sqlite 0.9.1 still rejects, so 0.43 is the newest shared sqlite.
- Requires `locus-core-rs` 0.5.3, which is already on crates.io. This release does not change `locus-core-rs`.

## [0.1.0] - 2026-10-13

### Added

- Initial release of the SQLite `NodeStore` and `SemanticIndexStore` for file-backed Locus hosts.
- Schema mirrors `temporal_node`, `calibration`, `sync_checkpoint`, and `semantic_tag_index`.

### Changed

- Depends on `locus-core-rs` 0.5.1. Core, `locus-sdk`, and `locus-surreal-adapter` are not part of this release.
