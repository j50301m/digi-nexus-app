//! Dedicated-service controls for shared admission, outage safety and unchanged games.

use crate::rate_limit::{Budget, RateLimiter};
use axum::body::{Body, to_bytes};
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use redis::AsyncCommands;
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use tower::ServiceExt;

fn redis_url() -> String {
    std::env::var("ABUSE_TEST_REDIS_URL").expect("dedicated test Redis")
}

pub(crate) fn config() -> config::AppConfig {
    let mut c = config::AppConfig::init();
    c.app_env = "development".into();
    c.database_url = std::env::var("ABUSE_TEST_DATABASE_URL").expect("dedicated database");
    assert!(
        c.database_url
            .rsplit('/')
            .next()
            .unwrap_or("")
            .starts_with("abuse_test_")
    );
    c.redis_url = redis_url();
    c.meili_url = std::env::var("ABUSE_TEST_MEILI_URL").expect("dedicated search");
    c.meili_master_key.clear();
    c.trusted_proxy_ips.clear();
    c.turnstile_site_key.clear();
    c.turnstile_secret_key.clear();
    c.smtp_url.clear();
    c.jwt_secret = "public-isolated-abuse-test-signing-key".into();
    c.erasure_journal_dir = crate::state::test_erasure_journal();
    c
}

#[tokio::test]
#[ignore = "requires isolated ABUSE_TEST_REDIS_URL"]
async fn redis_windows_are_atomic_shared_expiring_and_survive_api_restart() {
    let a = Arc::new(RateLimiter::connect(&redis_url()).await.unwrap());
    let b = Arc::new(RateLimiter::connect(&redis_url()).await.unwrap());
    let identity = uuid::Uuid::new_v4().to_string();
    let budget = Budget::new("control", &identity, 7, 60);
    let mut calls = Vec::new();
    for i in 0..32 {
        let limiter = if i % 2 == 0 { a.clone() } else { b.clone() };
        let budget = budget.clone();
        calls.push(tokio::spawn(async move {
            limiter.check(&[budget]).await.unwrap()
        }));
    }
    let mut allowed = 0;
    for call in calls {
        allowed += usize::from(call.await.unwrap());
    }
    assert_eq!(allowed, 7);
    let restarted = RateLimiter::connect(&redis_url()).await.unwrap();
    assert!(
        !restarted
            .check(std::slice::from_ref(&budget))
            .await
            .unwrap()
    );
    let fresh = Budget::new("control", &format!("{identity}:fresh"), 1, 60);
    assert!(!a.check(&[fresh.clone(), budget.clone()]).await.unwrap());
    assert!(b.check(&[fresh]).await.unwrap());
    let mut short = Budget::new("expiry", &identity, 1, 60);
    short.window = Duration::from_millis(50);
    assert!(a.check(std::slice::from_ref(&short)).await.unwrap());
    assert!(!b.check(std::slice::from_ref(&short)).await.unwrap());
    tokio::time::sleep(Duration::from_millis(75)).await;
    assert!(restarted.check(std::slice::from_ref(&short)).await.unwrap());
    let mut conn = redis::Client::open(redis_url())
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap();
    let ttl: i64 = conn.pttl(&budget.key).await.unwrap();
    assert!((0..=60000).contains(&ttl));
    assert_eq!(conn.zcard::<_, usize>(&budget.key).await.unwrap(), 7);
    assert!(!budget.key.contains(&identity));
}

#[tokio::test]
#[ignore = "requires isolated ABUSE_TEST_REDIS_URL"]
async fn anonymous_identity_churn_is_bounded_before_identity_keys() {
    let rl = RateLimiter::connect(&redis_url()).await.unwrap();
    let ip = uuid::Uuid::new_v4().to_string();
    let mut conn = redis::Client::open(redis_url())
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap();
    for n in 0..240 {
        let email = format!("{ip}-{n}@example.test");
        let accepted = crate::rate_limit::policy::login(&rl, &email, &ip)
            .await
            .unwrap();
        assert_eq!(accepted, n < 120);
        let exists: bool = conn
            .exists(Budget::new("login-email", &email, 5, 60).key)
            .await
            .unwrap();
        assert_eq!(exists, n < 120);
    }
    assert!(
        crate::rate_limit::policy::login(&rl, "other-member@example.test", "192.0.2.222")
            .await
            .unwrap()
    );
}

async fn request(
    app: &axum::Router,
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
            "192.0.2.169:5000".parse::<std::net::SocketAddr>().unwrap(),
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
    let bytes = to_bytes(response.into_body(), 2 * 1024 * 1024)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
#[ignore = "requires isolated ABUSE_TEST_DATABASE_URL, ABUSE_TEST_REDIS_URL and ABUSE_TEST_MEILI_URL"]
async fn limiter_outage_keeps_pure_reads_bounded_and_rejects_game_work_without_changes() {
    let state = crate::state::AppState::from_config(&config())
        .await
        .unwrap();
    let store = state.match_store.clone();
    let uow = state.uow.clone();
    let scenario = serde_json::from_value(json!({"phase":"Breeding", "players":[{},{}]})).unwrap();
    let mut record = live_match::scenario_record(&state.registry, &scenario).unwrap();
    record.origin.playground = true;
    let (id, _) = store.new_match(record).await.unwrap();
    let before = store.load_match(&id).await.unwrap().unwrap();
    let app = crate::router::router(state);
    let mut conn = redis::Client::open(redis_url())
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap();
    let broken_key = Budget::new("http-service", "all", 20000, 60).key;
    // Wrong-type failure affects only admission; the match store and database remain healthy.
    let _: () = conn
        .set(&broken_key, "isolated limiter fault")
        .await
        .unwrap();
    for path in ["/v1/meta/rules", "/v1/auth/config"] {
        assert_eq!(
            request(&app, "GET", path, None, Value::Null).await.0,
            StatusCode::OK
        );
    }
    for (method, path, body) in [
        ("GET", format!("/v1/matches/{id}"), Value::Null),
        (
            "POST",
            format!("/v1/matches/{id}/action"),
            json!({"action":"AdvancePhase"}),
        ),
        (
            "POST",
            "/v1/auth/register".into(),
            json!({"email":"outage@example.test","display_name":"Outage","password":"valid-password"}),
        ),
    ] {
        let (status, body) = request(&app, method, &path, None, body).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{method} {path}");
        assert_eq!(body["error"], "protection_unavailable");
    }
    assert!(
        uow.user_repo()
            .find_by_email("outage@example.test")
            .await
            .unwrap()
            .is_none()
    );
    let after = store.load_match(&id).await.unwrap().unwrap();
    assert_eq!(before.1, after.1);
    assert_eq!(
        serde_json::to_value(before.0).unwrap(),
        serde_json::to_value(after.0).unwrap()
    );
    for _ in 0..298 {
        request(&app, "GET", "/v1/meta/rules", None, Value::Null).await;
    }
    assert_eq!(
        request(&app, "GET", "/v1/meta/rules", None, Value::Null)
            .await
            .0,
        StatusCode::TOO_MANY_REQUESTS
    );
    let _: usize = conn.del(&broken_key).await.unwrap();
    assert_eq!(
        request(&app, "GET", &format!("/v1/matches/{id}"), None, Value::Null)
            .await
            .0,
        StatusCode::OK
    );
}

#[tokio::test]
#[ignore = "requires isolated ABUSE_TEST_DATABASE_URL, ABUSE_TEST_REDIS_URL and ABUSE_TEST_MEILI_URL"]
async fn member_budgets_do_not_share_an_account_quota_on_the_same_ip() {
    let state = crate::state::AppState::from_config(&config())
        .await
        .unwrap();
    let token = |id: &str| {
        auth::issue_session(
            &state.jwt_keys,
            id,
            "Control",
            chrono::Utc::now().timestamp() as u64,
            300,
        )
        .unwrap()
    };
    let first = token(&uuid::Uuid::new_v4().to_string());
    let second = token(&uuid::Uuid::new_v4().to_string());
    let app = crate::router::router(state);
    // Missing records are rejected by ownership, but still consume the actual game admission.
    for _ in 0..180 {
        assert_eq!(
            request(
                &app,
                "GET",
                "/v1/matches/quota-control",
                Some(&first),
                Value::Null
            )
            .await
            .0,
            StatusCode::UNAUTHORIZED
        );
    }
    assert_eq!(
        request(
            &app,
            "GET",
            "/v1/matches/quota-control",
            Some(&first),
            Value::Null
        )
        .await
        .0,
        StatusCode::TOO_MANY_REQUESTS
    );
    assert_eq!(
        request(
            &app,
            "GET",
            "/v1/matches/quota-control",
            Some(&second),
            Value::Null
        )
        .await
        .0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        request(
            &app,
            "POST",
            "/v1/auth/login",
            None,
            json!({"email":"not-real@example.test","password":"wrong-password"})
        )
        .await
        .0,
        StatusCode::UNAUTHORIZED
    );
}

pub(crate) async fn serve(state: crate::state::AppState) -> (String, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    crate::handlers::live::spawn_deliverer(state.clone());
    let task = tokio::spawn(async move {
        axum::serve(
            listener,
            crate::router::router(state)
                .into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .await
        .unwrap();
    });
    (format!("ws://{addr}/v1/ws"), task)
}

pub(crate) type TestSocket =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

pub(crate) async fn send(socket: &mut TestSocket, body: Value) {
    use futures_util::SinkExt;
    socket
        .send(tokio_tungstenite::tungstenite::Message::Text(
            body.to_string().into(),
        ))
        .await
        .unwrap();
}

pub(crate) async fn receive(socket: &mut TestSocket, kind: &str) -> Value {
    use futures_util::StreamExt;
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let frame = socket.next().await.expect("open socket").unwrap();
            if let Ok(text) = frame.into_text() {
                let value: Value = serde_json::from_str(&text).unwrap();
                if value["type"] == kind {
                    return value;
                }
            }
        }
    })
    .await
    .unwrap()
}

pub(crate) async fn hello(url: &str, token: &str) -> (TestSocket, String) {
    let (mut socket, _) = tokio_tungstenite::connect_async(url).await.unwrap();
    send(
        &mut socket,
        json!({"type":"Hello","token":token,"lang":"en"}),
    )
    .await;
    let synchronized = receive(&mut socket, "Synchronized").await;
    (
        socket,
        synchronized["sync_token"].as_str().unwrap().to_owned(),
    )
}

#[tokio::test]
#[ignore = "requires isolated ABUSE_TEST_DATABASE_URL, ABUSE_TEST_REDIS_URL and ABUSE_TEST_MEILI_URL"]
async fn real_sockets_preserve_remote_tabs_reject_inputs_and_resume_without_replaying() {
    let cfg = config();
    let a = crate::state::AppState::from_config(&cfg).await.unwrap();
    let b = crate::state::AppState::from_config(&cfg).await.unwrap();
    let mut users = Vec::new();
    let mut tokens = Vec::new();
    for _ in 0..2 {
        let user = a
            .uow
            .user_repo()
            .insert(
                &format!("socket-{}@example.test", uuid::Uuid::new_v4()),
                "unused",
                "Socket fixture",
            )
            .await
            .unwrap();
        a.uow.user_repo().set_email_verified(user.id).await.unwrap();
        tokens.push(
            auth::issue_session(
                &a.jwt_keys,
                &user.id.to_string(),
                "Socket fixture",
                chrono::Utc::now().timestamp() as u64,
                300,
            )
            .unwrap(),
        );
        users.push(user.id.to_string());
    }
    let room = a
        .live
        .create_room(&users[0], "Host", "Socket control", None)
        .await
        .unwrap();
    a.live
        .join_room(&users[1], "Guest", &room.id, None)
        .await
        .unwrap();
    for user in &users {
        a.live
            .pick_deck(
                user,
                &room.id,
                Some(crate::router::access_tests::deck_code()),
            )
            .await
            .unwrap();
        a.live.set_ready(user, &room.id, true).await.unwrap();
    }
    let game = a
        .live
        .rehydrate(&users[0])
        .await
        .unwrap()
        .unwrap()
        .game
        .unwrap();
    let original = a
        .match_store
        .load_match(&game.match_id)
        .await
        .unwrap()
        .unwrap();
    let (url_a, server_a) = serve(a.clone()).await;
    let (url_b, server_b) = serve(b.clone()).await;
    let seat = game.proj.output.decision.as_ref().unwrap().chooser;
    let (mut first, _) = hello(&url_a, &tokens[seat]).await;
    let (mut other_tab, sync_token) = hello(&url_b, &tokens[seat]).await;
    first.close(None).await.unwrap();
    tokio::time::sleep(Duration::from_millis(150)).await;
    let current = a.live.get_room(&room.id).await.unwrap().unwrap();
    assert_eq!(
        current.dc_deadlines[seat], None,
        "a healthy socket on another API keeps the seat online"
    );
    for _ in 0..360 {
        a.rate_limiter
            .check(&[Budget::new("ws-account", &users[seat], 360, 60)])
            .await
            .unwrap();
    }
    send(
        &mut other_tab,
        json!({"type":"Answer","room_id":room.id,"sync_token":sync_token,"answer":{"Bool":false}}),
    )
    .await;
    let rejected = receive(&mut other_tab, "Error").await;
    assert_eq!(rejected["code"], "RateLimited");
    let after = a
        .match_store
        .load_match(&game.match_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(original.1, after.1);
    assert_eq!(
        serde_json::to_value(original.0).unwrap(),
        serde_json::to_value(after.0).unwrap()
    );
    other_tab.close(None).await.unwrap();
    tokio::time::sleep(Duration::from_millis(150)).await;
    let deadline = a
        .live
        .get_room(&room.id)
        .await
        .unwrap()
        .unwrap()
        .dc_deadlines[seat]
        .expect("last connection starts grace");
    let left = deadline.saturating_sub(live_match::epoch_ms());
    assert!((88000..=90000).contains(&left));
    let (mut resumed, _) = hello(&url_a, &tokens[seat]).await;
    assert_eq!(
        a.live
            .get_room(&room.id)
            .await
            .unwrap()
            .unwrap()
            .dc_deadlines[seat],
        None
    );
    assert_eq!(
        a.match_store
            .load_match(&game.match_id)
            .await
            .unwrap()
            .unwrap()
            .1,
        original.1
    );
    resumed.close(None).await.unwrap();
    server_a.abort();
    server_b.abort();
}

#[tokio::test]
#[ignore = "requires isolated ABUSE_TEST_DATABASE_URL, ABUSE_TEST_REDIS_URL and ABUSE_TEST_MEILI_URL"]
async fn real_socket_input_size_and_unauthenticated_wait_are_bounded() {
    use futures_util::StreamExt;
    let state = crate::state::AppState::from_config(&config())
        .await
        .unwrap();
    let slots = state.rate_limiter.sockets.clone();
    let (url, server) = serve(state).await;
    let (mut oversized, _) = tokio_tungstenite::connect_async(&url).await.unwrap();
    send(
        &mut oversized,
        json!({"type":"Hello","token":"x".repeat(65536),"lang":"en"}),
    )
    .await;
    assert!(matches!(
        tokio::time::timeout(Duration::from_secs(2), oversized.next())
            .await
            .unwrap(),
        None | Some(Err(_))
    ));
    let (mut idle, _) = tokio_tungstenite::connect_async(&url).await.unwrap();
    let start = std::time::Instant::now();
    assert!(matches!(
        tokio::time::timeout(Duration::from_secs(12), idle.next())
            .await
            .unwrap(),
        None | Some(Err(_))
    ));
    assert!(start.elapsed() >= Duration::from_secs(9));
    tokio::time::timeout(Duration::from_secs(2), async {
        while slots.available_permits() != 256 {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    server.abort();
}

#[tokio::test]
#[ignore = "requires isolated ABUSE_TEST_DATABASE_URL, ABUSE_TEST_REDIS_URL and ABUSE_TEST_MEILI_URL"]
async fn real_http_rejects_oversized_input_and_saturated_password_work_before_writes() {
    let state = crate::state::AppState::from_config(&config())
        .await
        .unwrap();
    let password_slots = state
        .rate_limiter
        .passwords
        .clone()
        .acquire_many_owned(2)
        .await
        .unwrap();
    let uow = state.uow.clone();
    let (ws_url, server) = serve(state).await;
    let base = ws_url.replacen("ws://", "http://", 1).replace("/v1/ws", "");
    let tls = rustls::ClientConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .unwrap()
    .with_root_certificates(rustls::RootCertStore::from_iter(
        webpki_roots::TLS_SERVER_ROOTS.iter().cloned(),
    ))
    .with_no_client_auth();
    let client = reqwest::Client::builder()
        .tls_backend_preconfigured(tls)
        .build()
        .unwrap();
    let large = client
        .post(format!("{base}/v1/auth/register"))
        .header("content-type", "application/json")
        .body(json!({"password":"x".repeat(8192)}).to_string())
        .send()
        .await
        .unwrap();
    assert_eq!(large.status(), StatusCode::PAYLOAD_TOO_LARGE);
    let long_uri = client
        .get(format!("{base}/v1/cards/search?q={}", "x".repeat(4096)))
        .send()
        .await
        .unwrap();
    assert_eq!(long_uri.status(), StatusCode::URI_TOO_LONG);
    let response = client.post(format!("{base}/v1/auth/register")).header("content-type", "application/json").body(json!({"email":"saturated@example.test","display_name":"Saturated","password":"valid-password"}).to_string()).send().await.unwrap();
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(response.headers()["retry-after"], "60");
    assert_eq!(
        serde_json::from_str::<Value>(&response.text().await.unwrap()).unwrap()["error"],
        "resource_busy"
    );
    assert!(
        uow.user_repo()
            .find_by_email("saturated@example.test")
            .await
            .unwrap()
            .is_none()
    );
    drop(password_slots);
    server.abort();
}

#[tokio::test]
#[ignore = "requires isolated ABUSE_TEST_DATABASE_URL, ABUSE_TEST_REDIS_URL and ABUSE_TEST_MEILI_URL"]
async fn forged_forwarded_addresses_do_not_bypass_shared_registration_limits() {
    let state = crate::state::AppState::from_config(&config())
        .await
        .unwrap();
    let app = crate::router::router(state);
    for n in 0..12 {
        let request = Request::builder()
            .method("POST")
            .uri("/v1/auth/register")
            .header("content-type", "application/json")
            .header("x-forwarded-for", format!("203.0.113.{n}"))
            .extension(ConnectInfo(
                "192.0.2.123:5000".parse::<std::net::SocketAddr>().unwrap(),
            ))
            .body(Body::from(
                json!({"email":"bad","display_name":"Control","password":"valid-password"})
                    .to_string(),
            ))
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(
            response.status(),
            if n < 10 {
                StatusCode::BAD_REQUEST
            } else {
                StatusCode::TOO_MANY_REQUESTS
            }
        );
    }
}

#[tokio::test]
#[ignore = "requires isolated ABUSE_TEST_DATABASE_URL, ABUSE_TEST_REDIS_URL and ABUSE_TEST_MEILI_URL"]
async fn decoded_match_ids_share_the_same_budget() {
    let state = crate::state::AppState::from_config(&config())
        .await
        .unwrap();
    let user = state
        .uow
        .user_repo()
        .insert(
            &format!("alias-{}@example.test", uuid::Uuid::new_v4()),
            "unused",
            "Alias fixture",
        )
        .await
        .unwrap();
    let token = auth::issue_session(
        &state.jwt_keys,
        &user.id.to_string(),
        "Alias fixture",
        chrono::Utc::now().timestamp() as u64,
        300,
    )
    .unwrap();
    for _ in 0..179 {
        assert!(
            state
                .rate_limiter
                .check(&[Budget::new(
                    "http-match-account",
                    &format!("{}:abc", user.id),
                    180,
                    60
                )])
                .await
                .unwrap()
        );
    }
    let app = crate::router::router(state);
    assert_eq!(
        request(&app, "GET", "/v1/matches/abc", Some(&token), Value::Null)
            .await
            .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        request(&app, "GET", "/v1/matches/%61bc", Some(&token), Value::Null)
            .await
            .0,
        StatusCode::TOO_MANY_REQUESTS
    );
}

#[tokio::test]
#[ignore = "requires isolated ABUSE_TEST_DATABASE_URL, ABUSE_TEST_REDIS_URL and ABUSE_TEST_MEILI_URL"]
async fn reset_account_bucket_failure_does_not_reveal_account_existence() {
    let state = crate::state::AppState::from_config(&config())
        .await
        .unwrap();
    let user = state
        .uow
        .user_repo()
        .insert(
            &format!("reset-{}@example.test", uuid::Uuid::new_v4()),
            "unused",
            "Reset fixture",
        )
        .await
        .unwrap();
    assert!(
        crate::rate_limit::policy::mail_request(
            &state.rate_limiter,
            &user.id.to_string(),
            "192.0.2.251"
        )
        .await
        .unwrap()
    );
    assert!(
        crate::rate_limit::policy::mail_account(&state.rate_limiter, &user.id.to_string())
            .await
            .unwrap()
    );
    let mut conn = redis::Client::open(redis_url())
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap();
    let _: () = conn
        .set(
            Budget::new("mail-cooldown", &user.id.to_string(), 1, 60).key,
            "isolated account bucket fault",
        )
        .await
        .unwrap();
    let app = crate::router::router(state);
    let known = request(
        &app,
        "POST",
        "/v1/auth/request-reset",
        None,
        json!({"email":user.email}),
    )
    .await;
    let unknown = request(
        &app,
        "POST",
        "/v1/auth/request-reset",
        None,
        json!({"email":format!("unknown-{}@example.test", uuid::Uuid::new_v4())}),
    )
    .await;
    assert_eq!(known, (StatusCode::OK, json!({"accepted":true})));
    assert_eq!(known, unknown);
}

#[tokio::test]
#[ignore = "requires isolated ABUSE_TEST_DATABASE_URL, ABUSE_TEST_REDIS_URL and ABUSE_TEST_MEILI_URL"]
async fn fifth_account_socket_receives_a_retry_close_without_disturbing_four_healthy_tabs() {
    use futures_util::StreamExt;
    let state = crate::state::AppState::from_config(&config())
        .await
        .unwrap();
    let user = state
        .uow
        .user_repo()
        .insert(
            &format!("capacity-{}@example.test", uuid::Uuid::new_v4()),
            "unused",
            "Capacity fixture",
        )
        .await
        .unwrap();
    state
        .uow
        .user_repo()
        .set_email_verified(user.id)
        .await
        .unwrap();
    let token = auth::issue_session(
        &state.jwt_keys,
        &user.id.to_string(),
        "Capacity fixture",
        chrono::Utc::now().timestamp() as u64,
        300,
    )
    .unwrap();
    let (url, server) = serve(state).await;
    let mut healthy = Vec::new();
    for _ in 0..4 {
        healthy.push(hello(&url, &token).await.0);
    }
    let (mut rejected, _) = tokio_tungstenite::connect_async(&url).await.unwrap();
    send(
        &mut rejected,
        json!({"type":"Hello","token":token,"lang":"en"}),
    )
    .await;
    assert_eq!(receive(&mut rejected, "Error").await["code"], "RateLimited");
    let frame = tokio::time::timeout(Duration::from_secs(2), rejected.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    let tokio_tungstenite::tungstenite::Message::Close(Some(close)) = frame else {
        panic!("expected retry close");
    };
    assert_eq!(u16::from(close.code), 1013);
    assert_eq!(close.reason, "rate_limited");
    for socket in &mut healthy {
        send(socket, json!({"type":"Ping"})).await;
        receive(socket, "Pong").await;
    }
    server.abort();
}

#[tokio::test]
#[ignore = "requires isolated ABUSE_TEST_DATABASE_URL, ABUSE_TEST_REDIS_URL and ABUSE_TEST_MEILI_URL"]
async fn slow_hello_and_incomplete_http_body_share_fixed_deadlines_and_release_slots() {
    use futures_util::StreamExt;
    use sea_orm::ConnectionTrait;
    let state = crate::state::AppState::from_config(&config())
        .await
        .unwrap();
    let user = state
        .uow
        .user_repo()
        .insert(
            &format!("deadline-{}@example.test", uuid::Uuid::new_v4()),
            "unused",
            "Deadline fixture",
        )
        .await
        .unwrap();
    let token = auth::issue_session(
        &state.jwt_keys,
        &user.id.to_string(),
        "Deadline fixture",
        chrono::Utc::now().timestamp() as u64,
        300,
    )
    .unwrap();
    let requests = state.rate_limiter.requests.clone();
    let sockets = state.rate_limiter.sockets.clone();
    let app = crate::router::router(state.clone());
    let (url, server) = serve(state.clone()).await;
    let tx = state.uow.begin().await.unwrap();
    tx.txn()
        .execute_unprepared("LOCK TABLE users IN ACCESS EXCLUSIVE MODE")
        .await
        .unwrap();
    let (mut socket, _) = tokio_tungstenite::connect_async(&url).await.unwrap();
    let pending = Request::builder()
        .method("POST")
        .uri("/v1/decks/decode")
        .header("content-type", "application/json")
        .body(Body::from_stream(futures_util::stream::pending::<
            Result<axum::body::Bytes, std::io::Error>,
        >()))
        .unwrap();
    let body_request = tokio::spawn(async move { app.oneshot(pending).await.unwrap() });
    tokio::time::sleep(Duration::from_secs(8)).await;
    send(
        &mut socket,
        json!({"type":"Hello","token":token,"lang":"en"}),
    )
    .await;
    assert!(matches!(
        tokio::time::timeout(Duration::from_secs(4), socket.next())
            .await
            .unwrap(),
        None | Some(Err(_))
    ));
    let response = tokio::time::timeout(Duration::from_secs(3), body_request)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(response.status(), StatusCode::REQUEST_TIMEOUT);
    tx.rollback().await.unwrap();
    tokio::time::timeout(Duration::from_secs(2), async {
        while sockets.available_permits() != 256 || requests.available_permits() != 128 {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    server.abort();
}

#[tokio::test]
#[ignore = "requires isolated ABUSE_TEST_DATABASE_URL, ABUSE_TEST_REDIS_URL and ABUSE_TEST_MEILI_URL"]
async fn connection_message_exhaustion_delivers_the_same_retry_close() {
    use futures_util::StreamExt;
    let state = crate::state::AppState::from_config(&config())
        .await
        .unwrap();
    let user = state
        .uow
        .user_repo()
        .insert(
            &format!("messages-{}@example.test", uuid::Uuid::new_v4()),
            "unused",
            "Message fixture",
        )
        .await
        .unwrap();
    state
        .uow
        .user_repo()
        .set_email_verified(user.id)
        .await
        .unwrap();
    let token = auth::issue_session(
        &state.jwt_keys,
        &user.id.to_string(),
        "Message fixture",
        chrono::Utc::now().timestamp() as u64,
        300,
    )
    .unwrap();
    let (url, server) = serve(state).await;
    let (mut socket, _) = hello(&url, &token).await;
    for _ in 0..119 {
        send(&mut socket, json!({"type":"Ping"})).await;
        receive(&mut socket, "Pong").await;
    }
    send(&mut socket, json!({"type":"Ping"})).await;
    assert_eq!(receive(&mut socket, "Error").await["code"], "RateLimited");
    let frame = socket.next().await.unwrap().unwrap();
    let tokio_tungstenite::tungstenite::Message::Close(Some(close)) = frame else {
        panic!("expected retry close");
    };
    assert_eq!(u16::from(close.code), 1013);
    assert_eq!(close.reason, "rate_limited");
    server.abort();
}

#[tokio::test]
#[ignore = "requires isolated ABUSE_TEST_DATABASE_URL, ABUSE_TEST_REDIS_URL and ABUSE_TEST_MEILI_URL"]
async fn health_remains_responsive_when_the_costly_request_slots_are_full() {
    let state = crate::state::AppState::from_config(&config())
        .await
        .unwrap();
    let _held = state
        .rate_limiter
        .requests
        .clone()
        .acquire_many_owned(128)
        .await
        .unwrap();
    let app = crate::router::router(state);
    assert_eq!(
        request(&app, "GET", "/healthz", None, Value::Null).await.0,
        StatusCode::OK
    );
    let refused = request(&app, "GET", "/v1/meta/rules", None, Value::Null).await;
    assert_eq!(
        refused,
        (
            StatusCode::SERVICE_UNAVAILABLE,
            json!({"error":"resource_busy"})
        )
    );
}

#[tokio::test]
#[ignore = "requires isolated ABUSE_TEST_DATABASE_URL, ABUSE_TEST_REDIS_URL and ABUSE_TEST_MEILI_URL"]
async fn redis_disconnect_retry_preserves_the_first_deadline_and_earliest_due_seat() {
    use live_match::RoomStore;
    let state = crate::state::AppState::from_config(&config())
        .await
        .unwrap();
    let host = uuid::Uuid::new_v4().to_string();
    let guest = uuid::Uuid::new_v4().to_string();
    let room = state
        .live
        .create_room(&host, "Host", "Deadline control", None)
        .await
        .unwrap();
    state
        .live
        .join_room(&guest, "Guest", &room.id, None)
        .await
        .unwrap();
    for member in [&host, &guest] {
        state
            .live
            .pick_deck(
                member,
                &room.id,
                Some(crate::router::access_tests::deck_code()),
            )
            .await
            .unwrap();
        state.live.set_ready(member, &room.id, true).await.unwrap();
    }
    let rooms = live_match::RedisRoomStore::connect(&redis_url())
        .await
        .unwrap();
    let deadline = live_match::epoch_ms() + 90000;
    let first = rooms
        .mark_disconnected(&room.id, 0, deadline)
        .await
        .unwrap()
        .unwrap();
    let retried = rooms
        .mark_disconnected(&room.id, 0, deadline + 5000)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(retried.dc_deadlines[0], Some(deadline));
    assert_eq!(retried.revision, first.revision);
    let mut connection = redis::Client::open(redis_url())
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap();
    let _: usize = connection
        .zrem("dm:forfeit:deadlines", &room.id)
        .await
        .unwrap();
    rooms
        .mark_disconnected(&room.id, 0, deadline + 10000)
        .await
        .unwrap();
    assert_eq!(
        connection
            .zscore::<_, _, u64>("dm:forfeit:deadlines", &room.id)
            .await
            .unwrap(),
        deadline
    );
    rooms
        .mark_disconnected(&room.id, 1, deadline + 1000)
        .await
        .unwrap();
    let due = rooms.claim_due_forfeits(deadline).await.unwrap();
    assert_eq!(
        due.iter()
            .find(|(claimed, _)| claimed.id == room.id)
            .map(|(_, winner)| *winner),
        Some(1)
    );
}

#[tokio::test]
#[ignore = "requires isolated ABUSE_TEST_DATABASE_URL, ABUSE_TEST_REDIS_URL and ABUSE_TEST_MEILI_URL"]
async fn health_has_its_own_capacity_deadline_and_cancels_slow_dependency_requests() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::io::AsyncReadExt;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let active = Arc::new(AtomicUsize::new(0));
    let count = active.clone();
    let dependency = tokio::spawn(async move {
        loop {
            let (mut stream, _) = listener.accept().await.unwrap();
            let count = count.clone();
            tokio::spawn(async move {
                struct Active(Arc<AtomicUsize>);
                impl Drop for Active {
                    fn drop(&mut self) {
                        self.0.fetch_sub(1, Ordering::SeqCst);
                    }
                }
                count.fetch_add(1, Ordering::SeqCst);
                let _active = Active(count);
                let mut buffer = [0_u8; 1024];
                loop {
                    if !matches!(stream.read(&mut buffer).await, Ok(n) if n > 0) {
                        break;
                    }
                }
            });
        }
    });
    let mut cfg = config();
    cfg.meili_url = format!("http://{addr}");
    let state = crate::state::AppState::from_config(&cfg).await.unwrap();
    let slots = state.rate_limiter.health.clone();
    let app = crate::router::router(state);
    let mut checks = Vec::new();
    for _ in 0..4 {
        let app = app.clone();
        checks.push(tokio::spawn(async move {
            request(&app, "GET", "/healthz", None, Value::Null).await
        }));
    }
    tokio::time::timeout(Duration::from_secs(1), async {
        while active.load(Ordering::SeqCst) < 4 {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    assert_eq!(slots.available_permits(), 0);
    assert_eq!(
        request(&app, "GET", "/healthz", None, Value::Null).await,
        (
            StatusCode::SERVICE_UNAVAILABLE,
            json!({"error":"resource_busy"})
        )
    );
    for check in checks {
        let result = tokio::time::timeout(Duration::from_secs(3), check)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            result,
            (
                StatusCode::SERVICE_UNAVAILABLE,
                json!({"error":"health_check_timeout"})
            )
        );
    }
    tokio::time::timeout(Duration::from_secs(2), async {
        while slots.available_permits() != 4 || active.load(Ordering::SeqCst) != 0 {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    dependency.abort();
}

#[tokio::test]
#[ignore = "requires isolated ABUSE_TEST_DATABASE_URL, ABUSE_TEST_REDIS_URL and ABUSE_TEST_MEILI_URL"]
async fn public_fallback_exhaustion_and_large_inputs_cannot_bypass_health_boundaries() {
    let state = crate::state::AppState::from_config(&config())
        .await
        .unwrap();
    for _ in 0..300 {
        assert!(state.rate_limiter.fallback_read("192.0.2.169"));
    }
    assert!(!state.rate_limiter.fallback_read("192.0.2.169"));
    let app = crate::router::router(state);
    assert_eq!(
        request(&app, "GET", "/healthz", None, Value::Null).await.0,
        StatusCode::OK
    );
    assert_eq!(
        request(
            &app,
            "GET",
            &format!("/healthz?q={}", "x".repeat(4096)),
            None,
            Value::Null
        )
        .await
        .0,
        StatusCode::URI_TOO_LONG
    );
    assert_eq!(
        request(
            &app,
            "GET",
            "/healthz",
            Some(&"x".repeat(8193)),
            Value::Null
        )
        .await
        .0,
        StatusCode::REQUEST_HEADER_FIELDS_TOO_LARGE
    );
}

#[tokio::test]
#[ignore = "requires isolated ABUSE_TEST_DATABASE_URL, ABUSE_TEST_REDIS_URL and ABUSE_TEST_MEILI_URL with ACL administration"]
async fn deadline_index_denial_is_retryable_without_partial_presence_changes() {
    use live_match::RoomStore;
    let state = crate::state::AppState::from_config(&config())
        .await
        .unwrap();
    let host = uuid::Uuid::new_v4().to_string();
    let guest = uuid::Uuid::new_v4().to_string();
    let room = state
        .live
        .create_room(&host, "Host", "Index control", None)
        .await
        .unwrap();
    state
        .live
        .join_room(&guest, "Guest", &room.id, None)
        .await
        .unwrap();
    for member in [&host, &guest] {
        state
            .live
            .pick_deck(
                member,
                &room.id,
                Some(crate::router::access_tests::deck_code()),
            )
            .await
            .unwrap();
        state.live.set_ready(member, &room.id, true).await.unwrap();
    }
    let url = redis_url();
    let mut admin = redis::Client::open(url.clone())
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap();
    let username = format!("abuse_test_index_{}", uuid::Uuid::new_v4().simple());
    let _: () = redis::cmd("ACL")
        .arg("SETUSER")
        .arg(&username)
        .arg("on")
        .arg(">public-test-password")
        .arg("~*")
        .arg("+@all")
        .arg("-zadd")
        .query_async(&mut admin)
        .await
        .unwrap();
    let restricted = url.replacen(
        "redis://",
        &format!("redis://{username}:public-test-password@"),
        1,
    );
    let rooms = live_match::RedisRoomStore::connect(&restricted)
        .await
        .unwrap();
    let before = rooms.get_room(&room.id).await.unwrap().unwrap();
    let deadline = live_match::epoch_ms() + 90000;
    assert!(
        rooms
            .mark_disconnected(&room.id, 0, deadline)
            .await
            .is_err()
    );
    assert_eq!(
        rooms.get_room(&room.id).await.unwrap().unwrap().revision,
        before.revision
    );
    assert_eq!(
        rooms
            .get_room(&room.id)
            .await
            .unwrap()
            .unwrap()
            .dc_deadlines,
        [None, None]
    );
    let _: () = redis::cmd("ACL")
        .arg("SETUSER")
        .arg(&username)
        .arg("+zadd")
        .query_async(&mut admin)
        .await
        .unwrap();
    rooms
        .mark_disconnected(&room.id, 0, deadline)
        .await
        .unwrap();
    rooms
        .mark_disconnected(&room.id, 1, deadline + 1000)
        .await
        .unwrap();
    let marked = rooms.get_room(&room.id).await.unwrap().unwrap();
    let _: () = redis::cmd("ACL")
        .arg("SETUSER")
        .arg(&username)
        .arg("-zadd")
        .query_async(&mut admin)
        .await
        .unwrap();
    assert!(rooms.clear_disconnected(&room.id, 0).await.is_err());
    assert_eq!(
        rooms.get_room(&room.id).await.unwrap().unwrap().revision,
        marked.revision
    );
    assert_eq!(
        rooms
            .get_room(&room.id)
            .await
            .unwrap()
            .unwrap()
            .dc_deadlines,
        marked.dc_deadlines
    );
    let _: () = redis::cmd("ACL")
        .arg("SETUSER")
        .arg(&username)
        .arg("+zadd")
        .query_async(&mut admin)
        .await
        .unwrap();
    rooms.clear_disconnected(&room.id, 0).await.unwrap();
    assert_eq!(
        rooms
            .get_room(&room.id)
            .await
            .unwrap()
            .unwrap()
            .dc_deadlines,
        [None, Some(deadline + 1000)]
    );
    let cleared = rooms.get_room(&room.id).await.unwrap().unwrap();
    let _: () = redis::cmd("ACL")
        .arg("SETUSER")
        .arg(&username)
        .arg("-zrem")
        .query_async(&mut admin)
        .await
        .unwrap();
    assert!(rooms.clear_disconnected(&room.id, 1).await.is_err());
    assert_eq!(
        rooms
            .get_room(&room.id)
            .await
            .unwrap()
            .unwrap()
            .dc_deadlines,
        cleared.dc_deadlines
    );
    assert_eq!(
        rooms.get_room(&room.id).await.unwrap().unwrap().revision,
        cleared.revision
    );
    let _: () = redis::cmd("ACL")
        .arg("SETUSER")
        .arg(&username)
        .arg("+zrem")
        .query_async(&mut admin)
        .await
        .unwrap();
    let _: usize = admin
        .zadd("dm:forfeit:deadlines", &room.id, deadline)
        .await
        .unwrap();
    assert!(
        rooms
            .clear_disconnected(&room.id, 0)
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(
        admin
            .zscore::<_, _, u64>("dm:forfeit:deadlines", &room.id)
            .await
            .unwrap(),
        deadline + 1000
    );
    let due = rooms.claim_due_forfeits(deadline + 1000).await.unwrap();
    assert_eq!(
        due.iter()
            .find(|(r, _)| r.id == room.id)
            .map(|(_, winner)| *winner),
        Some(0)
    );
    let _: usize = redis::cmd("ACL")
        .arg("DELUSER")
        .arg(username)
        .query_async(&mut admin)
        .await
        .unwrap();
}
