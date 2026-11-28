//! Offline test for the zh-Hans JSON mapping, against a real weblist page.

use card_sync::cn_api;
use domain::{CardType, Color};

#[test]
fn parses_weblist_fixture() {
    let json = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/cn_weblist_sample.json"
    ))
    .expect("fixture present");

    let (cards, total_pages) = cn_api::parse_page(&json).unwrap();
    // totalPage reflects the limit used when this fixture was saved (limit=100).
    assert!(total_pages >= 60, "totalPage was {total_pages}");
    assert_eq!(cards.len(), 100);
    assert!(cards.iter().all(|c| c.localization.language == "zh-Hans"));

    // A rookie Digimon with a digivolve requirement.
    let g = cards
        .iter()
        .find(|c| c.core.card_number == "BT1-009")
        .expect("BT1-009 present");
    assert_eq!(g.localization.name, "单角龙兽");
    assert_eq!(g.core.card_type, CardType::Digimon);
    assert_eq!(g.core.colors, vec![Color::Red]);
    assert_eq!(g.core.level, Some(3));
    assert_eq!(g.core.dp, Some(3000));
    assert_eq!(g.core.play_cost, Some(2));
    assert_eq!(g.localization.digi_types, vec!["小龙型".to_string()]);
    let req = &g.core.digivolve_requirements[0];
    assert_eq!(req.colors, vec![Color::Red]);
    assert_eq!(req.level, Some(2));
    assert_eq!(req.cost, Some(0));
    assert!(g.image_src.as_deref().unwrap().starts_with("https://"));

    // A Digi-Egg has no digivolve requirement.
    let egg = cards
        .iter()
        .find(|c| c.core.card_type == CardType::DigiEgg)
        .expect("an egg present");
    assert!(egg.core.digivolve_requirements.is_empty());
}

/// Alt-arts: the `_xxx` suffix is stripped to the canonical card_number, and
/// `parallel_id` is assigned per card (base first, then alts in order).
#[test]
fn strips_suffix_and_numbers_parallels() {
    // `parallCard`: "1" = base print, "0" = alt-art. The suffixed models and the
    // bare-model alt all belong to the same canonical `BT5-086`.
    let json = r#"{"page":{"totalPage":1,"list":[
      {"model":"BT5-086","parallCard":"1","name":"奥米加兽"},
      {"model":"BT5-086","parallCard":"0","name":"奥米加兽"},
      {"model":"BT5-086_06","parallCard":"0","name":"奥米加兽"},
      {"model":"BT5-086_PB21","parallCard":"0","name":"奥米加兽"}
    ]}}"#;

    let (mut cards, _) = cn_api::parse_page(json).unwrap();
    assert_eq!(cards.len(), 4);
    assert!(cards.iter().all(|c| c.core.card_number == "BT5-086"));

    cn_api::assign_parallel_ids(&mut cards);
    let mut ids: Vec<i32> = cards.iter().map(|c| c.localization.parallel_id).collect();
    ids.sort_unstable();
    assert_eq!(ids, vec![0, 1, 2, 3], "one base (0) + three alts");
    // The base print (the first entry, parallCard="1") keeps parallel_id 0.
    assert_eq!(cards[0].localization.parallel_id, 0);
}
