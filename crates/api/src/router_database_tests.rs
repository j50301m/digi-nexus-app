//! HTTP contracts over a dedicated migrated Postgres; no SMTP or index writes.
use super::*;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use sea_orm::{ActiveModelTrait, ActiveValue::Set};
use serde_json::{Value, json};
use std::net::SocketAddr;
use tower::ServiceExt;
use uuid::Uuid;

async fn request(
    app: &Router,
    method: &str,
    path: &str,
    token: Option<&str>,
    body: Value,
) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json")
        .extension(ConnectInfo("127.0.0.1:6130".parse::<SocketAddr>().unwrap()));
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let res = app
        .clone()
        .oneshot(builder.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

#[tokio::test]
#[ignore = "requires dedicated migrated DATABASE_URL, REDIS_URL and local Meilisearch"]
async fn legacy_accounts_tokens_and_codes_keep_their_http_contract() {
    let fixture: Value =
        serde_json::from_str(include_str!("../../auth/tests/fixtures/legacy_auth.json")).unwrap();
    let codes: Value = serde_json::from_str(include_str!(
        "../../deck-codec/tests/fixtures/legacy_codes.json"
    ))
    .unwrap();
    let text = |key: &str| fixture[key].as_str().unwrap();
    let mut cfg = config::AppConfig::init();
    cfg.erasure_journal_dir = crate::state::test_erasure_journal();
    cfg.database_url = std::env::var("DATABASE_URL").expect("dedicated DATABASE_URL");
    cfg.redis_url = std::env::var("REDIS_URL").expect("dedicated REDIS_URL");
    cfg.jwt_secret = text("secret").into();
    cfg.smtp_url.clear();
    let state = AppState::from_config(&cfg).await.unwrap();
    let uow = state.uow.clone();
    let id = Uuid::parse_str(text("user_id")).unwrap();
    let password = fixture["passwords"][0]["password"].as_str().unwrap();
    let old_hash = fixture["passwords"][0]["phc"].as_str().unwrap();
    entity::users::ActiveModel {
        id: Set(id),
        email: Set(text("email").into()),
        password_hash: Set(old_hash.into()),
        display_name: Set(text("display_name").into()),
        email_verified: Set(false),
        created_at: Set("2026-10-20T00:00:00Z".parse().unwrap()),
        updated_at: Set("2026-10-20T00:00:00Z".parse().unwrap()),
    }
    .insert(uow.db())
    .await
    .unwrap();
    let app = router(state);
    let session = Some(text("session"));
    let (status, profile) = request(&app, "GET", "/v1/me", session, Value::Null).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        profile,
        json!({"email":text("email"),"display_name":text("display_name"),"email_verified":false})
    );
    let login = |email: &str, password: &str| json!({"email":email,"password":password});
    assert_eq!(
        request(
            &app,
            "POST",
            "/v1/auth/login",
            None,
            login(text("email"), password)
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        uow.user_repo()
            .find_by_id(id)
            .await
            .unwrap()
            .unwrap()
            .password_hash,
        old_hash
    );
    let bad = request(
        &app,
        "POST",
        "/v1/auth/login",
        None,
        login(text("email"), "incorrect password"),
    )
    .await;
    assert_eq!(
        bad,
        (
            StatusCode::UNAUTHORIZED,
            json!({"error":"invalid email or password"})
        )
    );
    assert_eq!(
        request(
            &app,
            "POST",
            "/v1/auth/login",
            None,
            login("missing-621@fixture.invalid", "incorrect password")
        )
        .await,
        bad
    );
    for row in codes["decks"].as_array().unwrap() {
        assert_eq!(
            request(
                &app,
                "POST",
                "/v1/decks/decode",
                None,
                json!({"code":row["code"]})
            )
            .await,
            (StatusCode::OK, row["decoded"].clone())
        );
        assert_eq!(
            request(
                &app,
                "POST",
                "/v1/decks/encode",
                None,
                row["decoded"].clone()
            )
            .await,
            (StatusCode::OK, json!({"code":row["canonical_v5"]}))
        );
    }
    // A payload peek must not authorize a token with the wrong signature or purpose.
    assert_eq!(
        request(
            &app,
            "POST",
            "/v1/auth/verify",
            None,
            json!({"token":text("reset_password")})
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        request(
            &app,
            "POST",
            "/v1/auth/verify",
            None,
            json!({"token":text("verify_email")})
        )
        .await,
        (StatusCode::OK, json!({"verified":true}))
    );
    let code = codes["decks"][0]["code"].as_str().unwrap();
    let (status, saved) = request(
        &app,
        "POST",
        "/v1/decks",
        session,
        json!({"name":"Legacy code","code":code}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(saved["code"], code);
    let path = format!("/v1/decks/{}", saved["id"].as_str().unwrap());
    let (status, list) = request(&app, "GET", "/v1/decks", session, Value::Null).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list.as_array().unwrap(), &[saved]);
    assert_eq!(
        request(
            &app,
            "PUT",
            &path,
            session,
            json!({"name":"Renamed legacy"})
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        request(&app, "DELETE", &path, session, Value::Null).await,
        (StatusCode::OK, json!({"deleted":true}))
    );
    let reset = json!({"token":text("reset_password"),"new_password":"updated-legacy-password"});
    assert_eq!(
        request(&app, "POST", "/v1/auth/reset", None, reset.clone()).await,
        (StatusCode::OK, json!({"reset":true}))
    );
    assert_eq!(
        request(&app, "POST", "/v1/auth/reset", None, reset).await.0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        request(
            &app,
            "POST",
            "/v1/auth/login",
            None,
            login(text("email"), password)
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
            login(text("email"), "updated-legacy-password")
        )
        .await
        .0,
        StatusCode::OK
    );
    assert!(
        uow.user_repo()
            .find_by_id(id)
            .await
            .unwrap()
            .unwrap()
            .email_verified
    );
}

#[tokio::test]
#[ignore = "requires dedicated DATABASE_URL, REDIS_URL and local Meilisearch"]
async fn database_routes_preserve_reads_accounts_and_transactional_decks() {
    let mut cfg = config::AppConfig::init();
    cfg.erasure_journal_dir = crate::state::test_erasure_journal();
    cfg.database_url = std::env::var("DATABASE_URL").expect("dedicated DATABASE_URL");
    cfg.redis_url = std::env::var("REDIS_URL").expect("dedicated REDIS_URL");
    cfg.smtp_url.clear();
    let state = AppState::from_config(&cfg).await.unwrap();
    let uow = state.uow.clone();
    let number = format!("db-{}", Uuid::new_v4());
    entity::cards::ActiveModel {
        card_number: Set(number.clone()),
        colors: Set(json!(["red"])),
        card_type: Set("digimon".into()),
        digivolve_requirements: Set(json!([])),
        ..Default::default()
    }
    .insert(uow.db())
    .await
    .unwrap();
    entity::card_localizations::ActiveModel {
        card_number: Set(number.clone()),
        language: Set("en".into()),
        parallel_id: Set(0),
        name: Set("HTTP database fixture".into()),
        digi_types: Set(json!(["Fixture"])),
        ..Default::default()
    }
    .insert(uow.db())
    .await
    .unwrap();
    let app = router(state);
    let (status, card) = request(
        &app,
        "GET",
        &format!("/v1/cards/{number}"),
        None,
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(card["card_number"], number);
    assert_eq!(card["colors"], json!(["red"]));
    assert_eq!(card["play_cost"], Value::Null);
    assert_eq!(card["localizations"][0]["name"], "HTTP database fixture");
    assert_eq!(
        request(
            &app,
            "GET",
            &format!("/v1/cards/missing-{number}"),
            None,
            Value::Null
        )
        .await,
        (StatusCode::NOT_FOUND, json!({"error": "card not found"}))
    );
    let email = format!("http-{}@test.local", Uuid::new_v4());
    let registration =
        json!({"email": email, "password": "database-test-password", "display_name": "DB Test"});
    let (status, registered) = request(
        &app,
        "POST",
        "/v1/auth/register",
        None,
        registration.clone(),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let token = registered["token"].as_str().unwrap();
    assert_eq!(
        request(&app, "POST", "/v1/auth/register", None, registration).await,
        (
            StatusCode::CONFLICT,
            json!({"error": "email already registered"})
        )
    );
    let (status, login) = request(
        &app,
        "POST",
        "/v1/auth/login",
        None,
        json!({"email":email.to_uppercase(),"password":"database-test-password"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(login["token"].as_str().is_some());
    let (status, me) = request(&app, "GET", "/v1/me", Some(token), Value::Null).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        me,
        json!({"email": email, "display_name": "DB Test", "email_verified": false})
    );
    let owner = uow
        .user_repo()
        .find_by_email(&email)
        .await
        .unwrap()
        .unwrap()
        .id;
    let code = deck_codec::encode(&deck_codec::Deck {
        name: "DB".into(),
        language: "en".into(),
        icon: None,
        digi_eggs: vec![],
        deck: vec![],
        sideboard: vec![],
    })
    .unwrap();
    assert_eq!(registered["verification_mail"], "unavailable");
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
    uow.user_repo().set_email_verified(owner).await.unwrap();
    let (status, deck) = request(
        &app,
        "POST",
        "/v1/decks",
        Some(token),
        json!({"name":"Original","code":code}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert!(deck["updated_at"].as_i64().unwrap() > 0);
    let path = format!("/v1/decks/{}", deck["id"].as_str().unwrap());
    assert_eq!(
        request(&app, "GET", "/v1/decks", Some(token), Value::Null).await,
        (StatusCode::OK, json!([deck.clone()]))
    );
    let (status, renamed) =
        request(&app, "PUT", &path, Some(token), json!({"name":"Renamed"})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(renamed["name"], "Renamed");
    let other = uow
        .user_repo()
        .insert(
            &format!("other-{}@test.local", Uuid::new_v4()),
            "h",
            "Other",
        )
        .await
        .unwrap();
    uow.user_repo().set_email_verified(other.id).await.unwrap();
    let keys = ::auth::JwtKeys::new(&cfg.jwt_secret);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let foreign = ::auth::issue_session(&keys, &other.id.to_string(), "Other", now, 300).unwrap();
    for method in ["PUT", "DELETE"] {
        assert_eq!(
            request(
                &app,
                method,
                &path,
                Some(&foreign),
                json!({"name":"Forbidden"})
            )
            .await,
            (StatusCode::NOT_FOUND, json!({"error":"deck not found"}))
        );
    }
    assert_eq!(
        request(&app, "DELETE", &path, Some(token), Value::Null).await,
        (StatusCode::OK, json!({"deleted":true}))
    );
    let draft_id = Uuid::new_v4();
    let draft = json!({"name":"Local starter","code":code,"draft_id":draft_id});
    let (first, retry) = tokio::join!(
        request(&app, "POST", "/v1/decks", Some(token), draft.clone()),
        request(&app, "POST", "/v1/decks", Some(token), draft.clone())
    );
    assert_eq!(first.0, StatusCode::CREATED);
    assert_eq!(first, retry);
    assert_eq!(uow.deck_repo().list(owner).await.unwrap().len(), 1);
    assert_eq!(
        request(
            &app,
            "POST",
            "/v1/decks",
            Some(token),
            json!({"name":"Changed local copy","code":code,"draft_id":draft_id})
        )
        .await,
        (StatusCode::CONFLICT, json!({"error":"draft_already_saved"}))
    );
    let (status, other_copy) =
        request(&app, "POST", "/v1/decks", Some(&foreign), draft.clone()).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_ne!(first.1["id"], other_copy["id"]);

    let draft_path = format!("/v1/decks/{}", first.1["id"].as_str().unwrap());
    let (status, _) = request(
        &app,
        "PUT",
        &draft_path,
        Some(token),
        json!({"name":"Edited account copy"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        request(&app, "POST", "/v1/decks", Some(token), draft).await,
        (StatusCode::CONFLICT, json!({"error":"draft_already_saved"}))
    );
    let (status, _) = request(&app, "DELETE", &draft_path, Some(token), Value::Null).await;
    assert_eq!(status, StatusCode::OK);
    for _ in 0..repo::deck::MAX_DECKS_PER_USER - 1 {
        uow.deck_repo()
            .insert(owner, "Capacity", &code)
            .await
            .unwrap();
    }
    let body = json!({"name":"Last slot","code":code});
    let (a, b) = tokio::join!(
        request(&app, "POST", "/v1/decks", Some(token), body.clone()),
        request(&app, "POST", "/v1/decks", Some(token), body)
    );
    let mut statuses = [a.0, b.0];
    statuses.sort();
    assert_eq!(
        statuses,
        [StatusCode::CREATED, StatusCode::UNPROCESSABLE_ENTITY]
    );
    assert_eq!(
        uow.deck_repo().list(owner).await.unwrap().len() as u64,
        repo::deck::MAX_DECKS_PER_USER
    );
}
