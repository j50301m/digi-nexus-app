//! Exercise the public HTTP routes against records created by the online room service.
use super::*;
use axum::http::{Request, StatusCode};
use live_match::{LiveService, MatchStore, MemBus, MemRoomStore};
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;
use uuid::Uuid;

async fn request(
    app: &Router,
    method: &str,
    path: &str,
    token: Option<&str>,
    body: Value,
) -> (StatusCode, Value) {
    let mut req = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json");
    if method == "POST" {
        // Local positive fixtures start at storage revision one.
        req = req
            .header(
                "Idempotency-Key",
                format!(
                    "{}-{}",
                    chrono::Utc::now().timestamp_millis(),
                    Uuid::new_v4()
                ),
            )
            .header("X-Match-Revision", "1");
    }
    if let Some(token) = token {
        req = req.header("authorization", format!("Bearer {token}"));
    }
    let res = app
        .clone()
        .oneshot(req.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

pub(crate) fn deck_code() -> String {
    let mut deck: Vec<_> = (2..=13)
        .map(|n| deck_codec::Card {
            number: format!("ST1-{n:02}"),
            count: 4,
            parallel_id: 0,
        })
        .collect();
    deck.push(deck_codec::Card {
        number: "ST1-14".into(),
        count: 2,
        parallel_id: 0,
    });
    deck_codec::encode(&deck_codec::Deck {
        name: "HTTP access regression".into(),
        language: "en".into(),
        icon: None,
        digi_eggs: vec![deck_codec::Card {
            number: "ST1-01".into(),
            count: 4,
            parallel_id: 0,
        }],
        deck,
        sideboard: vec![],
    })
    .unwrap()
}

#[tokio::test]
#[ignore = "requires dedicated abuse_test_ DATABASE_URL, ABUSE_TEST_REDIS_URL and local Meilisearch"]
async fn online_matches_reject_every_http_entry_without_mutating_the_record() {
    let mut cfg = config::AppConfig::init();
    cfg.erasure_journal_dir = crate::state::test_erasure_journal();
    cfg.redis_url = std::env::var("ABUSE_TEST_REDIS_URL").expect("dedicated ABUSE_TEST_REDIS_URL");
    assert!(
        cfg.database_url
            .rsplit('/')
            .next()
            .unwrap_or("")
            .starts_with("abuse_test_"),
        "use a dedicated abuse_test_ database"
    );
    let mut state = AppState::from_config(&cfg)
        .await
        .expect("dedicated services");
    // Use real guarded match publication and isolated room/bus fixtures.
    let store: Arc<dyn MatchStore> = state.match_store.clone();
    let live = Arc::new(LiveService::new(
        Arc::new(MemRoomStore::new()),
        store.clone(),
        Arc::new(MemBus::new()),
        state.registry.clone(),
    ));
    state.match_store = store.clone();
    state.live = live.clone();
    state.jwt_keys = Arc::new(::auth::JwtKeys::new("http-access-test-only"));
    let mut members = Vec::new();
    for _ in 0..3 {
        let row = state
            .uow
            .user_repo()
            .insert(
                &format!("access-{}@example.test", Uuid::new_v4()),
                "unused-fixture-password-hash",
                "Access fixture",
            )
            .await
            .unwrap();
        members.push(row.id.to_string());
    }
    let members: [String; 3] = members.try_into().unwrap();
    let test_uow = state.uow.clone();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let tokens = members
        .each_ref()
        .map(|id| ::auth::issue_session(&state.jwt_keys, id, "test", now, 300).unwrap());
    let room = live
        .create_room(&members[0], "A", "Access regression", None)
        .await
        .unwrap();
    live.join_room(&members[1], "B", &room.id, None)
        .await
        .unwrap();
    for member in &members[..2] {
        live.pick_deck(member, &room.id, Some(deck_code()))
            .await
            .unwrap();
        live.set_ready(member, &room.id, true).await.unwrap();
    }
    let online = live
        .rehydrate(&members[0])
        .await
        .unwrap()
        .unwrap()
        .game
        .unwrap();
    let (record, _) = store.load_match(&online.match_id).await.unwrap().unwrap();
    assert!(record.origin.owner.is_none() && !record.origin.playground);
    let mut legacy = record.clone();
    // Old records omitted these serde-defaulted fields altogether.
    let mut serialized = serde_json::to_value(&legacy).unwrap();
    for key in ["owner", "playground", "bot"] {
        serialized["origin"].as_object_mut().unwrap().remove(key);
    }
    legacy = serde_json::from_value(serialized).unwrap();
    let (legacy_id, _) = store.new_match(legacy).await.unwrap();
    let app = router(state);
    let operations = [
        ("GET", "", Value::Null),
        ("GET", "/log", Value::Null),
        (
            "POST",
            "/action",
            json!({"action":"AdvancePhase", "presentation_viewer":1, "playground":true, "owner":members[0]}),
        ),
        (
            "POST",
            "/answer",
            json!({"answer":{"Bool":false}, "presentation_viewer":1}),
        ),
        ("POST", "/concede", json!({"seat":0})),
    ];
    for id in [&online.match_id, &legacy_id] {
        let (before, version) = store.load_match(id).await.unwrap().unwrap();
        let before = serde_json::to_value(before).unwrap();
        for token in [
            None,
            Some(tokens[0].as_str()),
            Some(tokens[1].as_str()),
            Some(tokens[2].as_str()),
        ] {
            for (method, suffix, body) in &operations {
                let actual = request(
                    &app,
                    method,
                    &format!("/v1/matches/{id}{suffix}"),
                    token,
                    body.clone(),
                )
                .await;
                let missing = request(
                    &app,
                    method,
                    &format!("/v1/matches/missing{suffix}"),
                    token,
                    body.clone(),
                )
                .await;
                assert_eq!(
                    actual,
                    (StatusCode::NOT_FOUND, json!({"error":"match not found"})),
                    "{method} {suffix}"
                );
                assert_eq!(actual, missing);
                let (after, after_version) = store.load_match(id).await.unwrap().unwrap();
                assert_eq!(after_version, version);
                assert_eq!(serde_json::to_value(after).unwrap(), before);
            }
        }
    }
    let deleted = ::auth::issue_session(
        &::auth::JwtKeys::new("http-access-test-only"),
        &Uuid::new_v4().to_string(),
        "Deleted fixture",
        now,
        300,
    )
    .unwrap();
    for token in ["invalid-token", deleted.as_str()] {
        for (method, suffix, body) in &operations {
            assert_eq!(
                request(
                    &app,
                    method,
                    &format!("/v1/matches/{}{suffix}", online.match_id),
                    Some(token),
                    body.clone()
                )
                .await
                .0,
                StatusCode::UNAUTHORIZED
            );
        }
    }
    // The acceptance tool must not make real online or legacy records seat-switchable.
    for id in [&online.match_id, &legacy_id] {
        for seat in 0..2 {
            assert_eq!(
                request(
                    &app,
                    "GET",
                    &format!("/internal/playground/matches/{id}/review?seat={seat}"),
                    None,
                    Value::Null
                )
                .await
                .0,
                StatusCode::NOT_FOUND
            );
        }
    }
    // The existing socket service still reconnects both seats and accepts their own decisions.
    for _ in 0..2 {
        let snapshot = live
            .rehydrate(&members[0])
            .await
            .unwrap()
            .unwrap()
            .game
            .unwrap();
        let chooser = snapshot.proj.output.decision.as_ref().unwrap().chooser;
        live.answer(
            &members[chooser],
            &room.id,
            engine_core::Answer::Bool(false),
        )
        .await
        .unwrap();
    }
    for (seat, member) in members[..2].iter().enumerate() {
        let snapshot = live.rehydrate(member).await.unwrap().unwrap().game.unwrap();
        assert_eq!(snapshot.seat, seat);
        assert_eq!(snapshot.proj.views[seat].view.viewer, seat);
    }
    // Authorized local owners and explicit anonymous playgrounds retain ordinary HTTP play.
    for bot in [
        None,
        Some(live_match::BotSeat {
            seat: 1,
            difficulty: 0,
        }),
    ] {
        for owned in [false, true] {
            let scenario =
                serde_json::from_value(json!({"phase":"Breeding","memory":3,"players":[{},{}]}))
                    .unwrap();
            let mut local =
                live_match::scenario_record(&engine_core::card_registry(), &scenario).unwrap();
            local.origin.bot = bot;
            local.origin.playground = !owned;
            local.origin.owner = owned.then(|| members[0].clone());
            let (id, _) = store.new_match(local).await.unwrap();
            let token = owned.then_some(tokens[0].as_str());
            assert_eq!(
                request(
                    &app,
                    "GET",
                    &format!("/internal/playground/matches/{id}/review?seat=0"),
                    token,
                    Value::Null
                )
                .await
                .0,
                if owned {
                    StatusCode::NOT_FOUND
                } else {
                    StatusCode::OK
                }
            );
            assert_eq!(
                request(
                    &app,
                    "GET",
                    &format!("/internal/playground/matches/{id}/review?seat=2"),
                    token,
                    Value::Null
                )
                .await
                .0,
                StatusCode::BAD_REQUEST
            );

            if owned {
                for denied in [None, Some(tokens[2].as_str())] {
                    for (method, suffix, body) in &operations {
                        assert_eq!(
                            request(
                                &app,
                                method,
                                &format!("/v1/matches/{id}{suffix}"),
                                denied,
                                body.clone()
                            )
                            .await
                            .0,
                            StatusCode::NOT_FOUND
                        );
                    }
                }
            }
            for suffix in ["", "/log"] {
                assert_eq!(
                    request(
                        &app,
                        "GET",
                        &format!("/v1/matches/{id}{suffix}"),
                        token,
                        Value::Null
                    )
                    .await
                    .0,
                    StatusCode::OK
                );
            }
            assert_eq!(
                request(
                    &app,
                    "POST",
                    &format!("/v1/matches/{id}/action"),
                    token,
                    json!({"action":"AdvancePhase"})
                )
                .await
                .0,
                StatusCode::OK
            );
        }
    }
    use sea_orm::EntityTrait;
    for member in &members {
        entity::users::Entity::delete_by_id(Uuid::parse_str(member).unwrap())
            .exec(test_uow.db())
            .await
            .unwrap();
    }
}
