//! Offline parser tests against real captured pages (en / ja / zh-Hant).

use card_sync::disagreement::disagreements;
use card_sync::errata::{self, ErrataIndex};
use card_sync::parser::{self, ParserKind};
use card_sync::print_override::{self, Outcome};
use domain::{CardType, Color, ParsedCard, PrintIdentity};
use regex::Regex;

fn read(name: &str) -> String {
    let path = format!("{}/tests/fixtures/{}", env!("CARGO_MANIFEST_DIR"), name);
    std::fs::read_to_string(path).unwrap_or_else(|_| panic!("fixture {name} present"))
}

fn en_cards(html: &str) -> Vec<ParsedCard> {
    parser::parse_cards(html, &ParserKind::PopupCol(parser::EN), "en", None)
}

fn find<'a>(cards: &'a [ParsedCard], number: &str) -> &'a ParsedCard {
    cards
        .iter()
        .find(|c| c.core.card_number == number && c.localization.parallel_id == 0)
        .unwrap_or_else(|| panic!("card {number} not found"))
}

// ---------- English (world.digimoncard.com) ----------

#[test]
fn en_parses_set_list() {
    let sets = parser::parse_set_list(&read("set_522025.html"));
    assert!(sets.len() >= 60, "got {}", sets.len());
    assert!(sets.iter().any(|s| s.category == 522036));
}

#[test]
fn en_parses_all_cards() {
    let cards = en_cards(&read("set_522025.html"));
    assert!(cards.len() >= 190, "got {}", cards.len());
    assert!(cards.iter().all(|c| !c.core.card_number.is_empty()));
    assert!(cards.iter().all(|c| c.localization.language == "en"));
}

#[test]
fn en_digi_egg() {
    let cards = en_cards(&read("set_522025.html"));
    let egg = find(&cards, "BT18-001");
    assert_eq!(egg.core.card_type, CardType::DigiEgg);
    assert_eq!(egg.localization.name, "DemiMeramon");
    assert_eq!(egg.core.level, Some(2));
    assert_eq!(egg.core.colors, vec![Color::Red]);
    assert_eq!(egg.localization.digi_types, vec!["Flame".to_string()]);
    assert!(
        egg.localization
            .inherited_effect
            .as_deref()
            .unwrap()
            .contains("When Attacking")
    );
}

#[test]
fn en_digimon_with_digivolve_and_effects() {
    let cards = en_cards(&read("set_522025.html"));
    let g = find(&cards, "BT18-007");
    assert_eq!(g.core.card_type, CardType::Digimon);
    assert_eq!(g.core.colors, vec![Color::Red, Color::Purple]);
    assert_eq!(g.core.play_cost, Some(3));
    assert_eq!(g.core.dp, Some(1000));
    let req = &g.core.digivolve_requirements[0];
    assert_eq!(req.colors, vec![Color::Red, Color::Purple]);
    assert_eq!(req.level, Some(2));
    assert_eq!(req.cost, Some(1));
    assert!(
        g.localization
            .effect
            .as_deref()
            .unwrap()
            .contains("[On Play]")
    );
}

// The three faces captured in `en_option_trait.html` are the whole question in one file: an Option
// whose trait the site filed under `Attribute`, an Option whose trait it filed under `Type`, and a
// Digi-Egg whose attribute cell is real. The printed cards read `X Antibody` and `Ten Warriors` on
// the trait line under the name — neither Option prints a Form/Attribute/Digi-Type strip at all —
// while `BT13-007` prints `Mega | Unknown | 9000`, three cells.
#[test]
fn an_options_trait_is_never_an_attribute_whichever_cell_the_site_used() {
    let cards = en_cards(&read("en_option_trait.html"));

    let filed_as_attribute = find(&cards, "BT9-109");
    assert_eq!(filed_as_attribute.core.card_type, CardType::Option);
    assert_eq!(
        filed_as_attribute.core.attribute, None,
        "an Option has no attribute row on the printed card"
    );
    assert_eq!(
        filed_as_attribute.localization.digi_types,
        vec!["X Antibody".to_string()],
        "the trait survives the move — blanking the cell would delete it"
    );

    let filed_as_type = find(&cards, "BT18-095");
    assert_eq!(filed_as_type.core.attribute, None);
    assert_eq!(
        filed_as_type.localization.digi_types,
        vec!["Ten Warriors".to_string()]
    );

    let egg = find(&cards, "BT13-007");
    assert_eq!(egg.core.card_type, CardType::DigiEgg);
    assert_eq!(egg.core.attribute.as_deref(), Some("Unknown"));
    assert_eq!(egg.localization.digi_types, vec!["9000".to_string()]);
}

// The twelve cards the SPECIAL LIMITED SET page (category 522201) types as Digimon while every
// printed card is banded OPTION — `Red`…`Purple Scramble` and `Garnet`…`Grape Memory Boost!`, each
// with a Use cost, a [Main] box and a Security Effect box and no Lv., no DP and no
// Form/Attribute/Digi-Type row. The site's own cell is what the rulings record as `site_value`, and
// that is the half a crawl fails on once Bandai fixes its page, so the captured page pins it here:
// this test goes red when the committed entry stops describing what the parser reads.
#[test]
fn the_limited_set_page_types_twelve_option_cards_as_digimon() {
    let cards = en_cards(&read("en_lm_typed_as_digimon.html"));
    let overrides = print_override::committed().expect("the committed rulings parse");
    for n in 27..=38 {
        let number = format!("LM-0{n}");
        let card = find(&cards, &number);
        assert_eq!(
            card.core.card_type,
            CardType::Digimon,
            "{number}: the site's own type cell, which the ruling records as site_value"
        );
        assert_eq!(
            (card.core.level, card.core.dp, card.core.form.as_deref()),
            (None, None, None),
            "{number} has none of the three columns a Digimon card cannot be missing"
        );
        assert!(card.core.play_cost.is_some(), "{number} has a Use cost");

        let mut core = card.core.clone();
        let applied = overrides.apply(&mut core);
        assert_eq!(applied.len(), 1, "{number} carries exactly one ruling");
        assert_eq!(
            applied[0].outcome(),
            Outcome::Corrected,
            "{number}: {}",
            applied[0]
        );
        assert_eq!(core.card_type, CardType::Option, "{number} is an Option");
    }
}

// ---------- Japanese (digimoncard.com) — same popupCol structure ----------

#[test]
fn ja_parses_with_japanese_labels() {
    let cards = parser::parse_cards(
        &read("ja_503038.html"),
        &ParserKind::PopupCol(parser::JA),
        "ja",
        None,
    );
    assert!(cards.len() >= 140, "got {}", cards.len());
    assert!(cards.iter().all(|c| c.localization.language == "ja"));

    let egg = find(&cards, "BT25-001");
    assert_eq!(egg.localization.name, "トコモン");
    assert_eq!(egg.core.card_type, CardType::DigiEgg); // デジタマ
    assert_eq!(egg.core.level, Some(2));
    assert_eq!(egg.core.colors, vec![Color::Red]); // 色: 赤 (class cardColor_red)
    assert_eq!(egg.core.form.as_deref(), Some("幼年期"));
    assert!(
        egg.localization
            .digi_types
            .contains(&"レッサー型".to_string())
    );
    // Japanese effect labels (効果/進化元効果) must have matched somewhere.
    assert!(cards.iter().any(|c| c.localization.effect.is_some()));
}

// ---------- Traditional Chinese (hk.digimoncard.com) — card_detail ----------

#[test]
fn zh_hant_parses_card_detail() {
    let cards = parser::parse_cards(
        &read("zh_hant_507038.html"),
        &ParserKind::CardDetail,
        "zh-Hant",
        None,
    );
    assert!(cards.len() >= 140, "got {}", cards.len());
    assert!(cards.iter().all(|c| c.localization.language == "zh-Hant"));

    let g = find(&cards, "BT25-007");
    assert_eq!(g.localization.name, "蓋奇獸");
    assert_eq!(g.core.card_type, CardType::Digimon); // 數碼寶貝
    assert_eq!(g.core.level, Some(3));
    assert_eq!(g.core.colors, vec![Color::Red]);
    assert_eq!(g.core.dp, Some(2000));
    assert_eq!(g.core.play_cost, Some(3));
    assert!(g.localization.effect.as_deref().unwrap().contains("登場時"));
    assert!(
        g.localization
            .inherited_effect
            .as_deref()
            .unwrap()
            .contains("連線")
    );
}

// ---------- Which face is which, and what the faces disagree about ----------

fn ja_cards(html: &str) -> Vec<ParsedCard> {
    parser::parse_cards(html, &ParserKind::PopupCol(parser::JA), "ja", None)
}

fn zh_hant_cards(html: &str) -> Vec<ParsedCard> {
    parser::parse_cards(html, &ParserKind::CardDetail, "zh-Hant", None)
}

fn faces<'a>(cards: &'a [ParsedCard], number: &str) -> Vec<&'a ParsedCard> {
    cards
        .iter()
        .filter(|c| c.core.card_number == number)
        .collect()
}

/// Real markup, both `popupCol` sites: the `_Pn` faces read as tagged, the rest as unmarked,
/// and nothing reads as unidentifiable. Only the unmarked ones may define a card.
#[test]
fn print_identity_separates_the_faces_on_real_pages() {
    for (label, cards, tagged_faces) in [
        ("en", en_cards(&read("set_522025.html")), 48),
        ("ja", ja_cards(&read("ja_503038.html")), 39),
        ("zh-Hant", zh_hant_cards(&read("zh_hant_507038.html")), 39),
    ] {
        let unknown = cards
            .iter()
            .filter(|c| c.print == PrintIdentity::Unknown)
            .count();
        let tagged = cards
            .iter()
            .filter(|c| matches!(c.print, PrintIdentity::Tagged(_)))
            .count();
        assert_eq!(unknown, 0, "{label}: every face on a live page is readable");
        assert_eq!(tagged, tagged_faces, "{label}: tagged faces");
        assert!(
            cards
                .iter()
                .all(|c| c.print.defines_the_card() != matches!(c.print, PrintIdentity::Tagged(_))),
            "{label}: exactly the untagged faces may define a card"
        );
    }

    // A number with two alt-arts: one unmarked face plus `_P1` and `_P2`, all three sharing
    // the number and so the same `cards` row.
    let en = en_cards(&read("set_522025.html"));
    let mut ids: Vec<PrintIdentity> = faces(&en, "BT18-040").iter().map(|c| c.print).collect();
    ids.sort_by_key(|p| p.parallel_index());
    assert_eq!(
        ids,
        vec![
            PrintIdentity::Unmarked,
            PrintIdentity::Tagged(1),
            PrintIdentity::Tagged(2)
        ]
    );
}

/// The hazard the three-outcome type exists for: strip the attribute the suffix rides on and
/// every face must become unidentifiable — NOT the unmarked one. With the old
/// `attr("id").unwrap_or_default()` / `unwrap_or(0)` reading, all 192 en faces and all 143
/// zh-Hant faces would report as the unmarked face and regain the right to overwrite the card.
#[test]
fn a_face_whose_identity_cannot_be_read_never_counts_as_unmarked() {
    // popupCol reads the element id.
    let stripped = Regex::new(r#"(<div class="popupCol")[^>]*(>)"#)
        .unwrap()
        .replace_all(&read("set_522025.html"), "$1$2")
        .to_string();
    let cards = en_cards(&stripped);
    assert!(cards.len() >= 190, "still parses: got {}", cards.len());
    assert!(
        cards.iter().all(|c| c.print == PrintIdentity::Unknown),
        "an absent id identifies nothing"
    );
    assert!(
        !cards.iter().any(|c| c.print.defines_the_card()),
        "and nothing unidentifiable may define a card"
    );

    // card_detail reads the image src: rename the attribute so the tag is still a well-formed
    // `<img>` (deleting it outright would change what the parser walks, not what it reads).
    let no_src = Regex::new(r#"(<img[^>]*?)\ssrc=""#)
        .unwrap()
        .replace_all(&read("zh_hant_507038.html"), "$1 data-src=\"")
        .to_string();
    let cards = zh_hant_cards(&no_src);
    assert!(cards.len() >= 140, "still parses: got {}", cards.len());
    assert!(cards.iter().all(|c| c.print == PrintIdentity::Unknown));
    assert!(!cards.iter().any(|c| c.print.defines_the_card()));
}

/// The detector bites on captured pages, not just on hand-built fixtures. hk. prints two
/// data-entry errors on this page's tagged faces: `BT25-044_P1` repeats the digivolve line
/// into the second slot, and `BT25-061_P1` leaves the play-cost cell blank. Both are reported
/// with the value each face carries, and neither is adjudicated.
#[test]
fn faces_that_contradict_each_other_are_reported_from_a_captured_page() {
    let cards = zh_hant_cards(&read("zh_hant_507038.html"));
    let found = disagreements(&cards);
    let lines: Vec<String> = found.iter().map(|d| d.to_string()).collect();
    assert_eq!(
        lines,
        vec![
            r#"BT25-044 digivolve_requirements: unmarked face = "- Lv.5 cost 4", tagged face _P1 = "- Lv.5 cost 4 | - Lv.5 cost 4""#,
            r#"BT25-061 play_cost: unmarked face = "3", tagged face _P1 = "-""#,
        ],
        "got {found:#?}"
    );
    for d in &found {
        assert_eq!(d.baseline, PrintIdentity::Unmarked);
        assert_eq!(d.other, PrintIdentity::Tagged(1));
    }
}

/// The false-positive half: 192 en faces and 143 ja faces of the same numbers agree on every
/// language-neutral field, so the detector reports nothing. A detector that fired on these
/// would drown the real list.
#[test]
fn faces_that_agree_on_a_captured_page_are_not_reported() {
    for (label, cards) in [
        ("en", en_cards(&read("set_522025.html"))),
        ("ja", ja_cards(&read("ja_503038.html"))),
    ] {
        let found = disagreements(&cards);
        assert!(
            cards
                .iter()
                .filter(|c| matches!(c.print, PrintIdentity::Tagged(_)))
                .count()
                >= 39,
            "{label}: the page really does carry tagged faces to compare"
        );
        assert!(found.is_empty(), "{label}: {found:#?}");
    }
}

/// The site's own per-face errata marker, read from a captured page.
///
/// `BT18-099`'s `Notes` cell carries `<a href='/rule/errata_card/index.php#BT18-099'>Errata
/// Card</a>`; it is the only face on this 193-card page that does. Exactly one hit is the
/// assertion that matters — a detector that matched the whole page rather than the face would
/// mark all 193, and a report where every card is errata'd rules out nothing.
#[test]
fn the_sites_own_errata_marker_is_read_per_face() {
    let cards = en_cards(&read("set_522025.html"));
    let marked: Vec<&str> = cards
        .iter()
        .filter(|c| c.errata_marked)
        .map(|c| c.core.card_number.as_str())
        .collect();
    assert_eq!(marked, vec!["BT18-099"], "of {} faces", cards.len());
}

/// The cross-reference the ruling depends on, end to end: the parsed faces of a captured page,
/// the real errata index page, and a report line that says which of the two a human is looking
/// at. `BT18-099` is on the index AND marked on its own page; nothing else on the page is
/// either. Neither side is fetched — both are committed fixtures.
#[test]
fn the_errata_cross_reference_annotates_only_the_errata_card() {
    let index = ErrataIndex::parse(&read("errata_index.html"));
    assert!(index.contains("BT18-099"));

    let marked = en_cards(&read("set_522025.html"))
        .into_iter()
        .find(|c| c.core.card_number == "BT18-099")
        .expect("BT18-099 on this page");
    assert!(marked.errata_marked);

    // Two disagreements, identical in shape; only the errata'd one may be annotated.
    let on_index = card_sync::disagreement::Disagreement {
        card_number: "BT18-099".to_string(),
        field: "level",
        baseline: PrintIdentity::Unmarked,
        baseline_value: "6".to_string(),
        baseline_errata: marked.errata_marked,
        other: PrintIdentity::Tagged(1),
        other_value: "7".to_string(),
        other_errata: false,
    };
    let plain = card_sync::disagreement::Disagreement {
        card_number: "EX4-050".to_string(),
        baseline_errata: false,
        ..on_index.clone()
    };
    let lines = errata::annotate(&[on_index, plain], &index);
    assert_eq!(
        lines[0],
        "BT18-099 level: unmarked face = \"6\", tagged face _P1 = \"7\"   [ON THE OFFICIAL \
         ERRATA INDEX; the site's Notes cell marks the unmarked face]",
    );
    assert_eq!(
        lines[1], "EX4-050 level: unmarked face = \"6\", tagged face _P1 = \"7\"",
        "a card the index does not name gets no annotation"
    );
}

/// The whole cross-reference on real data: real captured pages parsed, real disagreements
/// found, real index page consulted. Neither of the two cards hk. contradicts itself on is on
/// the errata index, so both lines go out plain — which is the answer a human needs, because it
/// says the tagged face is the one to distrust.
#[test]
fn the_real_captured_disagreements_are_not_errata_cases() {
    let cards = zh_hant_cards(&read("zh_hant_507038.html"));
    let index = ErrataIndex::parse(&read("errata_index.html"));
    assert_eq!(
        errata::annotate(&disagreements(&cards), &index),
        vec![
            r#"BT25-044 digivolve_requirements: unmarked face = "- Lv.5 cost 4", tagged face _P1 = "- Lv.5 cost 4 | - Lv.5 cost 4""#,
            r#"BT25-061 play_cost: unmarked face = "3", tagged face _P1 = "-""#,
        ]
    );
}

#[test]
fn dual_d_badge_is_not_a_numeric_play_cost() {
    for (file, kind, lang) in [
        ("ja_st23_09.html", ParserKind::PopupCol(parser::JA), "ja"),
        ("en_st23_09.html", ParserKind::PopupCol(parser::EN), "en"),
        ("hant_st23_09.html", ParserKind::CardDetail, "zh-Hant"),
    ] {
        let cards = parser::parse_cards(&read(file), &kind, lang, None);
        assert!(!cards.is_empty(), "{lang}");
        for card in cards {
            assert_eq!(card.core.card_number, "ST23-09");
            assert_eq!(
                card.core.play_cost, None,
                "{lang}: D is not the Option use cost 5"
            );
            assert_eq!(card.core.dp, Some(12000));
        }
    }
}
