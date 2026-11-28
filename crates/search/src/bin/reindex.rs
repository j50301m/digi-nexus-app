//! Rebuild the Meilisearch `cards` index from Postgres.
//!
//! `cargo run -p search --bin reindex` (needs `DATABASE_URL` + Meilisearch).

use anyhow::{Context, Result};
use sea_orm::Database;
use search::SearchClient;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,sqlx=warn".into()),
        )
        .init();

    let cfg = config::AppConfig::init();
    let db = Database::connect(&cfg.database_url)
        .await
        .context("connecting to Postgres")?;
    let uow = repo::UnitOfWork::new(db);
    let search = SearchClient::connect(&cfg.meili_url, cfg.meili_key())
        .context("connecting to Meilisearch")?;

    let n = search.reindex(&uow).await?;
    tracing::info!("queued {n} documents for indexing");
    Ok(())
}
