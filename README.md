# Locus

[![Crates.io](https://img.shields.io/crates/v/locus-sdk.svg)](https://crates.io/crates/locus-sdk)
[![Documentation](https://docs.rs/locus-sdk/badge.svg)](https://docs.rs/locus-sdk)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

**Give agents structured memory that survives sessions and explains why it recalled what it did.** Locus is a Rust memory engine that stores validated memory nodes, ranks recall against state and query signals, and ships over MCP, HTTP/gRPC, a CLI, or in-process crates.

Say an assistant works with you across days and separate chats. Instead of stuffing raw transcripts into a prompt or guessing from flat vector hits, it stores typed memory nodes (**STTP**) tagged with state (**AVEC**) and recalls resonant context—with an explain trace of how each node ranked.

```text
Calibrate state → store validated STTP nodes → recall by state, text, or embeddings
```

## Give an agent memory (MCP + Docker)

The fastest way to give an assistant persistent memory is the stdio MCP image. Mount `/data` so state survives container restarts:

```bash
docker run --rm -i -v "$PWD/locus-data:/data" ghcr.io/entasislabs/locus-mcp:0.6.0
```

For a disposable smoke test without disk state, pass `-e LOCUS_MCP_IN_MEMORY=true`. Point your MCP client at the container and run the core loop: `calibrate_session` → `store_context` → `get_context` (plus `list_nodes`, `get_moods`, and `create_monthly_rollup`).

Full MCP setup, parser profiles, and storage options: **[locus-mcp/README.md](locus-mcp/README.md)**.

## Embed it in Rust (SDK)

Use `locus-sdk` when you want the same memory primitives in-process without a transport hop:

```bash
cargo add locus-sdk locus-core-rs
```

Build canonical nodes with `SttpDocumentBuilder` (no hand-crafted wire syntax), then query through `MemoryRecallService`, `MemoryFindService`, or `MemoryExplainService`:

```rust,no_run
use std::sync::Arc;
use locus_core_rs::{InMemoryNodeStore, NodeStore};
use locus_sdk::prelude::{MemoryRecallRequest, MemoryRecallService};

let store: Arc<dyn NodeStore> = Arc::new(InMemoryNodeStore::new());
let recall = MemoryRecallService::new(store);
let result = recall.execute(&MemoryRecallRequest::default()).await?;
```

Or run the workspace examples locally:

```bash
cargo run -p locus-sdk --example memory_composition
cargo run -p locus-sdk --example memory_reflex
```

Full primitive matrix, `SttpDocumentBuilder`, and `MemoryReflexService` guide: **[locus-sdk/README.md](locus-sdk/README.md)** and **[docs/sttp_document_builder.md](docs/sttp_document_builder.md)**.

## What you can build

| If you need to… | Locus supports… |
| --- | --- |
| Give an assistant persistent memory over stdio | **[locus-mcp](locus-mcp/README.md)** — 9 MCP tools with strict STTP validation, session calibration, and optional hybrid/embedding retrieval. |
| Embed memory primitives in a Rust app or agent loop | **[locus-sdk](locus-sdk/README.md)** — `memory_find`, `memory_recall`, `memory_explain`, `memory_aggregate`, `memory_transform`, `memory_schema`, and composition workflows. |
| Gate memory reads and writes on a System 1 event bus | **`MemoryReflexService`** in [locus-sdk](locus-sdk/README.md#reactive-memory) — turns a stimulus into a gated `locus.memory.*` bus envelope via `HttpSystem1` or offline `HeuristicSystem1` without opening a store. |
| Serve memory to non-Rust services | **[locus-gateway](locus-gateway/README.md)** — HTTP (`:8080`) and gRPC (`:8081`) host (`docker run --rm -p 8080:8080 -p 8081:8081 -v "$PWD/locus-data:/data" ghcr.io/entasislabs/locus-gateway:0.7.0`). |
| Run the same memory schema across storage targets | In-memory, **[SQLite](locus-sqlite-adapter/README.md)**, **[SurrealDB 4.1](locus-surreal-adapter)**, **[Cloudflare Durable Objects](locus-durable-object/README.md)**, and **[browser WASM](locus-wasm)** (bundled by [locus-web](locus-web)). |
| Inspect or script memory from a terminal | **[locus-cli](locus-cli/README.md)** — SDK-backed operator CLI (`cargo run -p locus-cli -- --help`). |

## What to know before deploying

- **Locus is sync-ready, not a sync policy engine.** Nodes carry deterministic sync keys and checkpoints, but your host decides authority, schedules, and conflict resolution.
- **Strict STTP validation is on by default.** Unstructured text does not land directly in the store; construct nodes with [SttpDocumentBuilder](docs/sttp_document_builder.md) or `build_content_from_text` so they pass `strict_typed_ir`.
- **SurrealDB 3.x → 4.x upgrades are one-way.** Existing native SurrealKV directories written by 3.x will not open until `SURREAL_EXPERIMENTAL_UPGRADE_FROM_3X=true`, which rewrites the directory in place. See [locus-surreal-adapter/CHANGELOG.md](locus-surreal-adapter/CHANGELOG.md).
- **One Durable Object equals one SQLite database.** Shard production traffic by store name (`env.LOCUS_STORE.getByName(...)`) instead of routing every tenant through a single global object.

## Where to go next

- **Run a host:** [locus-mcp](locus-mcp/README.md), [locus-gateway](locus-gateway/README.md), [locus-cli](locus-cli/README.md).
- **Build with the crates:** [locus-sdk](locus-sdk/README.md), [locus-core-rs](locus-core-rs/README.md), [STTP Document Builder](docs/sttp_document_builder.md), and the [STTP Typed IR Spec](docs/sttp_typed_ir_language_spec.md).
- **Operate and troubleshoot:** [Architecture](docs/architecture.md), [Deployment](docs/deployment.md), [Operations](docs/operations.md), [Troubleshooting](docs/troubleshooting.md), and the [docs index](docs/README.md).
- **Build, tags, and releases:** [Release process](docs/release.md), [Versioning](docs/versioning.md), and [Contributing](CONTRIBUTING.md).

Part of the Entasis stack alongside **[Stasis](https://github.com/EntasisLabs/stasis)** (durable background jobs) and **[Medousa](https://github.com/EntasisLabs/Medousa)**. Licensed under [Apache-2.0](LICENSE).
