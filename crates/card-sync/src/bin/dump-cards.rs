//! `dump-cards` — dump every card from the Postgres DB to a JSONL file.
//! Each line is one JSON object containing the card's structured fields plus
//! all localizations keyed by language code.
//!
//! Run: `DATABASE_URL=postgres://… cargo run -p card-sync --bin dump-cards -- storage/cards.jsonl`

use std::collections::HashMap;
use std::io::{BufWriter, Write};

use anyhow::Context;
use sea_orm::Database;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let url = std::env::var("DATABASE_URL").context("DATABASE_URL must be set")?;
    let db = Database::connect(&url)
        .await
        .context("connect to Postgres")?;

    let mut rows = repo::card::list_all_with_localizations(&db)
        .await
        .context("load cards")?;
    rows.sort_by(|a, b| a.0.card_number.cmp(&b.0.card_number));

    let out_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "storage/cards.jsonl".to_string());

    // Create parent directory if it doesn't exist.
    if let Some(parent) = std::path::Path::new(&out_path).parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("create dir {}", parent.display()))?;
    }

    let file = std::fs::File::create(&out_path).with_context(|| format!("create {out_path}"))?;
    let mut writer = BufWriter::new(file);

    let count = rows.len();
    for (card, locs) in &rows {
        let colors: Vec<String> = serde_json::from_value(card.colors.clone()).unwrap_or_default();
        let dv: Vec<serde_json::Value> =
            serde_json::from_value(card.digivolve_requirements.clone()).unwrap_or_default();

        // Build localizations object keyed by language.
        // When multiple rows exist for the same language (alt-art parallels),
        // keep only the one with the smallest parallel_id (base print).
        let mut lang_map: HashMap<&str, &entity::card_localizations::Model> = HashMap::new();
        for loc in locs {
            let entry = lang_map.entry(loc.language.as_str()).or_insert(loc);
            if loc.parallel_id < entry.parallel_id {
                *entry = loc;
            }
        }

        // Sort by language for stable output.
        let mut lang_entries: Vec<(&str, &entity::card_localizations::Model)> =
            lang_map.into_iter().collect();
        lang_entries.sort_by_key(|(lang, _)| *lang);

        let mut localizations = serde_json::Map::new();
        for (lang, loc) in lang_entries {
            let digi_types: Vec<String> =
                serde_json::from_value(loc.digi_types.clone()).unwrap_or_default();
            localizations.insert(
                lang.to_string(),
                serde_json::json!({
                    "name": loc.name,
                    "effect": loc.effect,
                    "inherited_effect": loc.inherited_effect,
                    "security_effect": loc.security_effect,
                    "digi_types": digi_types,
                    "rarity": loc.rarity,
                }),
            );
        }

        let obj = serde_json::json!({
            "card_number": card.card_number,
            "card_type": card.card_type,
            "colors": colors,
            "level": card.level,
            "dp": card.dp,
            "play_cost": card.play_cost,
            "attribute": card.attribute,
            "form": card.form,
            "digivolve_requirements": dv,
            "localizations": localizations,
        });

        writer
            .write_all(serde_json::to_string(&obj)?.as_bytes())
            .context("write line")?;
        writer.write_all(b"\n").context("write newline")?;
    }

    writer.flush().context("flush output")?;
    eprintln!("{count} cards written to {out_path}");
    Ok(())
}
