//! Search data types: the indexed document, its per-language display data, and
//! the query parameters / result page. All language-agnostic (one doc per card,
//! carrying every language).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One alt-art print's image for a language (used to expand results).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtImage {
    pub parallel_id: i32,
    pub image_path: Option<String>,
    pub rarity: Option<String>,
}

/// One language's display data for a card. `image_path`/`name`/effects reflect
/// the base print; `arts` lists every print (incl. base) for alt-art expansion.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Localized {
    pub name: String,
    pub effect: Option<String>,
    pub inherited_effect: Option<String>,
    pub security_effect: Option<String>,
    pub digi_types: Vec<String>,
    pub image_path: Option<String>,
    pub arts: Vec<ArtImage>,
}

/// One searchable card document (one per `card_number`), holding all languages.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchDoc {
    /// Equal to `card_number` (the document key).
    pub id: String,
    pub card_number: String,
    // language-neutral (filter / sort)
    pub colors: Vec<String>,
    pub card_type: String,
    pub level: Option<i32>,
    pub dp: Option<i32>,
    pub play_cost: Option<i32>,
    pub attribute: Option<String>,
    pub form: Option<String>,
    pub rarity: Option<String>,
    /// Card-number variants (every padding width a player might type, hyphenated
    /// and glued) so partial queries like "ex12-9" / "ex12 09" hit EX12-009.
    /// Searchable only; `default` keeps legacy documents deserializable.
    #[serde(default)]
    pub number_text: String,
    /// All languages' name + effects concatenated — searchable, language-agnostic.
    pub search_text: String,
    /// Per-language display data, keyed by `en` / `ja` / `zh-Hant` / `zh-Hans`.
    pub langs: BTreeMap<String, Localized>,
}

/// Parameters for a card search. Search is language-agnostic; filters are
/// optional.
/// Multi-value facets: within a facet the values are OR'd, facets are AND'd.
#[derive(Debug, Default)]
pub struct SearchParams {
    pub q: Option<String>,
    pub colors: Vec<String>,
    pub card_types: Vec<String>,
    pub attributes: Vec<String>,
    pub rarities: Vec<String>,
    pub levels: Vec<i32>,
    pub play_costs: Vec<i32>,
    pub sort: Option<String>,
    pub page: u32,
    pub limit: u32,
}

/// One page of search results.
#[derive(Debug, Serialize)]
pub struct SearchPage {
    pub hits: Vec<SearchDoc>,
    pub total: usize,
    pub page: u32,
    pub limit: u32,
}
