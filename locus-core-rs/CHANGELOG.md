# locus-core-rs Changelog

All notable changes specific to locus-core-rs are documented in this file.
For historical entries before this split, see ../CHANGELOG.md.

## [Unreleased]

## [0.5.3] - 2026-12-11

### Changed

- SurrealQL tag lookup no longer uses `HAVING` or `DISTINCT`, which SurrealDB 4 removed. Match-all counts are filtered in a subquery. Match-any and vocabulary queries group by the selected key. Limited tag queries order by `sync_key` before `LIMIT`.
- An omitted session id matches both `NONE` and JSON `NULL` in tag queries. SurrealDB 4 binds JSON null as `NULL`.

### Compatibility

- Function signatures are unchanged. These queries are the SurrealDB 4 form of the same tag lookup. `locus-surreal-adapter` 0.2.0 requires this core.

## [0.5.2] - 2026-10-23

### Changed

- Minimum `tokio` version is 1.53.3, so dependents cannot resolve the RUSTSEC-2026-0386 range.

## [0.5.1] - 2026-08-25

### Added

- **`SttpDocumentBuilder`** write path for strict canonical STTP nodes:
  - `SttpDocumentMetadata` seeds provenance + envelope
  - `SttpContentSlice` merges **top-level content keys only** (duplicate field names rejected)
  - `build()` finalizes metrics; `render_canonical()` emits four-layer wire text
  - Round-trip coverage through `TreeSitterValidator` + `StrictTypedIr`
- Design contract: [`docs/sttp_document_builder.md`](../docs/sttp_document_builder.md)

## [0.5.0] - 2026-08-22

### Added

- **WASM compilation support** for `wasm32-unknown-unknown` (in-memory stores, parsing, and services compile in browser targets).
- **`surreal-runtime` feature** gating filesystem-backed `SurrealDbRuntimeOptions::from_args()` (native hosts only).
- UUID `js` feature for browser-compatible v4 randomness.

### Changed

- `SurrealDbRuntimeOptions::from_args` is unavailable on `wasm32` targets without `surreal-runtime`.

## [0.4.2] - 2026-06-23

### Fixed

- **Semantic null handling**: `semantic_tags` and `semantic_links` now treat JSON/`STTP` `null` as absent instead of failing strict parse validation or SurrealDB row deserialization.
- SurrealDB create/update paths write `NONE` (not `NULL`) for absent semantic fields, matching existing optional-field semantics for embeddings and connector metadata.

### Tests

- Parser regression for `semantic_tags: null` and `semantic_links: null` in strict typed-IR profile.
- SurrealDB model/store tests for null semantic fields on read and `NONE` writes on upsert.

## [0.4.1] - 2026-06-23

### Fixed

- `StoreContextService` and `MonthlyRollupService` now sync `semantic_tag_index` rows using the **canonical sync key returned from upsert**, not the pre-persist parsed value (fixes `indexed_tags` pre-filter misses when ingest nodes have empty `sync_key`).

### Tests

- Added `locus-core-rs/tests/store_context_semantic_index_tests.rs` for canonical sync-key tag index alignment on ingest.

## [0.4.0] - 2026-06-23

### Added

- **Semantic tags and links on `SttpNode`**: parser support for `semantic_tags` and `semantic_links` in typed-IR and tolerant profiles; persisted on `temporal_node` in SurrealDB and in-memory stores.
- **`semantic_tag_index` table** and **`SemanticIndexStore`** contract with in-memory and SurrealDB implementations for per-tag vocabulary rows and optional tag embeddings.
- **Tag index sync on ingest**: `StoreContextService` and `MonthlyRollupService` diff and upsert tag rows after successful node writes.
- **Explicit node eviction primitives** on `NodeStore`:
  - `delete_nodes_async` — delete by `sync_key` and/or record `node_id` within a session scope, with dry-run preview.
  - `purge_session_async` — session-scoped bulk delete with optional tier filter; cascades `semantic_tag_index` rows; optional `calibration` and `sync_checkpoint` cleanup.
- Domain models: `SemanticLink`, `SemanticTagNodeRef`, `SemanticTagRecord`, `NodeDeleteRequest`, `NodeDeleteResult`, `SessionPurgeRequest`, and related status types.
- `derive_tenant_id_from_session` helper exported from `locus_core_rs::storage`.

### Changed

- STTP typed-IR language spec updated to **1.2.0-draft** with semantic tag/link vocabulary guidance (application policy; storage may denormalize indexes).
- SurrealDB schema migrations for `semantic_tag_index` indexes and eviction delete queries.
- Monthly rollup persistence now syncs semantic tag index rows for rollup output nodes.

### Fixed

- In-memory `delete_nodes_async` no longer deadlocks when applying deletes (read guard dropped before write lock).

### Tests

- Added `locus-core-rs/tests/node_evict_tests.rs` for delete-by-sync-key, delete-by-node-id, dry-run, and session purge.

## [0.3.0] - 2026-05-09
### Changed
- Updated `SttpNodeParser` to receive a `ParseProfile` for dynamic sttp node parsing
- Updated contract for `StoreContextService` to explicitly take a parser when created


## [0.2.1] - 2026-05-08

### Added

- Introduced `ParseProfile::StrictTypedIr` and wired store ingest to enforce typed-IR required properties at write time.
- Added session-scoped ingest retry controls in `StoreContextService` with cooldown policy defaults (more than 3 consecutive failures triggers a 120s cooldown window).
- Added structured ingest trace events (`[sttp_ingest_trace]`) across validator, parser, and store boundaries with profile, diagnostics, and retry-state context while keeping node content redacted.
- Added structured monthly rollup trace events (`[sttp_rollup_trace]`) for request scope, query results, no-source attribution, and persistence outcomes.

### Changed

- Replaced brittle regex-style strict extraction paths with structural object/key parsing in the STTP parser.
- Tightened strict typed-IR diagnostics to surface actionable reason codes/messages for missing keys, invalid enums, and invalid numerics.
- Corrected strict typed checks for nested prime fields so `provenance.prime.relevant_tier` and `provenance.prime.retrieval_budget` are validated inside the `prime` object, not at provenance top level.

### Tests

- Updated monthly rollup seeding test to assert store acceptance explicitly before rollup execution.
- Added monthly strict-typed regression coverage to ensure no false missing-key diagnostics for nested prime fields.
- Added parser regressions based on production model outputs:
	- JSON-wrapper node payload is rejected under strict typed IR with layer/strict diagnostics.
	- Shorthand layered payload is rejected under strict typed IR when required typed objects/properties are absent.

## [0.2.0] - 2026-05-03

### Added

- ContextQueryService now supports session-optional retrieval for true cross-session memory queries.
- New global retrieval APIs:
	- get_context_global_async(...)
	- get_context_hybrid_global_async(...)
- New scoped optional APIs:
	- get_context_scoped_async(session_id: Option<&str>, ...)
	- get_context_hybrid_scoped_async(session_id: Option<&str>, ...)
- When no session is provided, retrieval now ranks candidates across all sessions using resonance and optional hybrid semantic scoring.

### Changed

- Retrieval resonance scoring now uses full AVEC distance (stability, friction, logic, autonomy) instead of PSI-only distance.
- Hybrid scoring now blends semantic similarity with AVEC resonance (not PSI-only resonance).
- In-memory and SurrealDB store implementations now apply AVEC-first ranking consistently for scoped and global retrieval paths.

### Tests

- Added context_query_service_tests.rs coverage for:
	- mixed-session global retrieval
	- hybrid global retrieval preference by embedding match
	- backward-compatible scoped retrieval behavior

## [0.1.4] - 2026-04-14

### Fixed

- SurrealDB startup backfill now repairs legacy temporal_node rows that are missing persisted sync fields before tenant backfill writes.
- Legacy updated_at fallback order: existing updated_at -> timestamp -> current UTC.
- Legacy sync_key fallback for blank or missing rows: legacy:<node_id>.
- Prevents SCHEMAFULL write failures such as Expected datetime but found NONE when mutating legacy rows.
- Optional connector metadata and source metadata writes now use `NONE`-aware query paths instead of sending `NULL` to `option<object>` fields.

### Changed

- Crate version bumped to `0.1.4`.

## Historical Highlights

- 1.2.1 (2026-04-11): Added sync primitives, typed ConnectorMetadata envelopes, idempotent upserts, cursor-based change queries, and checkpoint persistence.
- 1.2.1 (2026-04-11): Confirmed backward-compatible reads for legacy rows missing sync_key, updated_at, and legacy tenant values.
