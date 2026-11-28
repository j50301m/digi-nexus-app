//! Card search + detail.

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};

use search::SearchParams;

use crate::error::ApiError;
use crate::state::AppState;

/// Facets accept comma-separated values, e.g. `color=red,blue&level=3,4`.
#[derive(Debug, Deserialize)]
pub(crate) struct SearchQuery {
    q: Option<String>,
    color: Option<String>,
    #[serde(rename = "type")]
    card_type: Option<String>,
    attribute: Option<String>,
    rarity: Option<String>,
    level: Option<String>,
    cost: Option<String>,
    sort: Option<String>,
    page: Option<u32>,
    limit: Option<u32>,
}

/// Split a comma-separated facet into trimmed, non-empty values.
fn csv(s: &Option<String>) -> Vec<String> {
    s.iter()
        .flat_map(|v| v.split(','))
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect()
}

/// Like [`csv`] but parsed to integers (silently dropping non-numeric values).
fn csv_int(s: &Option<String>) -> Vec<i32> {
    csv(s).iter().filter_map(|t| t.parse().ok()).collect()
}

pub(crate) async fn search(
    State(s): State<AppState>,
    Query(q): Query<SearchQuery>,
) -> Result<Json<SearchPageDto>, ApiError> {
    let params = SearchParams {
        q: q.q,
        colors: csv(&q.color),
        card_types: csv(&q.card_type),
        attributes: csv(&q.attribute),
        rarities: csv(&q.rarity),
        levels: csv_int(&q.level),
        play_costs: csv_int(&q.cost),
        sort: q.sort,
        page: q.page.unwrap_or(1).clamp(1, 500),
        limit: q.limit.unwrap_or(20).clamp(1, 100),
    };
    let page = s.search.search(&params).await?;
    Ok(Json(SearchPageDto::build(page, &s.registry)))
}

pub(crate) async fn detail(
    State(s): State<AppState>,
    Path(card_number): Path<String>,
) -> Result<Json<CardDetail>, ApiError> {
    match s
        .uow
        .card_repo()
        .find_with_localizations(&card_number)
        .await?
    {
        Some((card, locs)) => Ok(Json(CardDetail::build(card, locs, &s.registry)?)),
        None => Err(ApiError(StatusCode::NOT_FOUND, "card not found".into())),
    }
}

/// §2-3-4-6: the copy cap a card prints for its own card number, read from the engine registry
/// — the one place a card declares it. `None` = the card prints no such rule, so the §1-4-1-2 /
/// §1-4-1-3 default applies; that default is the CLIENT's to apply (fail-closed while a card's
/// facts are still loading), so this layer relays only the exception.
fn printed_copy_limit(registry: &engine_core::Registry, number: &str) -> Option<u32> {
    registry.get(number).and_then(|def| def.deck_copy_limit)
}

/// One search page as the client sees it: the search subsystem's hits, each carrying the
/// engine-side card facts the deck builder needs BEFORE a card is picked.
#[derive(Debug, Serialize)]
pub(crate) struct SearchPageDto {
    hits: Vec<SearchHitDto>,
    total: usize,
    page: u32,
    limit: u32,
}

/// A search hit plus its §2-3-4-6 copy cap. The search index knows nothing about the rules
/// engine (it is built from the card database), so the cap is joined here, at delivery.
#[derive(Debug, Serialize)]
pub(crate) struct SearchHitDto {
    #[serde(flatten)]
    doc: search::SearchDoc,
    #[serde(skip_serializing_if = "Option::is_none")]
    deck_copy_limit: Option<u32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    also_card_numbers: Vec<&'static str>,
}

impl SearchPageDto {
    fn build(page: search::SearchPage, registry: &engine_core::Registry) -> Self {
        SearchPageDto {
            hits: page
                .hits
                .into_iter()
                .map(|doc| SearchHitDto {
                    deck_copy_limit: printed_copy_limit(registry, &doc.card_number),
                    also_card_numbers: registry
                        .get(&doc.card_number)
                        .map_or_else(Vec::new, |card| card.also_card_numbers.to_vec()),
                    doc,
                })
                .collect(),
            total: page.total,
            page: page.page,
            limit: page.limit,
        }
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct CardDetail {
    card_number: String,
    colors: serde_json::Value,
    card_type: String,
    level: Option<i32>,
    dp: Option<i32>,
    play_cost: Option<i32>,
    attribute: Option<String>,
    form: Option<String>,
    digivolve_requirements: serde_json::Value,
    /// All prints across all languages (each carries its own `parallel_id`).
    localizations: Vec<LocalizationDto>,
    /// §2-3-4-6: the copy cap this card prints for its own card number. Absent = no such rule
    /// (the client applies the §1-4-1-2 / §1-4-1-3 default). Source: the engine registry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    deck_copy_limit: Option<u32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    also_card_numbers: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
struct LocalizationDto {
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    text_origins: std::collections::BTreeMap<engine_core::TextField, engine_core::TextOrigin>,
    #[serde(skip_serializing_if = "Option::is_none")]
    effect_note: Option<domain::card_text_notes::RevisionNote>,
    language: String,
    parallel_id: i32,
    rarity: Option<String>,
    name: String,
    effect: Option<String>,
    inherited_effect: Option<String>,
    security_effect: Option<String>,
    digi_types: serde_json::Value,
    image_path: Option<String>,
}

impl CardDetail {
    fn build(
        card: entity::cards::Model,
        locs: Vec<entity::card_localizations::Model>,
        registry: &engine_core::Registry,
    ) -> Result<Self, ApiError> {
        let resolved = super::card_text::resolve(&card.card_number, locs)?;
        Ok(CardDetail {
            card_number: card.card_number.clone(),
            colors: card.colors,
            card_type: card.card_type,
            level: card.level,
            dp: card.dp,
            play_cost: card.play_cost,
            attribute: card.attribute,
            form: card.form,
            digivolve_requirements: card.digivolve_requirements,
            localizations: resolved
                .into_iter()
                .map(|entry| {
                    let l = entry.loc;
                    LocalizationDto {
                        text_origins: entry.origins,
                        effect_note: super::display::revision_note(
                            &card.card_number,
                            &l.language,
                            domain::card_text_notes::TextScope::MainField,
                            l.effect.as_deref(),
                        ),
                        language: l.language,
                        parallel_id: l.parallel_id,
                        rarity: l.rarity,
                        name: l.name,
                        effect: l.effect,
                        inherited_effect: l.inherited_effect,
                        security_effect: l.security_effect,
                        digi_types: l.digi_types,
                        image_path: l.image_path,
                    }
                })
                .collect(),
            deck_copy_limit: printed_copy_limit(registry, &card.card_number),
            also_card_numbers: registry
                .get(&card.card_number)
                .map_or_else(Vec::new, |card| card.also_card_numbers.to_vec()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn model(number: &str) -> entity::cards::Model {
        entity::cards::Model {
            card_number: number.to_string(),
            colors: json!(["yellow"]),
            card_type: "digimon".to_string(),
            level: Some(3),
            dp: Some(3000),
            play_cost: Some(3),
            attribute: None,
            form: None,
            digivolve_requirements: json!([]),
        }
    }

    fn doc(number: &str) -> search::SearchDoc {
        search::SearchDoc {
            id: number.to_string(),
            card_number: number.to_string(),
            colors: vec!["yellow".to_string()],
            card_type: "digimon".to_string(),
            level: Some(3),
            dp: Some(3000),
            play_cost: Some(3),
            attribute: None,
            form: None,
            rarity: None,
            number_text: String::new(),
            search_text: String::new(),
            langs: Default::default(),
        }
    }

    fn detail_json(number: &str) -> serde_json::Value {
        let registry = engine_core::card_registry();
        serde_json::to_value(CardDetail::build(model(number), vec![], &registry).unwrap())
            .unwrap_or(serde_json::Value::Null)
    }

    // §2-3-4-6: a card printing the deck-copy rule relays its cap; the API is where the deck
    // builder learns it, so the field has to be on the detail DTO, read from the registry.
    #[test]
    fn aliases_are_relayed_without_changing_the_printed_card_number() {
        let detail = detail_json("RB1-004");
        assert_eq!(detail["card_number"], json!("RB1-004"));
        assert_eq!(detail["also_card_numbers"], json!(["P-009"]));
        assert!(detail_json("ST1-03").get("also_card_numbers").is_none());
        let registry = engine_core::card_registry();
        let page = SearchPageDto::build(
            search::SearchPage {
                hits: vec![doc("RB1-004")],
                total: 1,
                page: 1,
                limit: 1,
            },
            &registry,
        );
        let hit = serde_json::to_value(page).unwrap();
        assert_eq!(hit["hits"][0]["card_number"], json!("RB1-004"));
        assert_eq!(hit["hits"][0]["also_card_numbers"], json!(["P-009"]));
    }

    #[test]
    fn a_card_printing_the_deck_copy_rule_relays_its_cap() {
        assert_eq!(detail_json("BT6-085")["deck_copy_limit"], json!(50));
    }

    // A card without the rule sends NO field — the client owns the §1-4-1-2 default, and an
    // explicit `null` would read as "resolved: no cap" on a wire that also has to express
    // "not yet known".
    #[test]
    fn an_ordinary_card_sends_no_copy_limit_field() {
        let detail = detail_json("ST1-02");
        assert_eq!(detail["card_number"], json!("ST1-02"));
        assert!(
            detail.get("deck_copy_limit").is_none(),
            "unexpected field: {detail}"
        );
    }

    // The add-cards panel shows the cap BEFORE a card is picked, so the search page carries it
    // too — joined at delivery, since the search index is built from the database, not the
    // engine.
    #[test]
    fn a_search_hit_carries_the_cap_only_when_the_card_prints_one() {
        let registry = engine_core::card_registry();
        let page = search::SearchPage {
            hits: vec![doc("BT6-085"), doc("ST1-02")],
            total: 2,
            page: 1,
            limit: 20,
        };
        let value = serde_json::to_value(SearchPageDto::build(page, &registry))
            .unwrap_or(serde_json::Value::Null);
        assert_eq!(value["total"], json!(2));
        assert_eq!(value["hits"][0]["card_number"], json!("BT6-085"));
        assert_eq!(value["hits"][0]["deck_copy_limit"], json!(50));
        assert_eq!(value["hits"][1]["card_number"], json!("ST1-02"));
        assert!(
            value["hits"][1].get("deck_copy_limit").is_none(),
            "unexpected field: {}",
            value["hits"][1]
        );
    }
}
