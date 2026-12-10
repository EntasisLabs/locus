use std::collections::BTreeMap;

use locus_core_rs::storage::surrealdb::raw_queries::{self, find_sync_keys_by_tags_query};
use locus_core_rs::storage::{QueryParams, SurrealDbClient, SurrealDbRuntimeOptions};
use locus_surreal_adapter::RuntimeSurrealDbClient;
use serde_json::{Value, json};

fn runtime() -> SurrealDbRuntimeOptions {
    SurrealDbRuntimeOptions {
        root_dir: String::new(),
        use_remote: false,
        endpoint: "mem://".to_string(),
        namespace: "entasis".to_string(),
        database: "locus".to_string(),
    }
}

fn params(entries: &[(&str, Value)]) -> QueryParams {
    entries
        .iter()
        .map(|(key, value)| ((*key).to_string(), value.clone()))
        .collect::<BTreeMap<_, _>>()
}

#[tokio::test]
async fn surreal_4_preserves_json_numbers_and_orders_limited_tag_keys() {
    let client = RuntimeSurrealDbClient::connect(&runtime(), None, None)
        .await
        .expect("connect to mem://");

    client
        .raw_query(raw_queries::INIT_SCHEMA_QUERY, QueryParams::new())
        .await
        .expect("schema accepted by SurrealDB 4.1.0");

    client
        .raw_query(
            r#"
            DEFINE TABLE IF NOT EXISTS shape_probe SCHEMAFULL;
            DEFINE FIELD IF NOT EXISTS n ON shape_probe TYPE int;
            DEFINE FIELD IF NOT EXISTS f ON shape_probe TYPE float;
            DEFINE FIELD IF NOT EXISTS t ON shape_probe TYPE datetime;
            DEFINE FIELD IF NOT EXISTS embedding ON shape_probe TYPE option<array<float>>;
            CREATE shape_probe SET
                n = $n,
                f = $f,
                t = <datetime>$t,
                embedding = $embedding;
            "#,
            params(&[
                ("n", json!(7)),
                ("f", json!(0.1)),
                ("t", json!("2026-03-05T06:30:00Z")),
                ("embedding", json!([0.25, 0.5])),
            ]),
        )
        .await
        .expect("insert shape probe");

    let rows = client
        .raw_query(
            r#"
            SELECT
                n AS N,
                f AS F,
                t AS T,
                embedding AS Embedding,
                (math::abs(0.5 - 0.25) / 4.0) AS ResonanceDelta
            FROM shape_probe;
            "#,
            QueryParams::new(),
        )
        .await
        .expect("select shape probe");
    assert_eq!(rows.len(), 1, "{rows:?}");
    let row = &rows[0];

    assert_eq!(row["N"], json!(7), "int field became {row:?}");
    let float_field = row["F"]
        .as_f64()
        .expect("float field should stay a JSON number");
    assert!(
        (float_field - 0.1).abs() < 1e-6,
        "float 0.1 round-tripped as {float_field}"
    );
    let timestamp = row["T"]
        .as_str()
        .expect("datetime should stay a JSON string");
    assert!(
        timestamp.starts_with("2026-03-05T06:30:00"),
        "datetime shape was {timestamp}"
    );
    let embedding = row["Embedding"]
        .as_array()
        .expect("embedding should stay a JSON array");
    assert!(
        embedding.iter().all(|value| value.as_f64().is_some()),
        "embedding components became {embedding:?}"
    );
    let delta = row["ResonanceDelta"]
        .as_f64()
        .expect("computed float should stay a JSON number");
    assert!((delta - 0.0625).abs() < 1e-9, "resonance delta was {delta}");

    for (sync_key, tag) in [
        ("m", "alpha"),
        ("m", "beta"),
        ("a", "alpha"),
        ("a", "beta"),
        ("z", "alpha"),
    ] {
        client
            .raw_query(
                r#"
                CREATE semantic_tag_index SET
                    tenant_id = "tenant",
                    session_id = "session",
                    node_id = "node",
                    sync_key = $sync_key,
                    tag = $tag,
                    updated_at = <datetime>"2026-01-01T00:00:00Z";
                "#,
                params(&[("sync_key", json!(sync_key)), ("tag", json!(tag))]),
            )
            .await
            .unwrap_or_else(|err| panic!("insert {sync_key}/{tag}: {err}"));
    }

    let match_all = client
        .raw_query(
            &find_sync_keys_by_tags_query(true),
            params(&[
                ("tenant_id", json!("tenant")),
                ("tags", json!(["alpha", "beta"])),
                ("session_id", Value::Null),
                ("limit", json!(1)),
            ]),
        )
        .await
        .expect("match-all tag query");
    let match_all_keys = sync_keys(&match_all);
    assert_eq!(
        match_all_keys,
        vec!["a".to_string()],
        "LIMIT without a stable order would not prefer the first sync key"
    );

    let match_any = client
        .raw_query(
            &find_sync_keys_by_tags_query(false),
            params(&[
                ("tenant_id", json!("tenant")),
                ("tags", json!(["alpha"])),
                ("session_id", Value::Null),
                ("limit", json!(2)),
            ]),
        )
        .await
        .expect("match-any tag query");
    assert_eq!(
        sync_keys(&match_any),
        vec!["a".to_string(), "m".to_string()]
    );

    let vocabulary = client
        .raw_query(
            &raw_queries::find_tags_vocabulary_query("tenant_id = $tenant_id", 1),
            params(&[("tenant_id", json!("tenant"))]),
        )
        .await
        .expect("tag vocabulary");
    let tags: Vec<_> = vocabulary
        .iter()
        .map(|row| row["Tag"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(tags, vec!["alpha".to_string()]);
}

fn sync_keys(rows: &[Value]) -> Vec<String> {
    rows.iter()
        .map(|row| {
            row.get("SyncKey")
                .and_then(Value::as_str)
                .unwrap_or_else(|| panic!("row missing SyncKey: {row}"))
                .to_string()
        })
        .collect()
}
