//! Reproduce the Locus homepage demo from the workspace root:
//! cargo run --locked -q -p locus-sdk --no-default-features --example compression_walkthrough
use std::sync::Arc;

use anyhow::{Result, ensure};
use chrono::{TimeZone, Utc};
use locus_core_rs::{
    InMemoryNodeStore, StoreContextService, SttpContentSlice, SttpDocumentBuilder,
    SttpDocumentMetadata, SttpNodeParser, TreeSitterValidator,
};
use locus_sdk::prelude::{
    FallbackPolicy, ManualCompressionRequest, ManualCompressionService, MemoryCompositionService,
    MemoryExplainResponseDto, MemoryRecallRequest, MemoryScoring,
};
use serde_json::json;

const NOTES: [&str; 5] = [
    "We reproduced a timeout while importing the archive",
    "An incomplete record made it into the search index",
    "Reject malformed payloads before storage to prevent partial writes",
    "We added a regression test for malformed payloads",
    "The import now reports rejected payloads in the log",
];
const QUERY: &str = "malformed payloads";

#[tokio::main]
async fn main() -> Result<()> {
    let compressor = ManualCompressionService::new();
    let text = NOTES.join(". ");
    // These are example point budgets, not built-in rollup policies. Each
    // pass sees exactly the same input. Only the last pass is persisted.
    let mut passes = Vec::new();
    let mut selected = Vec::new();
    for (tier, max_points) in [("daily", 3), ("weekly", 2), ("monthly", 1)] {
        let result = compressor.execute(&ManualCompressionRequest {
            text: text.clone(),
            max_points,
            max_anchors: 2,
            ..Default::default()
        });
        selected = result.key_points;
        ensure!(selected.len() == max_points);
        ensure!(selected.iter().all(|point| NOTES.contains(&point.as_str())));
        passes.push(json!({ "tier": tier, "points": selected }));
    }

    ensure!(
        selected == [NOTES[2]],
        "expected the validation rule to survive"
    );
    let session = "import-review";
    let metadata = SttpDocumentMetadata::new(session)
        .with_timestamp(Utc.with_ymd_and_hms(2026, 4, 30, 12, 0, 0).unwrap())
        .with_context_summary("Import review")
        .with_tier("monthly");
    let content = SttpContentSlice::new().field("decision", 1.0, json!(selected[0]))?;
    let node = SttpDocumentBuilder::new(metadata)
        .merge(content)?
        .build()?
        .render_canonical();
    let parser = SttpNodeParser::new();
    let parsed = parser.try_parse_strict_typed_ir(&node, session);
    ensure!(parsed.success, "STTP parse failed: {:?}", parsed.error);
    let store = Arc::new(InMemoryNodeStore::new());
    let writer =
        StoreContextService::new(store.clone(), Arc::new(TreeSitterValidator::new()), parser);
    let saved = writer.store_async(&node, session).await;
    ensure!(saved.valid, "Rejected node: {saved:?}");
    let result = MemoryCompositionService::new(store)
        .recall_with_explain(&MemoryRecallRequest {
            scoring: MemoryScoring {
                fallback_policy: FallbackPolicy::Always,
                ..Default::default()
            },
            query_text: Some(QUERY.to_owned()),
            ..Default::default()
        })
        .await?;
    ensure!(result.recall.nodes.len() == 1 && result.recall.nodes[0].raw == node);
    let trace = MemoryExplainResponseDto::from(result.explain);
    let fixture = json!({
        "notes": NOTES, "passes": passes, "query": QUERY, "node": node,
        "retrieved": result.recall.retrieved, "explain": trace,
    });
    println!("{}", serde_json::to_string_pretty(&fixture)?);
    Ok(())
}
