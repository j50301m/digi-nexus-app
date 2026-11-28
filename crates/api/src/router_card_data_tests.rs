//! Read corrected data through the real search, detail and battle-display paths.
use super::*;
use axum::http::Request;
use serde_json::Value;
use std::collections::HashSet;
use std::net::SocketAddr;
use std::time::{Duration, Instant};
use tower::ServiceExt;

async fn get(app: &Router, path: &str) -> Value {
    let response = app
        .clone()
        .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::OK, "{path}");
    let bytes = axum::body::to_bytes(response.into_body(), 1_000_000)
        .await
        .unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
#[ignore = "requires prepared disposable STRUCTURED_DATA_TEST services"]
async fn corrected_structured_fields_reach_search_details_and_battle_display() {
    let db = std::env::var("STRUCTURED_DATA_TEST_DATABASE_URL").expect("dedicated database");
    assert!(
        db.starts_with("postgres://card_data_test:card_data_test@127.0.0.1:")
            && db.ends_with("/card_data_test")
    );
    let meili = std::env::var("STRUCTURED_DATA_TEST_MEILI_URL").expect("dedicated search");
    let address: SocketAddr = meili.strip_prefix("http://").unwrap().parse().unwrap();
    assert!(address.ip().is_loopback() && address.port() != 7700);
    let redis = std::env::var("STRUCTURED_DATA_TEST_REDIS_URL").expect("dedicated Redis");
    let address: SocketAddr = redis.strip_prefix("redis://").unwrap().parse().unwrap();
    assert!(address.ip().is_loopback() && address.port() != 6379);
    let mut cfg = config::AppConfig::init();
    cfg.erasure_journal_dir = crate::state::test_erasure_journal();
    cfg.database_url = db;
    cfg.meili_url = meili;
    cfg.meili_master_key = "card-data-test-test-only-key".into();
    cfg.redis_url = redis;
    cfg.jwt_secret = "card-data-test-test-only-jwt".into();
    cfg.smtp_url.clear();
    cfg.otel_endpoint.clear();
    let state = AppState::from_config(&cfg).await.unwrap();
    assert_eq!(state.search.reindex(&state.uow).await.unwrap(), 7);
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        if state
            .search
            .search(&search::SearchParams {
                page: 1,
                limit: 20,
                ..Default::default()
            })
            .await
            .is_ok_and(|p| p.hits.len() == 7)
        {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "isolated index did not become ready"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let app = router(state.clone());
    let options = get(&app, "/v1/cards/search?q=BT26&type=option").await;
    let numbers: HashSet<_> = options["hits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["card_number"].as_str().unwrap().to_owned())
        .collect();
    let expected: HashSet<_> = (97..=102).map(|i| format!("BT26-{i:03}")).collect();
    assert_eq!(numbers, expected);
    assert!(
        get(&app, "/v1/cards/search?q=BT26&type=tamer").await["hits"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let p009 = get(&app, "/v1/cards/search?q=P-009").await;
    let hit = p009["hits"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["card_number"] == "P-009")
        .unwrap();
    assert_eq!(
        hit["langs"]["zh-Hans"]["digi_types"],
        serde_json::json!(["爬虫类型"])
    );
    for number in &expected {
        assert_eq!(
            get(&app, &format!("/v1/cards/{number}")).await["card_type"],
            "option"
        );
    }
    let detail = get(&app, "/v1/cards/P-009").await;
    let hans = detail["localizations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["language"] == "zh-Hans")
        .unwrap();
    assert_eq!(hans["digi_types"], serde_json::json!(["爬虫类型"]));
    let mut visible = expected.clone();
    visible.insert("P-009".into());
    for lang in ["en", "ja", "zh-Hant", "zh-Hans"] {
        for _ in 0..2 {
            let display = crate::handlers::display::enrich(&state, &visible, lang)
                .await
                .unwrap();
            assert_eq!(display.len(), 7);
            for number in &expected {
                assert_eq!(display[number].card_type, "option");
            }
            if lang == "zh-Hans" {
                assert_eq!(display["P-009"].digi_types, Some(vec!["爬虫类型".into()]));
            }
        }
    }
}
