use std::time::Duration;

use anyhow::{Result, bail};
use card_sync::sync::{self, Summary, SyncOptions};
use clap::Parser;
use domain::Language;

/// Crawl official Digimon card data into Postgres.
#[derive(Parser, Debug)]
#[command(name = "card-sync")]
struct Cli {
    /// Language to crawl: `en`, `ja`, `zh-Hant`, `zh-Hans`, or `all`.
    #[arg(long, default_value = "en")]
    lang: String,

    /// Limit to specific sets (repeatable). Either a raw site category id (`503038`) or a
    /// set code (`BT14`, `EX3`, `ST22`) matched against the site's set names. Empty = all.
    #[arg(long = "set")]
    sets: Vec<String>,

    /// Cap the number of sets processed (for a quick run).
    #[arg(long)]
    limit: Option<usize>,

    /// Skip image downloads (data only).
    #[arg(long)]
    skip_images: bool,

    /// Cap total image downloads (for a quick / polite run).
    #[arg(long)]
    max_images: Option<usize>,

    /// Delay between HTTP requests, in milliseconds (politeness).
    #[arg(long, default_value_t = 500)]
    delay_ms: u64,
}

fn languages(spec: &str) -> Option<Vec<Language>> {
    Some(match spec {
        "en" => vec![Language::En],
        "ja" => vec![Language::Ja],
        "zh-Hant" => vec![Language::ZhHant],
        "zh-Hans" => vec![Language::ZhHans],
        "all" => vec![
            Language::En,
            Language::Ja,
            Language::ZhHant,
            Language::ZhHans,
        ],
        _ => return None,
    })
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,sqlx=warn".into()),
        )
        .init();

    let cli = Cli::parse();
    let cfg = config::AppConfig::init();
    let Some(langs) = languages(&cli.lang) else {
        bail!(
            "--lang must be one of: en, ja, zh-Hant, all (got {:?})",
            cli.lang
        );
    };

    let mut total = Summary::default();
    for lang in langs {
        tracing::info!("=== crawling {} ===", lang.code());
        let s = sync::run(SyncOptions {
            database_url: cfg.database_url.clone(),
            storage_dir: cfg.storage_dir.clone().into(),
            language: lang,
            only_sets: cli.sets.clone(),
            limit_sets: cli.limit,
            skip_images: cli.skip_images,
            max_images: cli.max_images,
            delay: Duration::from_millis(cli.delay_ms),
        })
        .await?;
        total.sets += s.sets;
        total.cards += s.cards;
        total.images += s.images;
        total.failures += s.failures;
        total.defined_by_unmarked.extend(s.defined_by_unmarked);
        total.skipped_no_core.extend(s.skipped_no_core);
        total.disagreements.extend(s.disagreements);
        total.overrides_applied.extend(s.overrides_applied);
        total.overrides_in_doubt.extend(s.overrides_in_doubt);
    }

    tracing::info!(
        "done: {} sets, {} cards, {} images, {} failures; {} card(s) defined by an unmarked \
         face, {} with no unmarked face at all, {} field(s) where a card's own faces disagree",
        total.sets,
        total.cards,
        total.images,
        total.failures,
        total.defined_by_unmarked.len(),
        total.skipped_no_core.len(),
        total.disagreements.len(),
    );
    if total.failures > 0 {
        bail!(
            "{} set(s) failed; existing data was preserved",
            total.failures
        );
    }
    Ok(())
}
