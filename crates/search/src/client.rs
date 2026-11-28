//! The Meilisearch client bound to the `cards` index: **query** + index
//! management, plus the **(re)build** path ([`SearchClient::reindex`]) that
//! reads the card store via `repo`. `api` only calls these methods.

use meilisearch_sdk::client::Client;
use meilisearch_sdk::settings::Settings;
use std::collections::BTreeMap;

use entity::{card_localizations, cards};
use repo::{RepoError, UnitOfWork};

use crate::filter::build_filter;
use crate::model::{ArtImage, Localized, SearchDoc, SearchPage, SearchParams};

const INDEX: &str = "cards";

/// Errors from the search layer.
#[derive(Debug, thiserror::Error)]
pub enum SearchError {
    #[error("meilisearch error: {0}")]
    Meili(#[from] meilisearch_sdk::errors::Error),
}

/// Errors from a reindex run: reading the card store (`Repo`) or writing
/// Meilisearch (`Search`).
#[derive(Debug, thiserror::Error)]
pub enum ReindexError {
    #[error(transparent)]
    Repo(#[from] RepoError),
    #[error(transparent)]
    Search(#[from] SearchError),
}

/// Thin Meilisearch client bound to the `cards` index.
#[derive(Clone)]
pub struct SearchClient {
    client: Client,
}

impl SearchClient {
    /// Connect to Meilisearch.
    pub fn connect(url: &str, master_key: Option<&str>) -> Result<Self, SearchError> {
        let client = Client::new(url, master_key)?;
        Ok(Self { client })
    }

    /// Liveness check.
    pub async fn health(&self) -> Result<(), SearchError> {
        self.client.health().await?;
        Ok(())
    }

    /// Enqueue index settings (searchable / filterable / sortable). Idempotent.
    pub async fn ensure_settings(&self) -> Result<(), SearchError> {
        let settings = Settings::new()
            // Number fields FIRST: a card-number hit must outrank the same tokens
            // scattered through effect text (Meilisearch's attribute ranking rule).
            .with_searchable_attributes(["card_number", "number_text", "search_text"])
            .with_filterable_attributes([
                "colors",
                "card_type",
                "attribute",
                "form",
                "level",
                "dp",
                "play_cost",
                "rarity",
            ])
            .with_sortable_attributes(["card_number", "level", "dp", "play_cost"]);
        self.client.index(INDEX).set_settings(&settings).await?;
        Ok(())
    }

    /// Enqueue deletion of all documents so removed cards do not linger after reindex.
    pub async fn clear(&self) -> Result<(), SearchError> {
        self.client.index(INDEX).delete_all_documents().await?;
        Ok(())
    }

    /// Enqueue document additions or replacements (keyed on `id`).
    pub async fn replace_docs(&self, docs: &[SearchDoc]) -> Result<(), SearchError> {
        self.client
            .index(INDEX)
            .add_or_replace(docs, Some("id"))
            .await?;
        Ok(())
    }

    /// Search the `cards` index (language-agnostic).
    pub async fn search(&self, params: &SearchParams) -> Result<SearchPage, SearchError> {
        let index = self.client.index(INDEX);
        let filter = build_filter(params);
        let limit = params.limit.clamp(1, 100) as usize;
        let offset = params.page.saturating_sub(1) as usize * limit;

        let mut query = index.search();
        query.with_limit(limit).with_offset(offset);
        if !filter.is_empty() {
            query.with_filter(&filter);
        }
        if let Some(q) = &params.q {
            query.with_query(q);
        }
        let sort_spec;
        if let Some(sort) = &params.sort {
            sort_spec = [sort.as_str()];
            query.with_sort(&sort_spec);
        }

        let results = query.execute::<SearchDoc>().await?;
        Ok(SearchPage {
            hits: results.hits.into_iter().map(|h| h.result).collect(),
            total: results.estimated_total_hits.unwrap_or(0),
            page: params.page.max(1),
            limit: limit as u32,
        })
    }

    /// Read every card + its localizations from `uow` and (re)index **one
    /// document per card**, carrying all languages. Idempotent. This is the
    /// **write** half of the subsystem; `api` only calls it (never owns it).
    /// Returns the queued count; Meilisearch tasks report eventual success or failure.
    pub async fn reindex(&self, uow: &UnitOfWork) -> Result<usize, ReindexError> {
        self.ensure_settings().await?;
        // Clear first so docs from removed cards / an old schema don't linger.
        self.clear().await?;
        let rows = uow.card_repo().list_all_with_localizations().await?;

        let docs: Vec<SearchDoc> = rows.iter().map(|(card, locs)| to_doc(card, locs)).collect();

        for chunk in docs.chunks(1000) {
            self.replace_docs(chunk).await?;
        }
        Ok(docs.len())
    }
}

/// Build one search document (carrying every language) from a card row + its
/// localizations.
fn to_doc(card: &cards::Model, locs: &[card_localizations::Model]) -> SearchDoc {
    let mut search_parts: Vec<String> = Vec::new();
    // Group every print by language (sorted by parallel_id within each).
    let mut by_lang: BTreeMap<String, Vec<&card_localizations::Model>> = BTreeMap::new();

    for l in locs {
        search_parts.push(l.name.clone());
        for e in [&l.effect, &l.inherited_effect, &l.security_effect]
            .into_iter()
            .flatten()
        {
            search_parts.push(e.clone());
        }
        by_lang.entry(l.language.clone()).or_default().push(l);
    }
    for prints in by_lang.values_mut() {
        prints.sort_by_key(|l| l.parallel_id);
    }

    let langs: BTreeMap<String, Localized> = by_lang
        .iter()
        .map(|(lang, prints)| {
            // Display reflects the base print (lowest parallel_id, i.e. first).
            let base = prints[0];
            (
                lang.clone(),
                Localized {
                    name: base.name.clone(),
                    effect: base.effect.clone(),
                    inherited_effect: base.inherited_effect.clone(),
                    security_effect: base.security_effect.clone(),
                    digi_types: json_strings(&base.digi_types),
                    image_path: base.image_path.clone(),
                    arts: prints
                        .iter()
                        .map(|p| ArtImage {
                            parallel_id: p.parallel_id,
                            image_path: p.image_path.clone(),
                            rarity: p.rarity.clone(),
                        })
                        .collect(),
                },
            )
        })
        .collect();

    // Rarity facet: the base print's rarity, preferring English.
    let rarity = langs
        .get("en")
        .or_else(|| langs.values().next())
        .and_then(|l| l.arts.first())
        .and_then(|a| a.rarity.clone());

    SearchDoc {
        id: card.card_number.clone(),
        card_number: card.card_number.clone(),
        colors: json_strings(&card.colors),
        card_type: card.card_type.clone(),
        level: card.level,
        dp: card.dp,
        play_cost: card.play_cost,
        attribute: card.attribute.clone(),
        form: card.form.clone(),
        rarity,
        number_text: number_variants(&card.card_number),
        search_text: search_parts.join(" "),
        langs,
    }
}

/// Searchable variants of a card number. "EX12-009" →
/// "EX12-009 EX12-9 EX12-09 EX129 EX1209 EX12009": every zero-padding width a
/// player might type (bare / 2 / 3), hyphenated and glued. The hyphen and a
/// space tokenize identically, so these cover "ex12 9", "ex12-09", "ex129", …
/// Non-conforming numbers fall back to the number itself (fail-open).
fn number_variants(number: &str) -> String {
    let Some((prefix, digits)) = number.rsplit_once('-') else {
        return number.to_string();
    };
    if prefix.is_empty() || digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return number.to_string();
    }
    let bare = digits.trim_start_matches('0');
    let bare = if bare.is_empty() { "0" } else { bare };
    let mut variants: Vec<String> = Vec::new();
    for width in [bare.len(), 2, 3] {
        let padded = format!("{bare:0>width$}");
        for v in [format!("{prefix}-{padded}"), format!("{prefix}{padded}")] {
            if !variants.contains(&v) {
                variants.push(v);
            }
        }
    }
    variants.join(" ")
}

/// A JSONB array column to `Vec<String>` (empty on mismatch).
fn json_strings(v: &serde_json::Value) -> Vec<String> {
    serde_json::from_value(v.clone()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    #[tokio::test]
    async fn retained_sdk_client_preserves_gzip_and_authorization() {
        use tokio::{
            io::{AsyncReadExt, AsyncWriteExt},
            net::TcpListener,
        };
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let task = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                request.push(socket.read_u8().await.unwrap());
                assert!(request.len() < 16384);
            }
            let body = include_bytes!("../tests/fixtures/health.json.gz");
            socket.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).as_bytes()).await.unwrap();
            socket.write_all(body).await.unwrap();
            socket.shutdown().await.unwrap();
            String::from_utf8(request).unwrap()
        });
        super::SearchClient::connect(&url, Some("transport-test-key"))
            .unwrap()
            .health()
            .await
            .unwrap();
        let request = task.await.unwrap().to_ascii_lowercase();
        assert!(request.starts_with("get /health "));
        assert!(request.contains("accept-encoding: gzip\r\n"));
        assert!(request.contains("authorization: bearer transport-test-key\r\n"));
    }

    use super::number_variants;

    #[test]
    fn three_digit_numbers_get_all_paddings() {
        assert_eq!(
            number_variants("EX12-009"),
            "EX12-9 EX129 EX12-09 EX1209 EX12-009 EX12009"
        );
    }

    #[test]
    fn two_digit_st_numbers_work_too() {
        assert_eq!(
            number_variants("ST1-07"),
            "ST1-7 ST17 ST1-07 ST107 ST1-007 ST1007"
        );
    }

    #[test]
    fn no_leading_zero_dedupes() {
        // bare width == 2 → the width-2 pass duplicates and is dropped.
        assert_eq!(
            number_variants("EX12-034"),
            "EX12-34 EX1234 EX12-034 EX12034"
        );
    }

    #[test]
    fn all_zero_digits_survive() {
        assert_eq!(number_variants("X-000"), "X-0 X0 X-00 X00 X-000 X000");
    }

    #[test]
    fn non_conforming_numbers_fail_open() {
        assert_eq!(number_variants("PROMO"), "PROMO");
        assert_eq!(number_variants("EX12-0A9"), "EX12-0A9");
        assert_eq!(number_variants("-009"), "-009");
        assert_eq!(number_variants("EX12-"), "EX12-");
    }
}
