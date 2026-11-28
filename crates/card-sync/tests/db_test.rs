//! Integration tests over migrated Postgres. Generic fixtures use DATABASE_URL.
//! The structured-field test requires an empty, disposable
//! STRUCTURED_DATA_TEST_DATABASE_URL instead.

use card_sync::parser::{self, ParserKind};
use domain::{ParsedCard, PrintIdentity};
use repo::UnitOfWork;
use sea_orm::{ColumnTrait, Database, EntityTrait, PaginatorTrait, QueryFilter};

/// The rulings this test writes with: none. It asserts what the SITE's pages produce, so a
/// correction committed later must not change what it measures.
fn no_overrides() -> card_sync::print_override::Overrides {
    card_sync::print_override::Overrides::default()
}

fn fixture_cards() -> Vec<ParsedCard> {
    let html = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/set_522025.html"
    ))
    .expect("fixture");
    parser::parse_cards(
        &html,
        &ParserKind::PopupCol(parser::EN),
        "en",
        Some("test://fixture"),
    )
}

/// Numbers this page shows an unmarked face for. The other two (`BT17-008`, `EX2-073`) are
/// cards from earlier sets that BT18 reprints as alt-art only — the page carries their tagged
/// face and nothing else.
fn numbers_with_an_unmarked_face(cards: &[ParsedCard]) -> std::collections::HashSet<String> {
    cards
        .iter()
        .filter(|c| c.print.defines_the_card())
        .map(|c| c.core.card_number.clone())
        .collect()
}

#[tokio::test]
#[ignore = "requires DATABASE_URL + a migrated Postgres"]
async fn upserts_fixture_and_is_idempotent() {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let uow = UnitOfWork::new(Database::connect(&url).await.expect("connect"));

    let cards = fixture_cards();
    assert!(cards.len() >= 190);
    let defined = numbers_with_an_unmarked_face(&cards);

    // Upsert twice — must be idempotent (no duplicates).
    let first = card_sync::sync::upsert_cards(&uow, &cards, &no_overrides())
        .await
        .unwrap();
    let after_first = entity::cards::Entity::find().count(uow.db()).await.unwrap();
    card_sync::sync::upsert_cards(&uow, &cards, &no_overrides())
        .await
        .unwrap();
    let after_second = entity::cards::Entity::find().count(uow.db()).await.unwrap();

    assert_eq!(after_first, after_second, "upsert must not duplicate rows");
    assert_eq!(
        after_first,
        defined.len() as u64,
        "one cards row per number with an unmarked face — and none for the alt-art-only ones"
    );
    assert_eq!(first.defined_by_unmarked, defined.iter().cloned().collect());
}

/// The gate, end to end: a number the page shows only as a tagged face gets no `cards` row and
/// no localization either. Nothing silently invents the card from the face Bandai prints its
/// typos on, and nothing crashes on the localization foreign key.
#[tokio::test]
#[ignore = "requires DATABASE_URL + a migrated Postgres"]
async fn a_number_seen_only_as_a_tagged_face_writes_nothing_at_all() {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let uow = UnitOfWork::new(Database::connect(&url).await.expect("connect"));

    let cards = fixture_cards();
    let alt_only: Vec<&str> = ["BT17-008", "EX2-073"].into();
    for number in &alt_only {
        let faces: Vec<&ParsedCard> = cards
            .iter()
            .filter(|c| c.core.card_number == *number)
            .collect();
        assert!(!faces.is_empty(), "{number} is on this page");
        assert!(
            faces
                .iter()
                .all(|f| matches!(f.print, PrintIdentity::Tagged(_))),
            "{number} appears only as a tagged face on this page"
        );
    }

    let summary = card_sync::sync::upsert_cards(&uow, &cards, &no_overrides())
        .await
        .unwrap();
    assert_eq!(
        summary.skipped_no_core.iter().cloned().collect::<Vec<_>>(),
        alt_only,
        "the run names the cards it could not write"
    );
    for number in &alt_only {
        assert!(
            entity::cards::Entity::find_by_id(number.to_string())
                .one(uow.db())
                .await
                .unwrap()
                .is_none(),
            "{number} must not be conjured out of its alt-art face"
        );
        assert_eq!(
            entity::card_localizations::Entity::find()
                .filter(entity::card_localizations::Column::CardNumber.eq(*number))
                .count(uow.db())
                .await
                .unwrap(),
            0,
            "{number}'s localization goes with the row that was never created"
        );
    }
}

/// The columns the tagged face may not touch. Both faces claim the same number; the row must
/// hold what the unmarked one printed, whichever order they are handed over in.
#[tokio::test]
#[ignore = "requires DATABASE_URL + a migrated Postgres"]
async fn the_tagged_face_never_overwrites_what_the_unmarked_one_defined() {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let uow = UnitOfWork::new(Database::connect(&url).await.expect("connect"));

    let cards = fixture_cards();
    let unmarked = cards
        .iter()
        .find(|c| c.core.card_number == "BT18-040" && c.print.defines_the_card())
        .expect("BT18-040's unmarked face")
        .clone();

    // The EX4-050 shape, built from this card: the tagged face carries a wrong level and DP.
    let mut tagged = unmarked.clone();
    tagged.print = PrintIdentity::Tagged(1);
    tagged.localization.parallel_id = 1;
    tagged.core.level = Some(3);
    tagged.core.dp = Some(1);

    for order in [
        vec![unmarked.clone(), tagged.clone()],
        vec![tagged.clone(), unmarked.clone()],
    ] {
        card_sync::sync::upsert_cards(&uow, &order, &no_overrides())
            .await
            .unwrap();
        let row = entity::cards::Entity::find_by_id("BT18-040".to_string())
            .one(uow.db())
            .await
            .unwrap()
            .expect("the row the unmarked face defined");
        assert_eq!(row.level, unmarked.core.level);
        assert_eq!(row.dp, unmarked.core.dp);
        // The tagged face still gets its own artwork's localization row.
        assert_eq!(
            entity::card_localizations::Entity::find()
                .filter(entity::card_localizations::Column::CardNumber.eq("BT18-040"))
                .filter(entity::card_localizations::Column::ParallelId.eq(1))
                .count(uow.db())
                .await
                .unwrap(),
            1,
            "the gate covers the neutral columns, not the alt-art's own text"
        );
    }
}

#[tokio::test]
#[ignore = "requires disposable STRUCTURED_DATA_TEST_DATABASE_URL"]
async fn structured_field_corrections_repair_legacy_rows_and_replay_idempotently() {
    let url = std::env::var("STRUCTURED_DATA_TEST_DATABASE_URL").expect("dedicated database");
    assert!(
        url.starts_with("postgres://card_data_test:card_data_test@127.0.0.1:")
            && url.ends_with("/card_data_test")
    );
    let uow = UnitOfWork::new(Database::connect(&url).await.unwrap());
    let corpus = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../storage/cards.jsonl"
    ))
    .unwrap();
    let targets = [
        "P-009", "BT26-097", "BT26-098", "BT26-099", "BT26-100", "BT26-101", "BT26-102",
    ];
    let mut source = Vec::new();
    for line in corpus.lines() {
        let row: serde_json::Value = serde_json::from_str(line).unwrap();
        let number = row["card_number"].as_str().unwrap();
        if !targets.contains(&number) {
            continue;
        }
        let core: domain::CardCore = serde_json::from_value(row.clone()).unwrap();
        for (language, original) in row["localizations"].as_object().unwrap() {
            let mut loc = original.clone();
            loc["language"] = language.clone().into();
            loc["parallel_id"] = 0.into();
            loc["image_path"] = serde_json::Value::Null;
            loc["source_url"] = serde_json::Value::Null;
            let mut card = ParsedCard {
                core: core.clone(),
                localization: serde_json::from_value(loc).unwrap(),
                print: PrintIdentity::Unmarked,
                errata_marked: false,
                image_src: None,
            };
            if number.starts_with("BT26-") && language == "en" {
                card.core.card_type = domain::CardType::Tamer;
            }
            if number == "P-009" && language == "zh-Hans" {
                card.localization.digi_types = vec!["哺乳类型".into()];
            }
            source.push(card);
        }
    }
    assert_eq!(
        source
            .iter()
            .map(|c| &c.core.card_number)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        7
    );
    assert_eq!(
        entity::cards::Entity::find().count(uow.db()).await.unwrap(),
        0,
        "disposable database must start empty"
    );
    card_sync::sync::upsert_cards(&uow, &source, &no_overrides())
        .await
        .unwrap();
    let before = repo::card::list_all_with_localizations(uow.db())
        .await
        .unwrap();
    assert_eq!(before.len(), 7);
    for (card, locs) in &before {
        if card.card_number.starts_with("BT26-") {
            assert_eq!(card.card_type, "tamer");
        } else {
            assert_eq!(
                locs.iter()
                    .find(|l| l.language == "zh-Hans")
                    .unwrap()
                    .digi_types,
                serde_json::json!(["哺乳类型"])
            );
        }
    }
    let incoming: Vec<_> = source
        .into_iter()
        .filter(|c| {
            (c.core.card_number.starts_with("BT26-") && c.localization.language == "en")
                || (c.core.card_number == "P-009" && c.localization.language == "zh-Hans")
        })
        .collect();
    assert_eq!(incoming.len(), 7);
    for _ in 0..2 {
        let summary = card_sync::sync::upsert_cards(
            &uow,
            &incoming,
            card_sync::print_override::committed().unwrap(),
        )
        .await
        .unwrap();
        assert_eq!(summary.overrides_applied.len(), 7);
        assert!(summary.overrides_in_doubt.is_empty());
        let after = repo::card::list_all_with_localizations(uow.db())
            .await
            .unwrap();
        assert_eq!(after.len(), before.len());
        for (card, locs) in after {
            let (old_core, old_locs) = before
                .iter()
                .find(|(c, _)| c.card_number == card.card_number)
                .unwrap();
            let mut expected_core = old_core.clone();
            if card.card_number.starts_with("BT26-") {
                expected_core.card_type = "option".into();
            }
            assert_eq!(card, expected_core);
            assert_eq!(locs.len(), old_locs.len());
            for loc in locs {
                let mut expected = old_locs
                    .iter()
                    .find(|l| l.language == loc.language && l.parallel_id == loc.parallel_id)
                    .unwrap()
                    .clone();
                if card.card_number == "P-009" && loc.language == "zh-Hans" {
                    expected.digi_types = serde_json::json!(["爬虫类型"]);
                }
                assert_eq!(loc, expected);
            }
        }
    }
}
