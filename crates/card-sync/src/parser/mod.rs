//! HTML parsers for the official card sites.
//!
//! Two structures exist in the wild (verified against live fixtures):
//! - `popupCol` — `world.digimoncard.com` (en) and `digimoncard.com` (ja),
//!   identical markup, only the `<dt>` label language differs → [`popupcol`]
//!   parametrized by [`Labels`].
//! - `card_detail` — `hk.digimoncard.com` (zh-Hant), a different layout →
//!   [`card_detail`].
//!
//! Colors are read from the language-neutral `cardColor_<x>` CSS class, so
//! [`colors_in`] is shared across all languages.

pub mod card_detail;
pub mod popupcol;

use domain::{CardType, Color, ParsedCard, PrintIdentity};
use regex::Regex;
use scraper::{ElementRef, Html, Selector};

/// A set (booster / starter deck) from the side navigation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetRef {
    pub category: i64,
    pub name: String,
}

/// Per-language `<dt>` / effect labels for the `popupCol` parser.
#[derive(Debug, Clone, Copy)]
pub struct Labels {
    pub color: &'static str,
    pub dp: &'static str,
    pub cost: &'static str,
    pub form: &'static str,
    pub attribute: &'static str,
    pub type_: &'static str,
    pub digivolve_prefix: &'static str,
    /// Effect sub-labels with brackets stripped (e.g. `Effect` / `効果`).
    pub effect: &'static str,
    pub inherited: &'static str,
    pub security: &'static str,
}

pub const EN: Labels = Labels {
    color: "Color",
    dp: "DP",
    cost: "Cost",
    form: "Form",
    attribute: "Attribute",
    type_: "Type",
    digivolve_prefix: "Digivolve Cost",
    effect: "Effect",
    inherited: "Inherited Effect",
    security: "Security Effect",
};

pub const JA: Labels = Labels {
    color: "色",
    dp: "DP",
    cost: "コスト",
    form: "形態",
    attribute: "属性",
    type_: "タイプ",
    digivolve_prefix: "進化条件",
    effect: "効果",
    inherited: "進化元効果",
    security: "セキュリティ効果",
};

/// Which DOM structure a site uses (carries the labels for `popupCol`).
#[derive(Debug, Clone)]
pub enum ParserKind {
    PopupCol(Labels),
    CardDetail,
}

/// Parse a set page into cards, dispatching on the site's structure.
pub fn parse_cards(
    html: &str,
    kind: &ParserKind,
    lang: &str,
    source_url: Option<&str>,
) -> Vec<domain::ParsedCard> {
    match kind {
        ParserKind::PopupCol(labels) => popupcol::parse_cards(html, labels, lang, source_url),
        ParserKind::CardDetail => card_detail::parse_cards(html, lang, source_url),
    }
}

/// Parse the `#snaviList` set navigation (shared by all three sites).
pub fn parse_set_list(html: &str) -> Vec<SetRef> {
    let doc = Html::parse_document(html);
    let link = sel("#snaviList ul li a");
    let title = sel("span.title");
    let re_cat = Regex::new(r"category=(\d+)").unwrap();

    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for a in doc.select(&link) {
        let href = a.value().attr("href").unwrap_or_default();
        let Some(cat) = re_cat
            .captures(href)
            .and_then(|c| c.get(1))
            .and_then(|m| m.as_str().parse::<i64>().ok())
        else {
            continue;
        };
        if !seen.insert(cat) {
            continue;
        }
        let name = a.select(&title).next().map(text_of).unwrap_or_default();
        out.push(SetRef {
            category: cat,
            name,
        });
    }
    out
}

// --- shared helpers (used by both parsers) ---

pub(crate) fn normalize(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(crate) fn sel(s: &str) -> Selector {
    Selector::parse(s).expect("static selector")
}

pub(crate) fn text_of(el: ElementRef) -> String {
    normalize(&el.text().collect::<String>())
}

/// Direct text-node children only (skips nested `<span>` etc.), normalized.
pub(crate) fn direct_text(el: ElementRef) -> String {
    let raw: String = el
        .children()
        .filter_map(|n| n.value().as_text().map(|t| t.to_string()))
        .collect();
    normalize(&raw)
}

pub(crate) fn colors_in(el: ElementRef) -> Vec<Color> {
    let span = sel("span");
    let mut out = Vec::new();
    for s in el.select(&span) {
        for class in s.value().classes() {
            if let Some(suffix) = class.strip_prefix("cardColor_")
                && let Some(c) = Color::from_suffix(suffix)
                && !out.contains(&c)
            {
                out.push(c);
            }
        }
    }
    out
}

pub(crate) fn parse_int(s: &str) -> Option<i32> {
    Regex::new(r"-?\d+")
        .unwrap()
        .find(s)
        .and_then(|m| m.as_str().parse().ok())
}

/// Parse a digivolve-cost cell: optional color spans + text containing a level
/// (`Lv.N`) and a cost number. Works for en/ja (`1 from Lv.2`) and
/// zh-Hant (`從Lv.2起0個`).
pub(crate) fn parse_digivolve(dd_el: ElementRef) -> Option<domain::DigivolveRequirement> {
    let colors = colors_in(dd_el);
    let text = direct_text(dd_el);
    if (colors.is_empty() && text.is_empty()) || text == "-" {
        return None;
    }
    let level = Regex::new(r"(?i)lv\.?\s*(\d+)")
        .unwrap()
        .captures(&text)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<i32>().ok());
    let without_lv = Regex::new(r"(?i)lv\.?\s*\d+")
        .unwrap()
        .replace_all(&text, "");
    // No fallback: an unreadable number stays unreadable. `0` is a legal cost, so substituting it
    // makes a blank cost cell indistinguishable from a printed free digivolution.
    let cost = parse_int(&without_lv);
    Some(domain::DigivolveRequirement {
        colors,
        level,
        cost,
    })
}

pub(crate) fn fix_card_number(s: &str) -> String {
    let s = s.replace("EX5-43", "EX5-043");
    Regex::new(r"_P\d+$")
        .unwrap()
        .replace(&s, "")
        .trim()
        .to_string()
}

pub(crate) fn non_empty(s: String) -> Option<String> {
    let t = s.trim();
    if t.is_empty() || t == "-" {
        None
    } else {
        Some(t.to_string())
    }
}

/// Strip surrounding brackets (ASCII and full-width) and whitespace.
pub(crate) fn strip_brackets(s: &str) -> String {
    s.trim()
        .trim_matches(|c| matches!(c, '[' | ']' | '［' | '］' | '【' | '】'))
        .trim()
        .to_string()
}

/// Read which face of a card number a page shows, from the attribute that carries the site's
/// `_P<n>` suffix (an element id or an image src).
///
/// `None` — and a blank string, which is no evidence either — is [`PrintIdentity::Unknown`],
/// never the unmarked face: the caller uses this to decide who may overwrite a card's neutral
/// columns, so "I could not read it" must not read as permission. A present `_P` whose digits
/// do not fit an `i32` is still a tagged face, not an unmarked one.
pub(crate) fn print_identity(s: Option<&str>) -> PrintIdentity {
    let Some(s) = s.map(str::trim).filter(|s| !s.is_empty()) else {
        return PrintIdentity::Unknown;
    };
    let Some(caps) = Regex::new(r"_P(\d+)").unwrap().captures(s) else {
        return PrintIdentity::Unmarked;
    };
    PrintIdentity::Tagged(
        caps.get(1)
            .and_then(|m| m.as_str().parse::<i32>().ok())
            .unwrap_or(0),
    )
}

/// Does this face's page carry the site's own `Errata Card` link?
///
/// Matched on the link TARGET, not on the `Notes` label or the link text: the label is
/// localized (`Notes` / 収録商品 / 收錄商品) and the anchor text with it, while the href path
/// `/rule/errata_card/` is the same on every site.
pub(crate) fn errata_marked(el: ElementRef) -> bool {
    el.select(&sel("a[href]")).any(|a| {
        a.value()
            .attr("href")
            .is_some_and(|h| h.contains("errata_card"))
    })
}

/// Move an Option card's TRAIT out of the attribute cell.
///
/// The printed card settles which cell it belongs in: an Option has no `Form | Attribute |
/// Digi-Types` strip at all, only a single trait line under its name, so a value the site filed as
/// an Option's attribute is that trait under the wrong label. The sites are not consistent about
/// the label — `Type` for most Options, `Attribute` for `BT9-104`, `BT9-106`, `BT9-109` and
/// `ST12-15` — and `attribute` is a language-neutral column, so the mislabelled value reaches
/// players as an attribute no Option prints. Blanking it instead of moving it would delete the
/// trait outright: `digi_types` is the only other cell it could live in, and for these cards the
/// site fills neither.
///
/// Digimon and Digi-Egg keep theirs. An Appmon Digi-Egg really does print three cells
/// (`Appmon | Tool | Tap`), so "a Digi-Egg has no attribute" is not a rule to fold in here.
pub(crate) fn option_trait_is_not_an_attribute(card: &mut ParsedCard) {
    if card.core.card_type != CardType::Option {
        return;
    }
    let Some(attr) = card.core.attribute.take() else {
        return;
    };
    // The attribute cell is printed before the type cell, so the trait it carries leads.
    let mut traits: Vec<String> = split_traits(&attr);
    traits.append(&mut card.localization.digi_types);
    let mut seen = std::collections::HashSet::new();
    traits.retain(|t| seen.insert(t.clone()));
    card.localization.digi_types = traits;
}

/// Split a slash-separated trait / digi-type cell, dropping the site's blank marker.
pub(crate) fn split_traits(s: &str) -> Vec<String> {
    s.split('/')
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty() && t != "-")
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::{CardCore, CardLocalization};

    fn option_card(attribute: Option<&str>, digi_types: &[&str]) -> ParsedCard {
        ParsedCard {
            core: CardCore {
                card_number: "BT9-109".to_string(),
                colors: vec![],
                card_type: CardType::Option,
                level: None,
                dp: None,
                play_cost: Some(0),
                attribute: attribute.map(str::to_string),
                form: None,
                digivolve_requirements: vec![],
            },
            print: PrintIdentity::Unmarked,
            errata_marked: false,
            localization: CardLocalization {
                language: "en".to_string(),
                parallel_id: 0,
                name: "X Antibody".to_string(),
                effect: None,
                inherited_effect: None,
                security_effect: None,
                digi_types: digi_types.iter().map(|s| s.to_string()).collect(),
                rarity: None,
                image_path: None,
                source_url: None,
            },
            image_src: None,
        }
    }

    #[test]
    fn an_options_attribute_cell_holds_its_trait() {
        let mut card = option_card(Some("X Antibody"), &[]);
        option_trait_is_not_an_attribute(&mut card);
        assert_eq!(card.core.attribute, None);
        assert_eq!(card.localization.digi_types, vec!["X Antibody".to_string()]);
    }

    #[test]
    fn a_mislabelled_trait_joins_the_ones_already_read() {
        // Both cells filled: the attribute cell is printed first, and a trait named twice is
        // still one trait.
        let mut card = option_card(Some("Royal Knight/X Antibody"), &["X Antibody", "Holy"]);
        option_trait_is_not_an_attribute(&mut card);
        assert_eq!(card.core.attribute, None);
        assert_eq!(
            card.localization.digi_types,
            vec![
                "Royal Knight".to_string(),
                "X Antibody".to_string(),
                "Holy".to_string()
            ]
        );
    }

    #[test]
    fn an_option_without_an_attribute_cell_is_untouched() {
        let mut card = option_card(None, &["Ten Warriors"]);
        option_trait_is_not_an_attribute(&mut card);
        assert_eq!(card.core.attribute, None);
        assert_eq!(
            card.localization.digi_types,
            vec!["Ten Warriors".to_string()]
        );
    }

    #[test]
    fn every_other_card_type_keeps_its_attribute() {
        // An Appmon Digi-Egg prints `Appmon | Tool | Tap` — three cells, the middle one real.
        for card_type in [CardType::Digimon, CardType::DigiEgg, CardType::Tamer] {
            let mut card = option_card(Some("Tool"), &["Tap"]);
            card.core.card_type = card_type;
            option_trait_is_not_an_attribute(&mut card);
            assert_eq!(
                card.core.attribute.as_deref(),
                Some("Tool"),
                "{card_type:?} keeps its attribute"
            );
            assert_eq!(card.localization.digi_types, vec!["Tap".to_string()]);
        }
    }

    #[test]
    fn print_identity_keeps_unknown_apart_from_unmarked() {
        // The attribute is there and bears no suffix — the one face that may define the card.
        assert_eq!(print_identity(Some("BT18-007")), PrintIdentity::Unmarked);
        assert_eq!(
            print_identity(Some("../images/cardlist/card/BT25-009.png?250627")),
            PrintIdentity::Unmarked
        );
        // Tagged faces carry their number.
        assert_eq!(
            print_identity(Some("BT18-040_P2")),
            PrintIdentity::Tagged(2)
        );
        assert_eq!(
            print_identity(Some("../images/cardlist/card/BT25-009_P1.png?250627")),
            PrintIdentity::Tagged(1)
        );
        // Absent / blank is NOT the unmarked face. Reverting this to `unwrap_or(0)` is what let
        // a markup change hand every face write access.
        assert_eq!(print_identity(None), PrintIdentity::Unknown);
        assert_eq!(print_identity(Some("")), PrintIdentity::Unknown);
        assert_eq!(print_identity(Some("   ")), PrintIdentity::Unknown);
        // Digits that overflow an i32 are still a tagged face.
        assert_eq!(
            print_identity(Some("BT1-001_P99999999999")),
            PrintIdentity::Tagged(0)
        );
        assert!(!print_identity(Some("BT1-001_P99999999999")).defines_the_card());
        // Only the unmarked face may write.
        assert!(print_identity(Some("BT18-007")).defines_the_card());
        assert!(!print_identity(Some("BT18-040_P2")).defines_the_card());
        assert!(!print_identity(None).defines_the_card());
    }
}
