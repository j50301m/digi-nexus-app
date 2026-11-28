//! Public search responses over explicit disposable services and fixed source data.
use super::*;
use axum::http::Request;
use serde_json::Value;
use std::net::SocketAddr;
use tower::ServiceExt;

#[tokio::test]
#[ignore = "requires prepared disposable SEARCH_COMPAT_TEST services"]
async fn search_responses_keep_the_fixed_sdk_contract() {
    let meili_url = std::env::var("SEARCH_COMPAT_TEST_URL").expect("dedicated Meilisearch URL");
    let address: SocketAddr = meili_url.strip_prefix("http://").unwrap().parse().unwrap();
    assert!(address.ip().is_loopback() && address.port() != 7700);
    let key = std::env::var("SEARCH_COMPAT_TEST_KEY").expect("dedicated key");
    assert_eq!(key, "search-compat-test-public-compatibility-key");
    let database_url =
        std::env::var("SEARCH_COMPAT_TEST_DATABASE_URL").expect("dedicated database URL");
    assert!(
        database_url.starts_with("postgres://search_compat_test:")
            && database_url.contains("@127.0.0.1:")
            && database_url.ends_with("/search_compat_test_compat")
    );
    let redis_url = std::env::var("SEARCH_COMPAT_TEST_REDIS_URL").expect("dedicated Redis URL");
    assert!(redis_url.starts_with("redis://127.0.0.1:"));
    let mut cfg = config::AppConfig::init();
    cfg.erasure_journal_dir = crate::state::test_erasure_journal();
    cfg.database_url = database_url;
    cfg.redis_url = redis_url;
    cfg.meili_url = meili_url;
    cfg.meili_master_key = key;
    cfg.smtp_url.clear();
    let app = router(AppState::from_config(&cfg).await.unwrap());
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/search-sdk-http.json")).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 13);
    for case in cases {
        let path = case["path"].as_str().unwrap();
        assert!(path.starts_with("/v1/cards/search?"));
        let response = app
            .clone()
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(
            response.status().as_u16(),
            u16::try_from(case["status"].as_u64().unwrap()).unwrap()
        );
        let bytes = axum::body::to_bytes(response.into_body(), 1_000_000)
            .await
            .unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&bytes).unwrap(),
            case["body"],
            "{path}"
        );
    }
}
