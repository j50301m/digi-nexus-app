//! Explicitly run against empty, disposable Meilisearch 1.12 and Postgres services.
use meilisearch_sdk::{
    client::Client,
    errors::{Error, ErrorCode},
    tasks::Task,
};
use sea_orm::{ActiveModelTrait, ActiveValue::Set, Database, EntityTrait, PaginatorTrait};
use search::{SearchClient, SearchDoc, SearchError, SearchParams};
use serde_json::{Value, json};
use std::{collections::BTreeMap, net::SocketAddr, path::Path, time::Duration};

async fn complete(client: &Client, task: Task) -> Task {
    tokio::time::timeout(
        Duration::from_secs(15),
        task.wait_for_completion(
            client,
            Some(Duration::from_millis(10)),
            Some(Duration::from_secs(10)),
        ),
    )
    .await
    .unwrap()
    .unwrap()
}

async fn latest(client: &Client) -> u32 {
    client.get_tasks().await.unwrap().results[0].get_uid()
}

async fn successful_since(client: &Client, after: Option<u32>) -> usize {
    let tasks: Vec<_> = client
        .get_tasks()
        .await
        .unwrap()
        .results
        .into_iter()
        .filter(|task| after.is_none_or(|uid| task.get_uid() > uid))
        .collect();
    assert!(!tasks.is_empty());
    let count = tasks.len();
    for task in tasks {
        let done = complete(client, task).await;
        assert!(matches!(done, Task::Succeeded { .. }), "{done:?}");
    }
    count
}

async fn seed(db: &sea_orm::DatabaseConnection) {
    let fixture: Value = serde_json::from_str(include_str!("fixtures/seed.json")).unwrap();
    for card in fixture["cards"].as_array().unwrap() {
        let text = |key: &str| card[key].as_str().map(str::to_string);
        let number = |key: &str| card[key].as_i64().map(|n| i32::try_from(n).unwrap());
        entity::cards::ActiveModel {
            card_number: Set(text("card_number").unwrap()),
            colors: Set(card["colors"].clone()),
            card_type: Set(text("card_type").unwrap()),
            level: Set(number("level")),
            dp: Set(number("dp")),
            play_cost: Set(number("play_cost")),
            attribute: Set(text("attribute")),
            form: Set(text("form")),
            digivolve_requirements: Set(json!([])),
        }
        .insert(db)
        .await
        .unwrap();
        for print in card["prints"].as_array().unwrap() {
            let text = |key: &str| print[key].as_str().map(str::to_string);
            entity::card_localizations::ActiveModel {
                card_number: Set(card["card_number"].as_str().unwrap().into()),
                language: Set(text("language").unwrap()),
                parallel_id: Set(i32::try_from(print["parallel_id"].as_i64().unwrap()).unwrap()),
                name: Set(text("name").unwrap()),
                effect: Set(text("effect")),
                inherited_effect: Set(text("inherited_effect")),
                security_effect: Set(text("security_effect")),
                digi_types: Set(print["digi_types"].clone()),
                rarity: Set(text("rarity")),
                image_path: Set(text("image_path")),
                source_url: Set(None),
                ..Default::default()
            }
            .insert(db)
            .await
            .unwrap();
        }
    }
}

fn cases() -> Vec<(&'static str, SearchParams)> {
    let sorted = || SearchParams {
        sort: Some("card_number:asc".into()),
        page: 1,
        limit: 100,
        ..Default::default()
    };
    vec![
        ("all", sorted()),
        (
            "number",
            SearchParams {
                q: Some("ex12 9".into()),
                ..sorted()
            },
        ),
        (
            "zh-Hant",
            SearchParams {
                q: Some("火焰龍".into()),
                ..sorted()
            },
        ),
        (
            "ja",
            SearchParams {
                q: Some("共有".into()),
                ..sorted()
            },
        ),
        (
            "colors_and",
            SearchParams {
                colors: vec!["red".into(), "blue".into()],
                ..sorted()
            },
        ),
        (
            "types_and_rarities",
            SearchParams {
                card_types: vec!["tamer".into(), "option".into()],
                rarities: vec!["R".into(), "C".into()],
                ..sorted()
            },
        ),
        (
            "numeric_facets",
            SearchParams {
                levels: vec![3, 4],
                play_costs: vec![2, 4],
                ..sorted()
            },
        ),
        (
            "sort_level",
            SearchParams {
                colors: vec!["red".into()],
                sort: Some("level:desc".into()),
                ..sorted()
            },
        ),
        (
            "page_two",
            SearchParams {
                page: 2,
                limit: 2,
                ..sorted()
            },
        ),
        (
            "clamp",
            SearchParams {
                page: 0,
                limit: 0,
                ..sorted()
            },
        ),
        (
            "past_end",
            SearchParams {
                page: 999,
                limit: 2,
                ..sorted()
            },
        ),
        (
            "empty",
            SearchParams {
                q: Some("no-result-marker-622".into()),
                ..sorted()
            },
        ),
    ]
}

#[tokio::test]
#[ignore = "requires explicit disposable SEARCH_COMPAT_TEST_URL, KEY and DATABASE_URL"]
async fn sdk_preserves_meilisearch_112_contracts() {
    let url = std::env::var("SEARCH_COMPAT_TEST_URL").expect("dedicated Meilisearch URL");
    let address: SocketAddr = url.strip_prefix("http://").unwrap().parse().unwrap();
    assert!(address.ip().is_loopback() && address.port() != 7700);
    let key = std::env::var("SEARCH_COMPAT_TEST_KEY").expect("dedicated key");
    assert_eq!(key, "search-compat-test-public-compatibility-key");
    let db_url = std::env::var("SEARCH_COMPAT_TEST_DATABASE_URL").expect("dedicated Postgres URL");
    assert!(
        db_url.starts_with("postgres://search_compat_test:")
            && db_url.contains("@127.0.0.1:")
            && db_url.ends_with("/search_compat_test_compat")
    );
    let control = Client::new(&url, Some(&key)).unwrap();
    assert!(
        control
            .get_version()
            .await
            .unwrap()
            .pkg_version
            .starts_with("1.12.")
    );
    // Reject a non-empty destination before any destructive reindex call.
    assert!(control.get_indexes().await.unwrap().results.is_empty());
    let db = Database::connect(&db_url).await.unwrap();
    assert_eq!(entity::cards::Entity::find().count(&db).await.unwrap(), 0);
    seed(&db).await;
    let uow = repo::UnitOfWork::new(db);
    let client = SearchClient::connect(&url, Some(&key)).unwrap();
    assert_eq!(client.reindex(&uow).await.unwrap(), 6);
    assert_eq!(successful_since(&control, None).await, 3);
    assert_eq!(
        control
            .index("cards")
            .get_stats()
            .await
            .unwrap()
            .number_of_documents,
        6
    );
    let settings = control.index("cards").get_settings().await.unwrap();
    let mut results = BTreeMap::new();
    for (name, params) in cases() {
        results.insert(
            name,
            serde_json::to_value(client.search(&params).await.unwrap()).unwrap(),
        );
    }
    assert_eq!(results["all"]["hits"].as_array().unwrap().len(), 6);
    assert_eq!(results["colors_and"]["hits"][0]["id"], "EX12-009");
    assert_eq!(results["colors_and"]["total"], 1);
    assert_eq!(results["page_two"]["hits"].as_array().unwrap().len(), 2);
    assert_eq!(results["clamp"]["page"], 1);
    assert_eq!(results["clamp"]["limit"], 1);
    assert_eq!(results["empty"]["total"], 0);
    let index = control.index("cards");
    let facets = index
        .search()
        .with_facets(meilisearch_sdk::search::Selectors::Some(&[
            "colors",
            "card_type",
            "rarity",
        ]))
        .execute::<SearchDoc>()
        .await
        .unwrap()
        .facet_distribution
        .unwrap();
    assert_eq!(facets["colors"]["red"], 3);
    assert_eq!(facets["colors"]["blue"], 3);
    let observed = json!({"cases":results,"settings":{"searchable":settings.searchable_attributes,"filterable":settings.filterable_attributes,"sortable":settings.sortable_attributes},"facets":facets});
    let expected: Value = serde_json::from_str(
        &std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sdk_contract.json"),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(observed, expected);
    let error = client
        .search(&SearchParams {
            sort: Some("not_sortable:asc".into()),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert!(
        matches!(error, SearchError::Meili(Error::Meilisearch(e)) if e.error_code == ErrorCode::InvalidSearchSort)
    );
    let error = SearchClient::connect(&url, Some("incorrect-compat-key"))
        .unwrap()
        .search(&SearchParams::default())
        .await
        .unwrap_err();
    assert!(
        matches!(error, SearchError::Meili(Error::Meilisearch(e)) if e.error_code == ErrorCode::InvalidApiKey)
    );
    let error = control
        .index("missing_compat_index")
        .get_stats()
        .await
        .unwrap_err();
    assert!(matches!(error, Error::Meilisearch(e) if e.error_code == ErrorCode::IndexNotFound));
    let before = latest(&control).await;
    let mut replacement: SearchDoc =
        serde_json::from_value(observed["cases"]["all"]["hits"][0].clone()).unwrap();
    replacement.search_text = "replacementmarker622".into();
    client.replace_docs(&[replacement]).await.unwrap();
    assert_eq!(successful_since(&control, Some(before)).await, 1);
    assert_eq!(
        client
            .search(&SearchParams {
                q: Some("replacementmarker622".into()),
                limit: 20,
                ..Default::default()
            })
            .await
            .unwrap()
            .total,
        1
    );
    assert_eq!(index.get_stats().await.unwrap().number_of_documents, 6);
    let before = latest(&control).await;
    client.clear().await.unwrap();
    assert_eq!(successful_since(&control, Some(before)).await, 1);
    assert_eq!(
        client
            .search(&SearchParams {
                limit: 20,
                ..Default::default()
            })
            .await
            .unwrap()
            .total,
        0
    );
    let before = latest(&control).await;
    assert_eq!(client.reindex(&uow).await.unwrap(), 6);
    assert_eq!(successful_since(&control, Some(before)).await, 3);
    assert_eq!(
        serde_json::to_value(client.search(&cases().remove(0).1).await.unwrap()).unwrap(),
        observed["cases"]["all"]
    );
    let rejected = index
        .add_or_replace(&[json!({"title":"missing primary key"})], Some("id"))
        .await
        .unwrap();
    let failed = tokio::time::timeout(
        Duration::from_secs(15),
        rejected.wait_for_completion(
            &control,
            Some(Duration::from_millis(10)),
            Some(Duration::from_secs(10)),
        ),
    )
    .await
    .unwrap()
    .unwrap();
    assert!(
        matches!(failed, Task::Failed { content } if content.error.error_code == ErrorCode::MissingDocumentId)
    );
    assert_eq!(index.get_stats().await.unwrap().number_of_documents, 6);
}
