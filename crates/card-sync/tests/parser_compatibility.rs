//! Full-record fingerprints captured with the pre-upgrade parser. The original source fixtures
//! are fingerprinted too, so changing an input cannot silently redefine the expected output.

use std::path::PathBuf;

use card_sync::{
    cn_api,
    disagreement::disagreements,
    errata::{self, ErrataIndex},
    parser::{self, ParserKind},
};
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn digest(data: &impl Serialize) -> String {
    let mut value = serde_json::to_value(data).unwrap();
    value.sort_all_objects();
    hex::encode(Sha256::digest(serde_json::to_vec(&value).unwrap()))
}

fn input(name: &str) -> (String, String) {
    let bytes = std::fs::read(fixtures().join(name)).unwrap();
    let hash = hex::encode(Sha256::digest(&bytes));
    (String::from_utf8(bytes).unwrap(), hash)
}

fn corpus() -> Value {
    let (errata_html, errata_source) = input("errata_index.html");
    let errata = ErrataIndex::parse(&errata_html);
    assert!(!errata.is_empty());
    let mut cases = Vec::new();
    for (name, kind, lang) in [
        ("set_522025.html", ParserKind::PopupCol(parser::EN), "en"),
        (
            "en_option_trait.html",
            ParserKind::PopupCol(parser::EN),
            "en",
        ),
        (
            "en_lm_typed_as_digimon.html",
            ParserKind::PopupCol(parser::EN),
            "en",
        ),
        ("en_bt9_109.html", ParserKind::PopupCol(parser::EN), "en"),
        ("en_st23_09.html", ParserKind::PopupCol(parser::EN), "en"),
        ("ja_503038.html", ParserKind::PopupCol(parser::JA), "ja"),
        ("ja_st23_09.html", ParserKind::PopupCol(parser::JA), "ja"),
        ("zh_hant_507038.html", ParserKind::CardDetail, "zh-Hant"),
        ("zh_hant_bt9_109.html", ParserKind::CardDetail, "zh-Hant"),
        ("zh_hant_bt25_061.html", ParserKind::CardDetail, "zh-Hant"),
        ("hant_st23_09.html", ParserKind::CardDetail, "zh-Hant"),
    ] {
        let (html, source_hash) = input(name);
        let cards = parser::parse_cards(
            &html,
            &kind,
            lang,
            Some("https://example.invalid/captured-page"),
        );
        assert!(!cards.is_empty(), "nonempty positive control: {name}");
        let sets: Vec<Value> = parser::parse_set_list(&html)
            .into_iter()
            .map(|parser::SetRef { category, name }| json!({"category": category, "name": name}))
            .collect();
        let notes = disagreements(&cards);
        cases.push(json!({
            "fixture": name, "source_sha256": source_hash,
            "cards": cards.len(), "complete_cards_sha256": digest(&cards),
            "sets": sets.len(), "complete_sets_sha256": digest(&sets),
            "disagreements": notes.iter().map(ToString::to_string).collect::<Vec<_>>(),
            "annotated": errata::annotate(&notes, &errata),
        }));
    }
    let (cn_body, cn_source) = input("cn_weblist_sample.json");
    let (mut cards, pages) = cn_api::parse_page(&cn_body).unwrap();
    assert_eq!(cards.len(), 100);
    let raw_cn = digest(&cards);
    cn_api::assign_parallel_ids(&mut cards);
    let alt_input = r#"{"page":{"totalPage":1,"list":[
      {"model":"BT5-086","parallCard":"1","name":"奥米加兽"},
      {"model":"BT5-086","parallCard":"0","name":"奥米加兽"},
      {"model":"BT5-086_06","parallCard":"0","name":"奥米加兽"},
      {"model":"BT5-086_PB21","parallCard":"0","name":"奥米加兽"}
    ]}}"#;
    let (mut alts, _) = cn_api::parse_page(alt_input).unwrap();
    let raw_alts = digest(&alts);
    cn_api::assign_parallel_ids(&mut alts);
    let numbers: Vec<_> = errata.numbers().collect();
    json!({
        "html": cases,
        "errata": {"source_sha256": errata_source, "numbers": numbers},
        "cn": {"source_sha256": cn_source, "pages": pages, "raw_sha256": raw_cn, "assigned_sha256": digest(&cards)},
        "cn_alts": {"source_sha256": hex::encode(Sha256::digest(alt_input.as_bytes())), "raw_sha256": raw_alts, "assigned_sha256": digest(&alts)},
        "empty_html": parser::parse_cards("<html><title>unavailable</title></html>", &ParserKind::PopupCol(parser::EN), "en", None),
        "invalid_cn_is_error": cn_api::parse_page("not json").is_err(),
    })
}

#[test]
fn all_fixture_records_match_the_pre_upgrade_parser() {
    let expected: Value = serde_json::from_slice(
        &std::fs::read(fixtures().join("parser_compatibility.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        corpus(),
        expected["corpus"],
        "all ordered records and source bytes must match the old parser"
    );
}
