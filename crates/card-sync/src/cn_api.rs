//! Simplified-Chinese source: the `digimoncard.cn` backend JSON API.
//!
//! `digimoncard.cn` is a Vue SPA; the card list comes from
//! `dtcgweb-api.digimoncard.cn/gamecard/gamecardmanager/weblist?page=&limit=`,
//! which returns already-resolved Chinese strings (not IDs). This module maps
//! that JSON into [`ParsedCard`]; pagination is driven by `sync`.

use domain::{
    CardCore, CardLocalization, CardType, Color, DigivolveRequirement, Language, ParsedCard,
    PrintIdentity,
};
use regex::Regex;
use serde::{Deserialize, Deserializer};

const API_BASE: &str = "https://dtcgweb-api.digimoncard.cn";
const ENDPOINT: &str = "/gamecard/gamecardmanager/weblist";

/// URL for one page (1-based) of the card list.
pub fn page_url(page: u32, limit: u32) -> String {
    format!("{API_BASE}{ENDPOINT}?page={page}&limit={limit}")
}

/// Deserialize a field that may be missing OR JSON `null` into a `String`
/// (the API returns `null` for some text fields, which `#[serde(default)]`
/// alone does not handle).
fn null_to_empty<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(Option::<String>::deserialize(d)?.unwrap_or_default())
}

#[derive(Deserialize)]
struct Resp {
    page: Page,
}

#[derive(Deserialize)]
struct Page {
    #[serde(rename = "totalPage", default)]
    total_page: i64,
    #[serde(default)]
    list: Vec<CnCard>,
}

#[derive(Deserialize)]
struct CnCard {
    #[serde(default, deserialize_with = "null_to_empty")]
    model: String,
    #[serde(default, deserialize_with = "null_to_empty")]
    name: String,
    #[serde(default, deserialize_with = "null_to_empty")]
    color: String,
    #[serde(rename = "cardLevel", default, deserialize_with = "null_to_empty")]
    card_level: String,
    #[serde(rename = "belongsType", default, deserialize_with = "null_to_empty")]
    belongs_type: String,
    #[serde(default, deserialize_with = "null_to_empty")]
    form: String,
    #[serde(default, deserialize_with = "null_to_empty")]
    dp: String,
    #[serde(rename = "type", default, deserialize_with = "null_to_empty")]
    traits: String,
    #[serde(default, deserialize_with = "null_to_empty")]
    attribute: String,
    #[serde(
        rename = "entryConsumeValue",
        default,
        deserialize_with = "null_to_empty"
    )]
    entry_consume: String,
    #[serde(
        rename = "envolutionConsumeOne",
        default,
        deserialize_with = "null_to_empty"
    )]
    envo_one: String,
    #[serde(
        rename = "envolutionConsumeTwo",
        default,
        deserialize_with = "null_to_empty"
    )]
    envo_two: String,
    #[serde(default, deserialize_with = "null_to_empty")]
    effect: String,
    #[serde(
        rename = "envolutionEffect",
        default,
        deserialize_with = "null_to_empty"
    )]
    inherited: String,
    #[serde(rename = "safeEffect", default, deserialize_with = "null_to_empty")]
    security: String,
    #[serde(rename = "rareDegree", default, deserialize_with = "null_to_empty")]
    rare_degree: String,
    #[serde(rename = "imageCover", default)]
    image_cover: Option<String>,
    #[serde(rename = "parallCard", default, deserialize_with = "null_to_empty")]
    parall_card: String,
}

/// Parse one weblist page into cards plus the reported total page count.
pub fn parse_page(json: &str) -> anyhow::Result<(Vec<ParsedCard>, i64)> {
    let resp: Resp = serde_json::from_str(json)?;
    let cards = resp
        .page
        .list
        .iter()
        .map(map_card)
        .filter(|c| !c.core.card_number.is_empty() && c.core.card_number != "-")
        .collect();
    Ok((cards, resp.page.total_page))
}

fn map_card(c: &CnCard) -> ParsedCard {
    // Canonical card number: strip the zh-Hans alt-art suffix (`_06` / `_PB21`
    // / ...) — everything from the first `_` — then apply the shared fixups so
    // it matches en/ja/zh-Hant.
    let base = c.model.split('_').next().unwrap_or("").trim();
    let card_number = crate::parser::fix_card_number(base);

    // `parallCard` is a flag, not an index: `1` = the base print, `0` = an
    // alt-art (and several alt-arts can share one `model`). Tag base as 0 and
    // alts as 1; the real per-card sequence is assigned by `assign_parallel_ids`
    // once the whole set is known (see `sync::run_cn_api`).
    let parallel_tag = if c.parall_card.trim() == "1" { 0 } else { 1 };
    // Same fail-closed reading, as the write gate's three-outcome type: anything other than a
    // literal "1" is a face that may not define the card. `assign_parallel_ids` renumbers
    // `parallel_id` afterwards (a card's SECOND base print becomes 1), so the gate must read
    // this field and never that one.
    let print = if parallel_tag == 0 {
        PrintIdentity::Unmarked
    } else {
        PrintIdentity::Tagged(1)
    };

    let mut digivolve = Vec::new();
    if let Some(r) = parse_cn_digivolve(&c.envo_one) {
        digivolve.push(r);
    }
    if let Some(r) = parse_cn_digivolve(&c.envo_two) {
        digivolve.push(r);
    }

    let mut parsed = ParsedCard {
        core: CardCore {
            card_number,
            colors: parse_cn_colors(&c.color),
            card_type: CardType::from_source(&c.belongs_type).unwrap_or(CardType::Digimon),
            level: parse_int(&c.card_level),
            dp: parse_int(&c.dp),
            play_cost: parse_int(&c.entry_consume),
            attribute: non_empty(&c.attribute),
            form: non_empty(&c.form),
            digivolve_requirements: digivolve,
        },
        // The zh-Hans JSON API carries no `Notes` cell, so it never sees the site's own
        // errata link. Absence of evidence, and the report says only what it saw.
        errata_marked: false,
        print,
        localization: CardLocalization {
            language: Language::ZhHans.code().to_string(),
            parallel_id: parallel_tag,
            rarity: non_empty(&c.rare_degree),
            name: c.name.trim().to_string(),
            effect: non_empty(&c.effect),
            inherited_effect: non_empty(&c.inherited),
            security_effect: non_empty(&c.security),
            digi_types: crate::parser::split_traits(&c.traits),
            image_path: None,
            source_url: Some(format!("{API_BASE}{ENDPOINT}")),
        },
        image_src: c.image_cover.clone().filter(|s| !s.trim().is_empty()),
    };
    crate::parser::option_trait_is_not_an_attribute(&mut parsed);
    parsed
}

/// Assign each card's per-language `parallel_id`, grouping by `card_number`.
///
/// `map_card` tags the base print (`parallCard == "1"`) as `0` and every
/// alt-art as `1`. Here we turn those tags into a stable sequence per card:
/// base print(s) first (`0`, then `1`…), then alt-arts in encounter order. Run
/// over the full set (all pages) so a card's prints are numbered together even
/// when they straddle a page boundary.
pub fn assign_parallel_ids(cards: &mut [ParsedCard]) {
    use std::collections::HashMap;
    let mut groups: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, c) in cards.iter().enumerate() {
        groups
            .entry(c.core.card_number.clone())
            .or_default()
            .push(i);
    }
    for indices in groups.values() {
        // Stable: base prints (tag 0) before alt-arts (tag 1); original order
        // within each. Then renumber 0..n.
        let mut ordered = indices.clone();
        ordered.sort_by_key(|&i| (cards[i].localization.parallel_id != 0, i));
        for (seq, &i) in ordered.iter().enumerate() {
            cards[i].localization.parallel_id = seq as i32;
        }
    }
}

/// Map a color string like `红` or `红/蓝` (or run-together `红蓝`) to colors.
fn parse_cn_colors(s: &str) -> Vec<Color> {
    let mut out = Vec::new();
    for ch in s.chars() {
        if let Some(c) = Color::from_zh(&ch.to_string())
            && !out.contains(&c)
        {
            out.push(c);
        }
    }
    out
}

/// Parse a zh-Hans digivolve string like `红Lv.2起0` (color + level + cost).
fn parse_cn_digivolve(s: &str) -> Option<DigivolveRequirement> {
    let s = s.trim();
    if s.is_empty() || s == "-" {
        return None;
    }
    let colors = parse_cn_colors(s);
    let level = Regex::new(r"(?i)lv\.?\s*(\d+)")
        .unwrap()
        .captures(s)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<i32>().ok());
    let without_lv = Regex::new(r"(?i)lv\.?\s*\d+").unwrap().replace_all(s, "");
    // Same reason as the HTML parser: no fallback, because `0` is a real cost.
    let cost = Regex::new(r"\d+")
        .unwrap()
        .find(&without_lv)
        .and_then(|m| m.as_str().parse::<i32>().ok());
    Some(DigivolveRequirement {
        colors,
        level,
        cost,
    })
}

fn parse_int(s: &str) -> Option<i32> {
    Regex::new(r"-?\d+")
        .unwrap()
        .find(s)
        .and_then(|m| m.as_str().parse().ok())
}

fn non_empty(s: &str) -> Option<String> {
    // The cn API glues a literal "enter" onto line ends (sometimes with, sometimes without
    // the actual newline) — normalize it away at ingestion. The corpus has zero legitimate
    // "enter" substrings in zh-Hans text, so a plain replace is safe.
    let t = s.replace("enter\n", "\n").replace("enter", "\n");
    let t = t.trim();
    if t.is_empty() || t == "-" {
        None
    } else {
        Some(t.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digivolve_parses_color_level_cost() {
        let r = parse_cn_digivolve("红Lv.2起0").unwrap();
        assert_eq!(r.colors, vec![Color::Red]);
        assert_eq!(r.level, Some(2));
        assert_eq!(r.cost, Some(0));
        assert!(parse_cn_digivolve("-").is_none());
        // A cell with a colour and a level but no cost number: unreadable, not free.
        assert_eq!(parse_cn_digivolve("红Lv.2起").unwrap().cost, None);
    }

    #[test]
    fn colors_handle_separators() {
        assert_eq!(parse_cn_colors("红"), vec![Color::Red]);
        assert_eq!(parse_cn_colors("红/蓝"), vec![Color::Red, Color::Blue]);
    }
}
