use super::*;
use axum::{
    extract::ConnectInfo,
    http::{Request, StatusCode},
};
use serde_json::{Value, json};
use std::net::SocketAddr;
use tower::ServiceExt;
use uuid::Uuid;

fn fixture_config() -> config::AppConfig {
    let mut cfg = config::AppConfig::init();
    cfg.app_env = "development".into();
    cfg.database_url =
        std::env::var("PRODUCTION_SAFETY_TEST_DATABASE_URL").expect("dedicated database");
    assert!(cfg.database_url.ends_with("/production_safety_test"));
    cfg.redis_url = std::env::var("PRODUCTION_SAFETY_TEST_REDIS_URL").expect("dedicated Redis");
    cfg.meili_url =
        std::env::var("PRODUCTION_SAFETY_TEST_MEILI_URL").expect("dedicated Meilisearch");
    cfg.meili_master_key = "public-production-safety-test-meili-test-key".into();
    cfg.jwt_secret = "public-production-safety-test-test-signing-key-over-32-bytes".into();
    cfg.app_base_url = "http://localhost:5173".into();
    cfg.trusted_proxy_ips.clear();
    cfg.turnstile_site_key.clear();
    cfg.turnstile_secret_key.clear();
    cfg.smtp_url.clear();
    cfg.erasure_journal_dir = crate::state::test_erasure_journal();
    cfg
}

async fn request(
    app: &Router,
    method: &str,
    path: &str,
    token: Option<&str>,
    body: Value,
) -> (StatusCode, Value) {
    let mut request = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json")
        .extension(ConnectInfo(
            "192.0.2.10:6000".parse::<SocketAddr>().unwrap(),
        ));
    if let Some(token) = token {
        request = request.header("authorization", format!("Bearer {token}"));
    }
    let response = app
        .clone()
        .oneshot(request.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), 2 * 1024 * 1024)
        .await
        .unwrap();
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

#[tokio::test]
#[ignore = "requires isolated PRODUCTION_SAFETY_TEST_DATABASE_URL, PRODUCTION_SAFETY_TEST_REDIS_URL and PRODUCTION_SAFETY_TEST_MEILI_URL"]
async fn mail_failure_preserves_registration_and_verified_deck_gate() {
    let cfg = fixture_config();
    let state = AppState::from_config(&cfg).await.unwrap();
    let uow = state.uow.clone();
    let app = router(state);
    let email = format!("safety-{}@example.test", Uuid::new_v4());
    let body =
        json!({"email":email,"password":"public-test-password","display_name":"Safety test"});
    let (status, registered) = request(&app, "POST", "/v1/auth/register", None, body).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(registered["verification_mail"], "unavailable");
    let token = registered["token"].as_str().unwrap();
    let user = uow
        .user_repo()
        .find_by_email(&email)
        .await
        .unwrap()
        .unwrap();
    assert!(!user.email_verified);
    let code = deck_codec::encode(&deck_codec::Deck {
        name: "Test".into(),
        language: "en".into(),
        icon: None,
        digi_eggs: vec![],
        deck: vec![],
        sideboard: vec![],
    })
    .unwrap();
    let deck = uow
        .deck_repo()
        .insert(user.id, "Existing", &code)
        .await
        .unwrap();
    assert_eq!(
        request(&app, "GET", "/v1/decks", Some(token), Value::Null)
            .await
            .1
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        request(
            &app,
            "POST",
            "/v1/decks",
            Some(token),
            json!({"name":"Blocked","code":code})
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        request(
            &app,
            "PUT",
            &format!("/v1/decks/{}", deck.id),
            Some(token),
            json!({"name":"Blocked"})
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    let keys = ::auth::JwtKeys::new(&cfg.jwt_secret);
    let purpose = ::auth::issue_purpose_token(
        &keys,
        ::auth::Purpose::VerifyEmail,
        &user.email,
        &user.id.to_string(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
        1800,
    )
    .unwrap();
    assert_eq!(
        request(
            &app,
            "POST",
            "/v1/auth/verify",
            None,
            json!({"token":purpose})
        )
        .await,
        (StatusCode::OK, json!({"verified":true}))
    );
    assert_eq!(
        request(
            &app,
            "PUT",
            &format!("/v1/decks/{}", deck.id),
            Some(token),
            json!({"name":"Verified edit"})
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        request(
            &app,
            "POST",
            "/v1/decks",
            Some(token),
            json!({"name":"Allowed","code":code})
        )
        .await
        .0,
        StatusCode::CREATED
    );
    let changed_email = format!("changed-{}@example.test", Uuid::new_v4());
    let (status, updated) = request(
        &app,
        "PUT",
        "/v1/me",
        Some(token),
        json!({"change":"email","current_password":"public-test-password","email":changed_email}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["email"], changed_email);
    assert_eq!(updated["email_verified"], false);
    assert_eq!(updated["verification_mail"], "rate_limited");
    for address in [
        &changed_email,
        &format!("missing-{}@example.test", Uuid::new_v4()),
    ] {
        assert_eq!(
            request(
                &app,
                "POST",
                "/v1/auth/request-reset",
                None,
                json!({"email":address})
            )
            .await,
            (StatusCode::OK, json!({"accepted":true}))
        );
    }
}

#[tokio::test]
#[ignore = "requires isolated PRODUCTION_SAFETY_TEST services; production validation uses no external calls"]
async fn production_routes_and_registration_cannot_bypass_policy() {
    let mut cfg = fixture_config();
    cfg.app_env = "production".into();
    cfg.app_base_url = "https://game.example.com".into();
    cfg.smtp_url = "smtps://test:public-test-password@localhost:9".into();
    cfg.smtp_from = "sender@example.com".into();
    cfg.turnstile_site_key = "public-fixture-site".into();
    cfg.turnstile_secret_key = "private-fixture-secret".into();
    let state = AppState::from_config(&cfg).await.unwrap();
    let uow = state.uow.clone();
    let app = router(state);
    for path in [
        "/internal/playground/matches",
        "/internal/playground/matches/anything/review",
    ] {
        for method in ["GET", "POST"] {
            assert_eq!(
                request(&app, method, path, None, json!({})).await.0,
                StatusCode::NOT_FOUND
            );
        }
    }
    let (_, public) = request(&app, "GET", "/v1/auth/config", None, Value::Null).await;
    assert_eq!(public, json!({"turnstile_site_key":"public-fixture-site"}));
    for attempt in 0..11 {
        let email = format!("blocked-{}@example.test", Uuid::new_v4());
        let response=app.clone().oneshot(Request::post("/v1/auth/register").header("content-type","application/json")
            .header("x-forwarded-for",format!("198.51.100.{}",attempt+1))
            .extension(ConnectInfo("192.0.2.10:6000".parse::<SocketAddr>().unwrap()))
            .body(Body::from(json!({"email":email,"password":"public-test-password","display_name":"Blocked"}).to_string())).unwrap()).await.unwrap();
        assert_eq!(
            response.status(),
            if attempt < 10 {
                StatusCode::BAD_REQUEST
            } else {
                StatusCode::TOO_MANY_REQUESTS
            }
        );
        assert!(
            uow.user_repo()
                .find_by_email(&email)
                .await
                .unwrap()
                .is_none()
        );
    }
    let response = app
        .clone()
        .oneshot(
            Request::get("/v1/ws")
                .header("origin", "https://attacker.example.com")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    for (origin, allowed) in [
        ("https://game.example.com", true),
        ("https://attacker.example.com", false),
    ] {
        let response = app
            .clone()
            .oneshot(
                Request::get("/v1/auth/config")
                    .header("origin", origin)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let exposed_origin = response
            .headers()
            .get("access-control-allow-origin")
            .unwrap();
        assert_eq!(exposed_origin, "https://game.example.com");
        assert_eq!(exposed_origin == origin, allowed);
        assert_eq!(
            response
                .headers()
                .get("access-control-allow-credentials")
                .unwrap(),
            "true"
        );
    }
}

#[tokio::test]
#[ignore = "requires isolated PRODUCTION_SAFETY_TEST services and a controlled local SMTP stall"]
async fn reset_acceptance_does_not_wait_for_mail_or_reveal_busy_accounts() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let (accepted, connected) = tokio::sync::oneshot::channel();
    let server = tokio::spawn(async move {
        let (_socket, _) = listener.accept().await.unwrap();
        let _ = accepted.send(());
        tokio::time::sleep(std::time::Duration::from_secs(15)).await;
    });
    let mut cfg = fixture_config();
    cfg.smtp_url = format!("smtp://{address}");
    cfg.smtp_max_in_flight = 1;
    let state = AppState::from_config(&cfg).await.unwrap();
    let email = format!("reset-{}@example.test", Uuid::new_v4());
    let busy_email = format!("busy-reset-{}@example.test", Uuid::new_v4());
    for address in [&email, &busy_email] {
        state
            .uow
            .user_repo()
            .insert(address, "public-test-hash", "Reset fixture")
            .await
            .unwrap();
    }
    let app = router(state);
    for (index, address) in [
        &email,
        &busy_email,
        &format!("missing-{}@example.test", Uuid::new_v4()),
    ]
    .into_iter()
    .enumerate()
    {
        let response = tokio::time::timeout(
            std::time::Duration::from_secs(2),
            request(
                &app,
                "POST",
                "/v1/auth/request-reset",
                None,
                json!({"email":address}),
            ),
        )
        .await
        .expect("reset response must not wait for SMTP");
        assert_eq!(response, (StatusCode::OK, json!({"accepted":true})));
        if index == 0 {
            tokio::task::yield_now().await;
        }
    }
    tokio::time::timeout(std::time::Duration::from_secs(2), connected)
        .await
        .unwrap()
        .unwrap();
    server.abort();
}

#[tokio::test]
#[ignore = "requires isolated PRODUCTION_SAFETY_TEST services; captures a configured SMTP rejection"]
async fn configured_mail_rejection_never_logs_recipient_or_provider_secret() {
    use std::{
        io::Write,
        sync::{Arc, Mutex},
    };
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tracing::instrument::WithSubscriber;
    #[derive(Clone)]
    struct Writer(Arc<Mutex<Vec<u8>>>);
    impl Write for Writer {
        fn write(&mut self, value: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(value);
            Ok(value.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (socket, _) = listener.accept().await.unwrap();
        let (read, mut write) = socket.into_split();
        let mut reader = BufReader::new(read);
        write.write_all(b"220 localhost fixture\r\n").await.unwrap();
        let mut in_body = false;
        let mut body = String::new();
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).await.unwrap() == 0 {
                break;
            }
            let answer = if in_body {
                if line == ".\r\n" {
                    assert!(body.contains("/auth/verify"));
                    b"550 production-safety-test-provider-secret-canary\r\n".as_slice()
                } else {
                    body.push_str(&line);
                    continue;
                }
            } else if line.starts_with("DATA") {
                in_body = true;
                b"354 send message\r\n".as_slice()
            } else if line.starts_with("QUIT") {
                b"221 bye\r\n".as_slice()
            } else {
                b"250 localhost\r\n".as_slice()
            };
            write.write_all(answer).await.unwrap();
            if in_body && line == ".\r\n" {
                break;
            }
        }
    });
    let mut cfg = fixture_config();
    cfg.smtp_url = format!("smtp://{address}");
    let state = AppState::from_config(&cfg).await.unwrap();
    let app = router(state);
    let email = format!("private-recipient-canary-{}@example.test", Uuid::new_v4());
    let logs = Writer(Arc::new(Mutex::new(Vec::new())));
    let sink = logs.clone();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_writer(move || sink.clone())
        .finish();
    let (status, registered) = request(
        &app,
        "POST",
        "/v1/auth/register",
        None,
        json!({"email":email,"password":"public-test-password","display_name":"Private fixture"}),
    )
    .with_subscriber(subscriber)
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(registered["verification_mail"], "unavailable");
    server.await.unwrap();
    let text = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
    assert!(text.contains("auth mail send failed"));
    for forbidden in [
        &email,
        "production-safety-test-provider-secret-canary",
        "public-test-password",
        "?token=",
    ] {
        assert!(!text.contains(forbidden));
    }
}
