//! `popupCol` parser — `world.digimoncard.com` (en) and `digimoncard.com` (ja).
//! Structure is identical across the two; only `<dt>` labels differ, supplied
//! via [`Labels`].

use super::{
    Labels, colors_in, direct_text, errata_marked, fix_card_number, non_empty,
    option_trait_is_not_an_attribute, parse_digivolve, parse_int, print_identity, sel,
    split_traits, strip_brackets, text_of,
};
use domain::{CardCore, CardLocalization, CardType, ParsedCard};
use scraper::{ElementRef, Html};

pub fn parse_cards(
    html: &str,
    labels: &Labels,
    lang: &str,
    source_url: Option<&str>,
) -> Vec<ParsedCard> {
    let doc = Html::parse_document(html);
    let popup = sel("div.popupCol");
    doc.select(&popup)
        .filter_map(|el| parse_card(el, labels, lang, source_url))
        .collect()
}

fn parse_card(
    popup: ElementRef,
    labels: &Labels,
    lang: &str,
    source_url: Option<&str>,
) -> Option<ParsedCard> {
    let dl = sel("dl");
    let dt = sel("dt");
    let dd = sel("dd");
    let li_no = sel("li.cardNo");
    let li_rarity = sel("li.cardRarity");
    let li_type = sel("li.cardType");
    let li_lv = sel("li.cardLv");
    let title = sel("div.cardTitle");
    let img = sel("div.cardImg img");

    // Passed as `Option`, not `unwrap_or_default()`: an absent id must stay distinguishable
    // from an id that simply bears no `_Pn`.
    let print = print_identity(popup.value().attr("id"));
    let errata_marked = errata_marked(popup);
    let card_number = popup
        .select(&li_no)
        .next()
        .map(text_of)
        .map(|s| fix_card_number(&s))?;
    if card_number.is_empty() {
        return None;
    }

    let name = popup.select(&title).next().map(text_of).unwrap_or_default();
    let rarity = popup
        .select(&li_rarity)
        .next()
        .map(|e| text_of(e).replace('\u{ff35}', "U"));
    let card_type = popup
        .select(&li_type)
        .next()
        .and_then(|e| CardType::from_source(&text_of(e)))
        .unwrap_or(CardType::Digimon);
    let level = popup
        .select(&li_lv)
        .next()
        .and_then(|e| parse_int(&text_of(e)));
    let image_src = popup
        .select(&img)
        .next()
        .and_then(|e| e.value().attr("src"))
        .map(|s| s.to_string());

    let mut colors = Vec::new();
    let mut dp = None;
    let mut play_cost = None;
    let mut attribute = None;
    let mut form = None;
    let mut digi_types = Vec::new();
    let mut digivolve = Vec::new();
    let mut effect_parts: Vec<String> = Vec::new();
    let mut inherited_effect = None;
    let mut security_effect = None;

    for dl_el in popup.select(&dl) {
        let Some(dt_el) = dl_el.select(&dt).next() else {
            continue;
        };
        let label = text_of(dt_el);
        let value_el = dl_el.select(&dd).next();
        let classes: Vec<&str> = dt_el.value().classes().collect();

        if classes.contains(&"cardInfoTit") {
            let Some(v) = value_el else { continue };
            if label == labels.color {
                colors = colors_in(v);
            } else if label == labels.dp {
                dp = parse_int(&text_of(v));
            } else if label == labels.cost {
                play_cost = parse_int(&text_of(v));
            } else if label == labels.form {
                form = non_empty(direct_text(v));
            } else if label == labels.attribute {
                attribute = non_empty(text_of(v));
            } else if label == labels.type_ {
                digi_types = split_traits(&text_of(v));
            } else if label.starts_with(labels.digivolve_prefix)
                && let Some(req) = parse_digivolve(v)
            {
                digivolve.push(req);
            }
        } else if classes.contains(&"cardInfoTitSmall") {
            let Some(v) = value_el else { continue };
            let value = text_of(v);
            if value.is_empty() {
                continue;
            }
            let key = strip_brackets(&label);
            if key == labels.inherited {
                inherited_effect = Some(value);
            } else if key == labels.security {
                security_effect = Some(value);
            } else if key == labels.effect {
                effect_parts.push(value);
            } else {
                // special conditions / rules — keep with original (bracketed) label
                effect_parts.push(format!("{label} {value}"));
            }
        }
    }

    // Source quirk: Type and Attribute columns are sometimes swapped (en).
    if let Some(attr) = &attribute {
        const ATTRS: [&str; 8] = [
            "Variable",
            "Free",
            "Data",
            "Unknown",
            "Unidentified",
            "Vaccine",
            "Virus",
            "NO DATA",
        ];
        if digi_types.len() == 1
            && ATTRS.contains(&digi_types[0].as_str())
            && !ATTRS.contains(&attr.as_str())
        {
            std::mem::swap(&mut digi_types[0], attribute.as_mut().unwrap());
        }
    }

    let effect = (!effect_parts.is_empty()).then(|| effect_parts.join("\n"));

    let mut parsed = ParsedCard {
        core: CardCore {
            card_number,
            colors,
            card_type,
            level,
            dp,
            play_cost,
            attribute,
            form,
            digivolve_requirements: digivolve,
        },
        print,
        errata_marked,
        localization: CardLocalization {
            language: lang.to_string(),
            parallel_id: print.parallel_index(),
            rarity,
            name,
            effect,
            inherited_effect,
            security_effect,
            digi_types,
            image_path: None,
            source_url: source_url.map(|s| s.to_string()),
        },
        image_src,
    };
    option_trait_is_not_an_attribute(&mut parsed);
    Some(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_attribute_names_are_not_swapped_with_type_names() {
        for (attribute, trait_name) in [
            ("Unidentified", "Unknown"),
            ("Unidentified", "Data"),
            ("Unknown", "Unidentified"),
            ("Vaccine", "Reptile"),
        ] {
            let html = format!(
                r#"<div class="popupCol" id="TEST">
                <li class="cardNo">TEST</li><li class="cardType">Digimon</li>
                <dl><dt class="cardInfoTit">Attribute</dt><dd>{attribute}</dd></dl>
                <dl><dt class="cardInfoTit">Type</dt><dd>{trait_name}</dd></dl>
                </div>"#
            );
            let cards = parse_cards(&html, &crate::parser::EN, "en", None);
            assert_eq!(cards.len(), 1);
            assert_eq!(cards[0].core.attribute.as_deref(), Some(attribute));
            assert_eq!(cards[0].localization.digi_types, [trait_name]);
        }
    }

    #[test]
    fn a_missing_attribute_is_not_invented_from_a_type() {
        let html = r#"<div class="popupCol" id="TEST">
            <li class="cardNo">TEST</li><li class="cardType">Digi-Egg</li>
            <dl><dt class="cardInfoTit">Type</dt><dd>Unidentified</dd></dl>
            </div>"#;
        let cards = parse_cards(html, &crate::parser::EN, "en", None);
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].core.attribute, None);
        assert_eq!(cards[0].localization.digi_types, ["Unidentified"]);
    }

    #[test]
    fn unambiguous_attribute_type_swaps_are_still_normalized() {
        let html = r#"<div class="popupCol" id="TEST">
            <li class="cardNo">TEST</li><li class="cardType">Digimon</li>
            <dl><dt class="cardInfoTit">Attribute</dt><dd>Reptile</dd></dl>
            <dl><dt class="cardInfoTit">Type</dt><dd>Vaccine</dd></dl>
            </div>"#;
        let cards = parse_cards(html, &crate::parser::EN, "en", None);
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].core.attribute.as_deref(), Some("Vaccine"));
        assert_eq!(cards[0].localization.digi_types, ["Reptile"]);
    }
}
