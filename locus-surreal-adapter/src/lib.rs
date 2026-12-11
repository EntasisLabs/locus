//! SurrealDB connection adapter implementing [`locus_core_rs::SurrealDbClient`].
//!
//! Native hosts enable the `native` feature for embedded KV and HTTP transports.
//! Browser or WASM consumers should use `default-features = false` with the `wasm`
//! feature and connect to:
//! - `surrealkv://<name>` for persistent storage in the origin private file system
//! - `mem://` for in-memory embedded storage
//! - `ws://` / `wss://` for remote WebSocket servers
//!
//! `indxdb://<name>` is still accepted. SurrealDB 4 opens it with SurrealKV and
//! logs that the scheme is deprecated. In a browser, a persistent database has
//! to be opened from a dedicated worker. The first open of `surrealkv://<name>`
//! or `indxdb://<name>` copies an IndexedDB database of the same name into the
//! origin private file system and leaves the IndexedDB database in place.

mod client;
mod endpoint;

pub use client::RuntimeSurrealDbClient;
pub use endpoint::{effective_use_remote, is_embedded_endpoint, is_remote_endpoint};
