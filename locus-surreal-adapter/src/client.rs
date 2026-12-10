use anyhow::{Context, Result};
use async_trait::async_trait;
use locus_core_rs::storage::surrealdb::QueryParams;
use locus_core_rs::storage::{SurrealDbClient, SurrealDbRuntimeOptions};
use serde_json::Value;
use surrealdb::engine::any::{Any, connect};
use surrealdb::opt::Config;
use surrealdb::opt::auth::Root;
#[cfg(feature = "native")]
use tracing::{debug, error};

pub struct RuntimeSurrealDbClient {
    db: surrealdb::Surreal<Any>,
}

/// Open an endpoint, opting an embedded 3.x datastore into SurrealDB 4's
/// one-way upgrade when `SURREAL_EXPERIMENTAL_UPGRADE_FROM_3X` is `true` or `1`.
///
/// The embedded engine does not read that variable itself. A new datastore does
/// not need it. An existing SurrealKV directory written by 3.x is left unchanged
/// and the connection fails until the variable is set.
async fn open_database(endpoint: &str) -> surrealdb::Result<surrealdb::Surreal<Any>> {
    if experimental_upgrade_from_3x() {
        let config = Config::new().datastore_option("experimental_upgrade_from_3x", true);
        connect((endpoint.to_owned(), config)).await
    } else {
        connect(endpoint).await
    }
}

fn experimental_upgrade_from_3x() -> bool {
    std::env::var("SURREAL_EXPERIMENTAL_UPGRADE_FROM_3X")
        .ok()
        .is_some_and(env_flag_enabled)
}

fn env_flag_enabled(value: String) -> bool {
    let value = value.trim();
    value.eq_ignore_ascii_case("true") || value == "1"
}

impl RuntimeSurrealDbClient {
    pub async fn connect(
        runtime: &SurrealDbRuntimeOptions,
        user: Option<&str>,
        password: Option<&str>,
    ) -> Result<Self> {
        let use_remote =
            crate::endpoint::effective_use_remote(&runtime.endpoint, runtime.use_remote);

        let db = open_database(runtime.endpoint.as_str())
            .await
            .with_context(|| {
                format!(
                    "failed to connect to SurrealDB endpoint '{}'",
                    runtime.endpoint
                )
            })?;

        if use_remote {
            let username = user.filter(|v| !v.trim().is_empty()).unwrap_or("root");
            let password = password.filter(|v| !v.trim().is_empty()).unwrap_or("root");

            db.signin(Root {
                username: username.to_string(),
                password: password.to_string(),
            })
            .await
            .context("failed to authenticate against remote SurrealDB")?;
        } else if let (Some(username), Some(password)) = (
            user.filter(|v| !v.trim().is_empty()),
            password.filter(|v| !v.trim().is_empty()),
        ) {
            let _ = db
                .signin(Root {
                    username: username.to_string(),
                    password: password.to_string(),
                })
                .await;
        }

        db.use_ns(runtime.namespace.as_str())
            .use_db(runtime.database.as_str())
            .await
            .with_context(|| {
                format!(
                    "failed to select namespace '{}' and database '{}'",
                    runtime.namespace, runtime.database
                )
            })?;

        Ok(Self { db })
    }

    fn is_read_query(query: &str) -> bool {
        query
            .trim_start()
            .to_ascii_uppercase()
            .starts_with("SELECT")
    }
}

#[async_trait]
impl SurrealDbClient for RuntimeSurrealDbClient {
    async fn raw_query(&self, query: &str, parameters: QueryParams) -> Result<Vec<Value>> {
        #[cfg(feature = "native")]
        let operation = query
            .split_whitespace()
            .next()
            .unwrap_or("UNKNOWN")
            .to_ascii_uppercase();
        let is_read_query = Self::is_read_query(query);
        #[cfg(feature = "native")]
        let has_parameters = !parameters.is_empty();

        let response = if parameters.is_empty() {
            self.db.query(query).await?
        } else {
            self.db.query(query).bind(parameters).await?
        };

        let mut response = match response.check() {
            Ok(value) => value,
            Err(err) => {
                #[cfg(feature = "native")]
                error!(
                    operation = %operation,
                    read_query = is_read_query,
                    has_parameters,
                    error = %err,
                    "Surreal query failed"
                );
                return Err(err.into());
            }
        };

        #[cfg(feature = "native")]
        debug!(
            operation = %operation,
            read_query = is_read_query,
            has_parameters,
            "Surreal query succeeded"
        );

        if !is_read_query {
            return Ok(Vec::new());
        }

        if let Ok(rows) = response.take::<Vec<Value>>(0) {
            #[cfg(feature = "native")]
            debug!(operation = %operation, row_count = rows.len(), "Surreal read query returned rows");
            return Ok(rows);
        }

        if let Ok(Some(row)) = response.take::<Option<Value>>(0) {
            #[cfg(feature = "native")]
            debug!(operation = %operation, row_count = 1, "Surreal read query returned a single row");
            return Ok(vec![row]);
        }

        #[cfg(feature = "native")]
        debug!(operation = %operation, row_count = 0, "Surreal read query returned no rows");

        Ok(Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::env_flag_enabled;

    #[test]
    fn upgrade_flag_matches_the_server_parser() {
        assert!(env_flag_enabled("true".to_string()));
        assert!(env_flag_enabled("TRUE".to_string()));
        assert!(env_flag_enabled(" 1 ".to_string()));
        assert!(!env_flag_enabled("false".to_string()));
        assert!(!env_flag_enabled("0".to_string()));
        assert!(!env_flag_enabled("yes".to_string()));
        assert!(!env_flag_enabled(String::new()));
    }
}
