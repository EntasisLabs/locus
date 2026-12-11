# locus-gateway Changelog

All notable changes specific to locus-gateway are documented in this file.
For historical entries before this split, see ../CHANGELOG.md.

## [Unreleased]

## [0.7.0] - 2026-12-11

### Changed

- Embedded SurrealDB is 4.1.0 through `locus-surreal-adapter` 0.2.0 and `locus-core-rs` 0.5.3.
- Dependency alignment: `locus-core-rs` 0.5.3 and `locus-surreal-adapter` 0.2.0. `locus-sdk` 0.5.1 and `locus-sqlite-adapter` 0.1.0 are unchanged.
- No new HTTP or gRPC route.

### Migration

- A native SurrealKV directory written by SurrealDB 3.x does not open until `SURREAL_EXPERIMENTAL_UPGRADE_FROM_3X` is `true` or `1`. That upgrade rewrites the directory and cannot be opened by SurrealDB 3.x afterward. A new directory does not need the variable. SQLite and in-memory storage are unchanged.

## [0.6.0] - 2026-10-13

### Added

- SQLite file storage via `LOCUS_GATEWAY_BACKEND=sqlite` and `LOCUS_GATEWAY_SQLITE_PATH` (default `data/locus-gateway.sqlite`).

### Changed

- Dependency alignment: `locus-sqlite-adapter` 0.1.0. `locus-core-rs` 0.5.1, `locus-sdk` 0.5.0, and `locus-surreal-adapter` 0.1.1 are unchanged.

## [0.5.1] - 2026-09-26

### Changed

- Dependency alignment: `locus-sdk` 0.5.0. `locus-core-rs` 0.5.1 and `locus-surreal-adapter` 0.1.1 are unchanged.
- No new HTTP or gRPC route. The SDK memory reflex stays on the library surface.

## [0.5.0] - 2026-09-22

### Changed

- HTTP and gRPC `get_context` use `fallback_policy=on_empty` so a natural-language `query_text` can outrank pure AVEC resonance. Single-token text still does not replace a non-empty resonance or hybrid result. This replaces the previous host default of `never`.
- Dependency alignment: `locus-core-rs` 0.5.1, `locus-sdk` 0.4.0, `locus-surreal-adapter` 0.1.1.

### Parity

- A single-token `query_text` still does not replace a non-empty resonance or hybrid result.
- Multi-word `query_text` follows `locus-sdk` 0.4.0 term overlap. Callers who depended on `never` (question text ignored unless an embedding was supplied) should expect term hits to lead the result list.

## [0.4.1] - 2026-08-25

### Changed

- Dependency alignment: `locus-core-rs` 0.5.1, `locus-sdk` 0.3.1, `locus-surreal-adapter` 0.1.1.

## [0.4.0] - 2026-08-22

### Added

- Shared **`locus-surreal-adapter`** crate for SurrealDB client wiring (replaces in-crate `RuntimeSurrealDbClient`).

### Changed

- SurrealDB connection logic moved to `locus-surreal-adapter` with `native` feature profile.
- Dependency alignment: `locus-core-rs` 0.5.0, `locus-sdk` 0.3.0, `locus-surreal-adapter` 0.1.0.

## [0.3.2] - 2026-06-23

### Fixed

- Rebuilt against `locus-core-rs` **0.4.2** so store/query paths accept nodes with `semantic_tags: null` / `semantic_links: null` and read legacy Surreal rows that stored JSON `NULL` for absent semantic fields.

### Changed

- Dependency alignment: `locus-core-rs` 0.4.2, `locus-sdk` 0.2.2.

## [0.3.1] - 2026-06-23

### Fixed

- Rebuilt against `locus-core-rs` **0.4.1** so `POST /store` (and rollup ingest) write `semantic_tag_index` rows under the same sync key as persisted nodes — fixes `indexed_tags` / tag-filter retrieval misses after store.

### Changed

- Dependency alignment: `locus-core-rs` 0.4.1, `locus-sdk` 0.2.1.

## [0.3.0] - 2026-06-23

### Added

- **Semantic retrieval filters** on context, list-nodes, and graph endpoints: `semanticTags`, `tagsContains`, `linkRel`, `linkTarget`, `linksToRef`, `tagPrefix`, `hasSemanticLinks`, and `gamma` (hybrid tag weight).
- **`GET /api/v1/graph`** (+ aliases `/api/graph`, `/graph`) — memory graph with session topology, lineage, and semantic edges.
- **`POST /api/v1/evict`** (+ aliases `/api/evict`, `/evict`) — explicit node eviction with dry-run, force, filter-based delete, and session purge.
- gRPC/proto fields for `semantic_tags` and `semantic_links` on node payloads.
- App state wiring for `SemanticIndexStore` across find, recall, graph, transform, and evict services.

### Changed

- Refactored gateway structure to reduce `main.rs` responsibilities and improve single-focus iteration:
	- extracted startup/state composition and CORS parsing to `src/orchestration.rs`
	- extracted gateway configuration models to `src/gateway_args.rs`
	- extracted app state wiring to `src/app_state.rs`
	- extracted HTTP request/response DTOs to `src/http_models.rs`
	- extracted embedding + AVEC provider logic to `src/providers.rs`
	- extracted tenant scoping/normalization helpers to `src/tenant.rs`
- Introduced a thin entrypoint design:
	- `src/main.rs` now acts as composition root and delegates runtime execution
	- runtime transport implementation moved to `src/gateway.rs` via `gateway::run()`
- Added embedding-focused retrieval endpoint for hybrid RAG + AVEC vector queries:
	- `POST /api/v1/context/embeddings`
	- aliases: `POST /api/context/embeddings`, `POST /context/embeddings`
- Added gRPC parity for embedding-focused retrieval: `GetEmbeddingContext`.
- Added Resonantia BYO Node Store compatibility aliases for HTTP endpoints.
- Added BYO CORS support and tenant header aliases.
- Updated Node Store HTTP response compatibility (`syncKey`, `syntheticId`, `duplicateSkipped`, `upsertStatus`).
- Added BYO session rename endpoint: `POST /api/v1/session/rename` (+ aliases).
- Dependency alignment: `locus-core-rs` 0.4.0, `locus-sdk` 0.2.0.

### Tests

- HTTP roundtrip coverage for evict dry-run and apply paths.

## [0.2.0] - 2026-06-09

### Added

- Initial gateway release with HTTP/gRPC transport, in-memory and SurrealDB backends, and SDK-backed memory services.

## [1.2.3] - 2026-04-14

### Changed

- Clarified backend selection behavior in documentation and troubleshooting.
- Added explicit guidance that --remote or --surreal-remote-endpoint do not switch the backend by themselves.
- Documented that --backend surreal (or LOCUS_GATEWAY_BACKEND=surreal) is required to read/write SurrealDB data.
- Added explicit query outcome logging in the runtime Surreal client for success/failure visibility across read and mutation operations.
- Crate and default image tag references updated to `1.2.3`.

## Historical Highlights

- 2026-04-12: Documented and validated default backend behavior (`in-memory`) for `/api/v1/nodes` troubleshooting.
- 2026-04-12: Added explicit startup guidance for Surreal mode activation via `--backend surreal` or `LOCUS_GATEWAY_BACKEND=surreal`.
