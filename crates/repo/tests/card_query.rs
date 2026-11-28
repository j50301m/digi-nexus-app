//! DB integration test for the batch card query backing enrichment.
//!
//! Ignored by default (CI needs no DB). Run manually against a migrated Postgres:
//!   DATABASE_URL=postgres://digimon:digimon@localhost:5434/digimon \
//!     cargo test -p repo --test card_query -- --ignored

use domain::{CardCore, CardLocalization, CardType, Color, DigivolveRequirement, PrintIdentity};
use repo::UnitOfWork;
use sea_orm::Database;
use serde_json::json;

#[tokio::test]
#[ignore = "requires DATABASE_URL + a migrated Postgres"]
async fn find_many_returns_requested_cards_and_skips_absent() {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let uow = UnitOfWork::new(Database::connect(&url).await.expect("connect"));
    let tx = uow.begin().await.expect("begin");
    let repo = tx.card_repo();
    let number = format!("query-{}", uuid::Uuid::new_v4());
    let core = CardCore {
        card_number: number.clone(),
        colors: vec![Color::Red, Color::Blue],
        card_type: CardType::Digimon,
        level: Some(4),
        dp: Some(5000),
        play_cost: None,
        attribute: None,
        form: Some("Champion".into()),
        digivolve_requirements: vec![DigivolveRequirement {
            colors: vec![Color::Red],
            level: Some(3),
            cost: Some(0),
        }],
    };
    assert!(
        repo.upsert_core(&core, true, PrintIdentity::Unmarked)
            .await
            .unwrap()
    );
    for (language, parallel_id, name) in [
        ("en", 0, "Database fixture"),
        ("en", 1, "Alternate art"),
        ("zh-Hant", 0, "資料庫測試"),
    ] {
        let mut loc = CardLocalization {
            language: language.into(),
            parallel_id,
            name: name.into(),
            effect: Some("effect".into()),
            inherited_effect: None,
            security_effect: None,
            digi_types: vec!["Trait".into()],
            rarity: None,
            image_path: Some("test/retained.webp".into()),
            source_url: None,
        };
        repo.upsert_localization(&number, &loc).await.unwrap();
        loc.effect = Some("updated".into());
        loc.image_path = None;
        repo.upsert_localization(&number, &loc).await.unwrap();
    }

    // Empty input short-circuits without touching the DB.
    let empty = repo
        .find_many_with_localizations(&[])
        .await
        .expect("empty query");
    assert!(empty.is_empty());

    // The query must return the seeded card once, even when its number repeats.
    let absent = format!("absent-{}", uuid::Uuid::new_v4());
    let req = vec![number.clone(), absent.clone(), number.clone()];
    let rows = repo
        .find_many_with_localizations(&req)
        .await
        .expect("batch query");

    let nums: std::collections::HashSet<_> =
        rows.iter().map(|(c, _)| c.card_number.clone()).collect();
    assert_eq!(nums, [number.clone()].into());
    assert_eq!(nums.len(), rows.len(), "one row per distinct card_number");
    let (card, locs) = &rows[0];
    assert_eq!(card.colors, json!(["red", "blue"]));
    assert_eq!(
        card.digivolve_requirements,
        serde_json::to_value(&core.digivolve_requirements).unwrap()
    );
    assert_eq!(card.play_cost, None);
    assert_eq!(card.attribute, None);
    assert_eq!((card.level, card.dp), (Some(4), Some(5000)));
    assert_eq!(locs.len(), 3, "upserts must not duplicate localized prints");
    let actual: std::collections::BTreeSet<_> = locs
        .iter()
        .map(|loc| (loc.language.as_str(), loc.parallel_id, loc.name.as_str()))
        .collect();
    assert_eq!(
        actual,
        [
            ("en", 0, "Database fixture"),
            ("en", 1, "Alternate art"),
            ("zh-Hant", 0, "資料庫測試")
        ]
        .into()
    );
    assert!(locs.iter().all(|loc| loc.id > 0
        && loc.effect.as_deref() == Some("updated")
        && loc.image_path.as_deref() == Some("test/retained.webp")
        && loc.inherited_effect.is_none()));
    assert!(
        repo.find_with_localizations(&absent)
            .await
            .unwrap()
            .is_none()
    );
    let (single, single_locs) = repo
        .find_with_localizations(&number)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(&single, card);
    let ids: std::collections::BTreeSet<_> = locs.iter().map(|loc| loc.id).collect();
    assert_eq!(
        single_locs
            .iter()
            .map(|loc| loc.id)
            .collect::<std::collections::BTreeSet<_>>(),
        ids
    );
    tx.rollback().await.unwrap();
    assert!(
        uow.card_repo()
            .find_with_localizations(&number)
            .await
            .unwrap()
            .is_none()
    );
}
