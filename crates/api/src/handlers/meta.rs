//! Simulator rules metadata: which comprehensive-rules version this build
//! implements + the official restriction-list snapshot. One public endpoint feeds the
//! battle-hub version line, the deck-builder badges, and the hot-seat precheck — the
//! frontend never hardcodes the list.

use crate::state::AppState;
use axum::{Json, extract::State};
use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct RulesMeta {
    rules_version: &'static str,
    rules_updated: &'static str,
    restriction: &'static restriction::RestrictionList,
    card_number_aliases: std::collections::BTreeMap<&'static str, &'static [&'static str]>,
}

/// `GET /v1/meta/rules` — static rules and registry facts.
pub(crate) async fn rules(State(state): State<AppState>) -> Json<RulesMeta> {
    Json(RulesMeta {
        rules_version: restriction::RULES_VERSION,
        rules_updated: restriction::RULES_UPDATED,
        restriction: restriction::snapshot(),
        card_number_aliases: state
            .registry
            .all()
            .iter()
            .filter(|card| !card.also_card_numbers.is_empty())
            .map(|card| (card.number, card.also_card_numbers))
            .collect(),
    })
}
