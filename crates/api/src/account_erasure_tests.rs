use std::net::SocketAddr;
use std::sync::Arc;

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode},
};
use chrono::Utc;
use live_match::{MatchOrigin, MatchRecord, RoomStore};
use sea_orm::{ActiveModelTrait, ActiveValue::Set, ConnectionTrait, IntoActiveModel};
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

use crate::{router::router, state::AppState};

async fn request(
    app: &Router,
    method: &str,
    path: &str,
    token: &str,
    body: Value,
) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json")
        .extension(ConnectInfo("127.0.0.1:6140".parse::<SocketAddr>().unwrap()));
    if !token.is_empty() {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let response = app
        .clone()
        .oneshot(builder.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 8 * 1024 * 1024)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| json!({"body": String::from_utf8_lossy(&bytes)})),
    )
}

pub(crate) fn config() -> config::AppConfig {
    let mut cfg = config::AppConfig::init();
    cfg.database_url =
        std::env::var("ACCOUNT_ERASURE_TEST_DATABASE_URL").expect("dedicated migrated database");
    cfg.redis_url = std::env::var("ACCOUNT_ERASURE_TEST_REDIS_URL").expect("dedicated Redis");
    let target = cfg
        .database_url
        .strip_prefix("postgres://")
        .expect("plain test PostgreSQL URL");
    assert!(
        !target.contains('?') && !target.contains('#'),
        "test PostgreSQL URL must not override its connection target"
    );
    let (authority, database) = target.split_once('/').expect("test database name");
    let address: SocketAddr = authority
        .rsplit('@')
        .next()
        .unwrap()
        .parse()
        .expect("literal loopback PostgreSQL address");
    assert_eq!(
        address.ip(),
        std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST)
    );
    assert!(
        database.starts_with("account_erasure_test_")
            && database
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_')
    );
    let client = redis::Client::open(cfg.redis_url.as_str()).expect("test Redis URL");
    let redis::ConnectionAddr::Tcp(host, port) = client.get_connection_info().addr() else {
        panic!("plain loopback Redis required");
    };
    assert_eq!(host, "127.0.0.1");
    let container =
        std::env::var("ACCOUNT_ERASURE_TEST_REDIS_CONTAINER").expect("owned Redis container");
    let checked = std::process::Command::new("docker")
        .args(["inspect", "--format", "{{json .}}", &container])
        .output()
        .unwrap();
    assert!(checked.status.success());
    let inspected: Value = serde_json::from_slice(&checked.stdout).unwrap();
    assert_eq!(
        inspected["Config"]["Labels"]["codex.task"],
        "account_erasure_test"
    );
    let bindings = inspected["NetworkSettings"]["Ports"]["6379/tcp"]
        .as_array()
        .expect("owned Redis must publish a loopback port");
    assert!(
        bindings
            .iter()
            .any(|binding| binding["HostIp"] == "127.0.0.1"
                && binding["HostPort"]
                    .as_str()
                    .and_then(|value| value.parse::<u16>().ok())
                    == Some(*port)),
        "Redis URL must match the owned container mapping"
    );
    cfg.erasure_journal_dir = crate::state::test_erasure_journal();
    cfg.erasure_journal_durability = config::JournalDurability::Filesystem;
    cfg.jwt_secret = "erasure-test-only-public-secret".into();
    cfg.smtp_url.clear();
    cfg.meili_url = "http://127.0.0.1:9".into();
    cfg
}

async fn member(s: &AppState, name: &str) -> (entity::users::Model, String) {
    let user = s
        .uow
        .user_repo()
        .insert(
            &format!("{}@example.test", Uuid::new_v4()),
            &auth::hash_password("public-test-password").unwrap(),
            name,
        )
        .await
        .unwrap();
    s.uow.user_repo().set_email_verified(user.id).await.unwrap();
    let token = auth::issue_session(
        &s.jwt_keys,
        &user.id.to_string(),
        name,
        Utc::now().timestamp() as u64,
        600,
    )
    .unwrap();
    (user, token)
}

fn record(s: &AppState, owner: Option<Uuid>) -> MatchRecord {
    let deck = deck_codec::Deck {
        name: "personal title".into(),
        icon: Some("PERSONAL".into()),
        language: "en".into(),
        digi_eggs: vec![],
        sideboard: vec![],
        deck: [
            ("P-009", 4),
            ("P-010", 4),
            ("P-058", 4),
            ("ST1-02", 4),
            ("ST1-03", 4),
            ("ST1-04", 4),
            ("ST1-05", 4),
            ("ST1-06", 4),
            ("ST1-07", 4),
            ("ST1-08", 4),
            ("ST1-09", 4),
            ("ST1-10", 4),
            ("ST1-11", 2),
        ]
        .into_iter()
        .map(|(number, count)| deck_codec::Card {
            number: number.into(),
            count,
            parallel_id: 0,
        })
        .collect(),
    };
    let code = deck_codec::encode(&deck).unwrap();
    let d = live_match::to_engine_deck(&deck);
    let (cont, _) = live_match::run_step(
        &s.registry,
        live_match::EngineInput::Begin {
            d0: d.clone(),
            d1: d,
            first: 0,
            seed: 12,
        },
    )
    .unwrap();
    let mut record = MatchRecord {
        cont,
        log: vec![],
        next_seq: 0,
        inputs: vec![],
        origin: MatchOrigin {
            deck_a: code.clone(),
            deck_b: code,
            first: 0,
            seed: 12,
            bot: None,
            manual_breeding_skip: false,
            playground: false,
            owner: owner.map(|id| id.to_string()),
        },
        events_delivered: 0,
        board_seq: 0,
        replay_id: None,
        recording: None,
    };
    for _ in 0..2 {
        record = live_match::advance_record(
            &s.registry,
            record,
            live_match::StepOp::Resume(engine_core::Answer::Bool(false)),
        )
        .unwrap()
        .0;
    }
    record
}

async fn replay(
    s: &AppState,
    owners: [Option<Uuid>; 2],
    names: [&str; 2],
    data: Value,
) -> entity::replays::Model {
    s.uow
        .replay_repo()
        .insert(repo::replay::NewReplay {
            player0_deleted: false,
            player1_deleted: false,
            id: Uuid::new_v4(),
            player0_user_id: owners[0],
            player1_user_id: owners[1],
            player0_name: names[0].into(),
            player1_name: names[1].into(),
            winner: Some(0),
            result: Some(json!({"kind":"win","player":0})),
            turn_count: 1,
            data,
        })
        .await
        .unwrap()
}

async fn delete(s: &AppState, token: &str) -> (StatusCode, Value) {
    request(
        &router(s.clone()),
        "DELETE",
        "/v1/me",
        token,
        json!({"current_password":"public-test-password","confirm":true}),
    )
    .await
}

#[tokio::test]
#[ignore = "requires owned PostgreSQL/Redis via ACCOUNT_ERASURE_TEST_* variables"]
async fn storage_journal_is_initialized_and_reapplied_after_restart() {
    let mut cfg = config();
    std::fs::remove_dir(&cfg.erasure_journal_dir).unwrap();
    let storage = std::env::temp_dir().join(format!("erasure-storage-{}", Uuid::new_v4()));
    std::fs::create_dir(&storage).unwrap();
    cfg.storage_dir = storage.to_string_lossy().into_owned();
    cfg.erasure_journal_dir.clear();
    let journal = storage.join("account-erasures");
    assert!(!journal.exists());

    let s = AppState::from_config(&cfg)
        .await
        .expect("startup must initialize the journal under storage");
    assert!(journal.is_dir());
    let (user, token) = member(&s, "Storage journal recovery").await;
    assert_eq!(delete(&s, &token).await.0, StatusCode::OK);
    let persisted = journal_snapshot(&journal);

    let mut restored = user.clone().into_active_model().reset_all();
    restored.id = Set(user.id);
    restored.insert(s.uow.db()).await.unwrap();
    drop(s);

    let restarted = AppState::from_config(&cfg).await.unwrap();
    assert!(
        restarted
            .uow
            .user_repo()
            .find_by_id(user.id)
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(journal_snapshot(&journal), persisted);
    assert_eq!(
        request(&router(restarted), "GET", "/v1/me", &token, Value::Null)
            .await
            .0,
        StatusCode::UNAUTHORIZED
    );
    std::fs::remove_dir_all(storage).unwrap();
}

#[tokio::test]
#[ignore = "requires owned PostgreSQL/Redis via ACCOUNT_ERASURE_TEST_* variables"]
async fn account_erasure_preserves_shared_games_and_blocks_resurrection() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter("api=debug")
        .try_init();
    let cfg = config();
    let s = AppState::from_config(&cfg).await.unwrap();
    let app = router(s.clone());
    let (alice, token) = member(&s, "Erase Alice").await;
    let (bob, bob_token) = member(&s, "Remaining Bob").await;
    s.uow
        .deck_repo()
        .insert(alice.id, "private saved title", "private-code")
        .await
        .unwrap();
    let rec = record(&s, None);
    let frozen = serde_json::to_value(
        live_match::materialize_replay(
            &s.registry,
            &rec,
            Some(engine_core::GameResult::Win { player: 0 }),
        )
        .unwrap(),
    )
    .unwrap();
    let shared = replay(
        &s,
        [Some(alice.id), Some(bob.id)],
        ["Erase Alice", "Remaining Bob"],
        frozen.clone(),
    )
    .await;
    for _ in 0..65 {
        replay(
            &s,
            [Some(alice.id), Some(bob.id)],
            ["Erase Alice", "Remaining Bob"],
            frozen.clone(),
        )
        .await;
    }
    let mut private_data = frozen.clone();
    private_data["origin"]["owner"] = alice.id.to_string().into();
    let private = replay(
        &s,
        [Some(alice.id), Some(alice.id)],
        ["Erase Alice", "Erase Alice"],
        private_data,
    )
    .await;
    let mut ai_data = frozen.clone();
    ai_data["origin"]["owner"] = alice.id.to_string().into();
    ai_data["origin"]["bot"] = json!({"seat":1,"difficulty":0});
    let ai = replay(&s, [Some(alice.id), None], ["Erase Alice", "Bot"], ai_data).await;
    let local_record = record(&s, Some(alice.id));
    let (local_id, version) = s.match_store.new_match(local_record.clone()).await.unwrap();
    let old_reset = auth::issue_purpose_token(
        &s.jwt_keys,
        auth::Purpose::ResetPassword,
        &alice.password_hash,
        &alice.id.to_string(),
        Utc::now().timestamp() as u64,
        600,
    )
    .unwrap();

    assert_eq!(
        request(
            &app,
            "DELETE",
            "/v1/me",
            "",
            json!({"current_password":"public-test-password","confirm":true})
        )
        .await
        .0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        request(
            &app,
            "DELETE",
            "/v1/me",
            &token,
            json!({"current_password":"public-test-password","confirm":false})
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        request(
            &app,
            "DELETE",
            "/v1/me",
            &token,
            json!({"current_password":"wrong","confirm":true})
        )
        .await
        .0,
        StatusCode::UNAUTHORIZED
    );
    assert!(
        s.uow
            .user_repo()
            .find_by_id(alice.id)
            .await
            .unwrap()
            .is_some()
    );
    assert!(!s.live.account_blocked(&alice.id.to_string()).await.unwrap());
    let deletion = delete(&s, &token).await;
    assert_eq!(deletion.0, StatusCode::OK, "{deletion:?}");
    assert!(
        s.uow
            .user_repo()
            .find_by_id(alice.id)
            .await
            .unwrap()
            .is_none()
    );
    assert!(s.uow.deck_repo().list(alice.id).await.unwrap().is_empty());
    assert!(s.uow.replay_repo().get(private.id).await.unwrap().is_none());
    assert!(s.uow.replay_repo().get(ai.id).await.unwrap().is_none());
    let kept = s.uow.replay_repo().get(shared.id).await.unwrap().unwrap();
    assert_eq!(kept.player0_user_id, None);
    assert!(kept.player0_deleted);
    assert_eq!(kept.player0_name, "");
    assert_eq!(kept.player1_user_id, Some(bob.id));
    assert_eq!(kept.player1_name, "Remaining Bob");
    assert_eq!(kept.data["frames"], frozen["frames"]);
    let (status, history) = request(
        &app,
        "GET",
        "/v1/replays?limit=100",
        &bob_token,
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let entry = history
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == shared.id.to_string())
        .unwrap();
    assert_eq!(entry["player0_deleted"], true);
    assert_eq!(entry["player0_name"], "");
    let (status, detail) = request(
        &app,
        "GET",
        &format!("/v1/replays/{}?lang=en", shared.id),
        "",
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{detail}");
    assert_eq!(detail["player0_deleted"], true);
    assert_eq!(detail["frames"], frozen["frames"]);

    let erased_deck = deck_codec::decode(kept.data["origin"]["deck_a"].as_str().unwrap()).unwrap();
    assert!(erased_deck.name.is_empty());
    assert_eq!(erased_deck.icon, None);
    assert_eq!(
        erased_deck.deck,
        deck_codec::decode(frozen["origin"]["deck_a"].as_str().unwrap())
            .unwrap()
            .deck
    );
    assert!(kept.data["origin"].get("owner").is_none());
    assert!(s.match_store.load_match(&local_id).await.unwrap().is_none());
    assert!(
        s.match_store
            .store_match(&local_id, local_record.clone(), version)
            .await
            .is_err()
    );
    assert!(s.match_store.new_match(local_record).await.is_err());
    assert_eq!(
        request(&app, "GET", "/v1/me", &token, Value::Null).await.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        request(
            &app,
            "POST",
            "/v1/auth/reset",
            "",
            json!({"token":old_reset,"new_password":"replacement-password"})
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        request(
            &app,
            "POST",
            "/v1/auth/login",
            "",
            json!({"email":alice.email,"password":"public-test-password"})
        )
        .await
        .0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(delete(&s, &token).await.0, StatusCode::OK);

    let late = replay(
        &s,
        [Some(alice.id), Some(bob.id)],
        ["Erase Alice", "Remaining Bob"],
        frozen.clone(),
    )
    .await;
    assert!(late.player0_deleted);
    assert_eq!(late.player0_user_id, None);
    assert_eq!(late.player0_name, "");
    assert_eq!(delete(&s, &bob_token).await.0, StatusCode::OK);
    let both = s.uow.replay_repo().get(shared.id).await.unwrap().unwrap();
    assert!(both.player0_deleted && both.player1_deleted);
    assert_eq!(both.data["frames"], frozen["frames"]);

    let mut conn = redis::Client::open(cfg.redis_url.as_str())
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap();
    let _: () = redis::cmd("DEL")
        .arg(format!("dm:account-erasure:{}", alice.id))
        .query_async(&mut conn)
        .await
        .unwrap();
    assert_eq!(
        request(&app, "GET", "/v1/lobby/rooms", &token, Value::Null)
            .await
            .0,
        StatusCode::UNAUTHORIZED
    );

    // Recreate an old backup, including a legacy owner copy, then replay the independent journal.
    let mut old_bob = bob.clone().into_active_model().reset_all();
    old_bob.id = Set(bob.id);
    old_bob.insert(s.uow.db()).await.unwrap();
    let mut old = alice.clone().into_active_model().reset_all();
    old.id = Set(alice.id);
    old.insert(s.uow.db()).await.unwrap();
    let mut legacy = shared.clone().into_active_model().reset_all();
    let legacy_id = Uuid::new_v4();
    legacy.id = Set(legacy_id);
    legacy.data = Set({
        let mut v = frozen.clone();
        v["origin"]["owner"] = alice.id.to_string().into();
        v
    });
    legacy.insert(s.uow.db()).await.unwrap();
    s.erasure_journal.recover(&s).await.unwrap();
    let legacy_kept = s.uow.replay_repo().get(legacy_id).await.unwrap().unwrap();
    assert!(legacy_kept.player0_deleted && legacy_kept.player1_deleted);
    assert_eq!(legacy_kept.data["frames"], frozen["frames"]);
    assert!(legacy_kept.data["origin"].get("owner").is_none());

    assert!(
        s.uow
            .user_repo()
            .find_by_id(alice.id)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        s.uow
            .replay_repo()
            .list_by_participant(alice.id, 100, None)
            .await
            .unwrap()
            .is_empty()
    );

    let (orphan, _) = member(&s, "Prepared only").await;
    assert!(
        s.live
            .begin_account_erasure(&orphan.id.to_string())
            .await
            .unwrap()
    );
    s.erasure_journal.recover_pending(&s).await.unwrap();
    assert!(
        !s.live
            .account_blocked(&orphan.id.to_string())
            .await
            .unwrap()
    );
    assert!(
        s.uow
            .user_repo()
            .find_by_id(orphan.id)
            .await
            .unwrap()
            .is_some()
    );
}

#[tokio::test]
#[ignore = "requires owned PostgreSQL/Redis via ACCOUNT_ERASURE_TEST_* variables"]
async fn erasure_respects_ready_and_uncommitted_concession_windows() {
    let cfg = config();
    let s = AppState::from_config(&cfg).await.unwrap();
    let rooms = Arc::new(
        live_match::RedisRoomStore::connect(&cfg.redis_url)
            .await
            .unwrap(),
    );
    let (host, token) = member(&s, "Host during finish").await;
    let (guest, _) = member(&s, "Guest during finish").await;
    let room = s
        .live
        .create_room(
            &host.id.to_string(),
            "Host during finish",
            "Owned room",
            None,
        )
        .await
        .unwrap();
    s.live
        .join_room(&guest.id.to_string(), "Guest during finish", &room.id, None)
        .await
        .unwrap();
    let rec = record(&s, None);
    rooms
        .set_deck(&room.id, 0, Some(rec.origin.deck_a.clone()))
        .await
        .unwrap();
    rooms
        .set_deck(&room.id, 1, Some(rec.origin.deck_b.clone()))
        .await
        .unwrap();
    rooms.set_ready(&room.id, 0, true).await.unwrap();
    assert!(
        s.live
            .begin_account_erasure(&host.id.to_string())
            .await
            .unwrap()
    );
    assert!(rooms.set_ready(&room.id, 1, true).await.is_err());
    s.live
        .release_account_erasure(&host.id.to_string())
        .await
        .unwrap();
    assert!(
        rooms
            .set_ready(&room.id, 1, true)
            .await
            .unwrap()
            .unwrap()
            .begin
    );
    assert_eq!(delete(&s, &token).await.0, StatusCode::CONFLICT);
    let (mid, _) = s.match_store.new_match(rec).await.unwrap();
    rooms.mark_in_game(&room.id, &mid).await.unwrap();
    assert_eq!(delete(&s, &token).await.0, StatusCode::CONFLICT);
    rooms.mark_finished(&room.id).await.unwrap();
    assert_eq!(
        delete(&s, &token).await.0,
        StatusCode::CONFLICT,
        "finished room must retain its uncommitted terminal match"
    );
    assert!(
        s.match_store
            .load_match(&mid)
            .await
            .unwrap()
            .unwrap()
            .0
            .cont
            .committed
            .result
            .is_none()
    );
    let mut conn = redis::Client::open(cfg.redis_url.as_str())
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap();
    let _: () = redis::cmd("HSET")
        .arg(format!("dm:room:{}", room.id))
        .arg("status")
        .arg("in_game")
        .query_async(&mut conn)
        .await
        .unwrap();
    s.live
        .concede(&host.id.to_string(), &room.id)
        .await
        .unwrap();
    let before = s
        .uow
        .replay_repo()
        .list_by_participant(guest.id, 100, None)
        .await
        .unwrap();
    assert_eq!(before.len(), 1);
    assert_eq!(before[0].winner, Some(1));
    let key = format!("dm:match:{mid}");
    let raw: String = redis::cmd("GET")
        .arg(&key)
        .query_async(&mut conn)
        .await
        .unwrap();
    let mut legacy: Value = serde_json::from_str(&raw).unwrap();
    legacy["cont"]["committed"]
        .as_object_mut()
        .unwrap()
        .remove("result");
    legacy["cont"]["committed"]["winner"] = json!(1);
    let _: () = redis::cmd("SET")
        .arg(&key)
        .arg(legacy.to_string())
        .arg("KEEPTTL")
        .query_async(&mut conn)
        .await
        .unwrap();
    assert_eq!(
        s.match_store
            .load_match(&mid)
            .await
            .unwrap()
            .unwrap()
            .0
            .cont
            .committed
            .result,
        Some(engine_core::GameResult::Win { player: 1 })
    );

    assert_eq!(delete(&s, &token).await.0, StatusCode::OK);
    let shared = s
        .uow
        .replay_repo()
        .get(before[0].id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(shared.winner, Some(1));
    assert!(shared.player0_deleted);
    assert!(rooms.get_room(&room.id).await.unwrap().is_none());
    rooms
        .bind_presence(&host.id.to_string(), &room.id, u64::MAX - 1)
        .await
        .unwrap();
    assert_eq!(
        rooms
            .presence_binding(&host.id.to_string())
            .await
            .unwrap()
            .room_id,
        None
    );
    assert!(
        rooms
            .create_room(&host.id.to_string(), "stale name", "stale room", None)
            .await
            .is_err()
    );
}

#[tokio::test]
#[ignore = "requires owned PostgreSQL/Redis via ACCOUNT_ERASURE_TEST_* variables"]
async fn durable_intents_retry_after_database_failure_and_keep_current_password_authority() {
    let cfg = config();
    let s = AppState::from_config(&cfg).await.unwrap();
    let (user, token) = member(&s, "Retry deletion").await;
    let function = format!("erasure_fail_{}", user.id.simple());
    s.uow.db().execute_unprepared(&format!(
        "CREATE FUNCTION {function}() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION 'injected deletion failure'; END $$; CREATE TRIGGER {function} BEFORE DELETE ON users FOR EACH ROW WHEN (OLD.id = '{}') EXECUTE FUNCTION {function}()",user.id
    )).await.unwrap();
    let (status, body) = delete(&s, &token).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["error"], "deletion_pending");
    assert!(
        s.uow
            .user_repo()
            .find_by_id(user.id)
            .await
            .unwrap()
            .is_some()
    );
    let events = committed_events(std::path::Path::new(&cfg.erasure_journal_dir));
    let intent = events
        .iter()
        .find(|event| event["user_id"] == user.id.to_string())
        .unwrap();
    assert!(intent["completion_of"].is_null());
    assert_eq!(intent.as_object().unwrap().len(), 5);
    let intent_id = intent["event_id"].clone();
    s.uow
        .db()
        .execute_unprepared(&format!(
            "DROP TRIGGER {function} ON users; DROP FUNCTION {function}()"
        ))
        .await
        .unwrap();
    let worker = crate::account_erasure::spawn_recovery(s.clone());
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        loop {
            if s.uow
                .user_repo()
                .find_by_id(user.id)
                .await
                .unwrap()
                .is_none()
                && committed_events(std::path::Path::new(&cfg.erasure_journal_dir))
                    .iter()
                    .any(|event| event["completion_of"] == intent_id)
            {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap();
    worker.abort();
    assert_eq!(delete(&s, &token).await.0, StatusCode::OK);
    let (changed, changed_token) = member(&s, "Current password").await;
    s.uow
        .user_repo()
        .set_password_hash(
            changed.id,
            &auth::hash_password("changed-password").unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(delete(&s, &changed_token).await.0, StatusCode::UNAUTHORIZED);
    assert!(
        !s.live
            .account_blocked(&changed.id.to_string())
            .await
            .unwrap()
    );
    assert_eq!(
        request(
            &router(s.clone()),
            "DELETE",
            "/v1/me",
            &changed_token,
            json!({"current_password":"changed-password","confirm":true})
        )
        .await
        .0,
        StatusCode::OK
    );
}

#[tokio::test]
#[ignore = "requires owned PostgreSQL/Redis via ACCOUNT_ERASURE_TEST_* variables"]
async fn concurrent_local_step_and_shared_finish_cannot_recreate_deleted_identity() {
    let cfg = config();
    let s = AppState::from_config(&cfg).await.unwrap();
    let (user, token) = member(&s, "Concurrent member").await;
    let (other, _) = member(&s, "Other participant").await;
    let local = record(&s, Some(user.id));
    let (mid, version) = s.match_store.new_match(local.clone()).await.unwrap();
    let frozen = serde_json::to_value(
        live_match::materialize_replay(
            &s.registry,
            &record(&s, None),
            Some(engine_core::GameResult::Win { player: 0 }),
        )
        .unwrap(),
    )
    .unwrap();
    let new = repo::replay::NewReplay {
        player0_deleted: false,
        player1_deleted: false,
        id: Uuid::new_v4(),
        player0_user_id: Some(user.id),
        player1_user_id: Some(other.id),
        player0_name: "Concurrent member".into(),
        player1_name: "Other participant".into(),
        winner: Some(0),
        result: Some(json!({"kind":"win","player":0})),
        turn_count: 1,
        data: frozen.clone(),
    };
    let id = new.id;
    let replay_repo = s.uow.replay_repo();
    let (deleted, _step, finished) = tokio::join!(
        delete(&s, &token),
        s.match_store.store_match(&mid, local, version),
        replay_repo.insert(new)
    );
    assert_eq!(deleted.0, StatusCode::OK);
    finished.unwrap();
    assert!(s.match_store.load_match(&mid).await.unwrap().is_none());
    let row = s.uow.replay_repo().get(id).await.unwrap().unwrap();
    assert_eq!(row.player0_user_id, None);
    assert_eq!(row.player0_name, "");
    assert!(row.player0_deleted);
    assert_eq!(row.player1_user_id, Some(other.id));
    assert_eq!(row.data["frames"], frozen["frames"]);
}

#[tokio::test]
#[ignore = "requires owned PostgreSQL/Redis and Node 22+ via ACCOUNT_ERASURE_TEST_* variables"]
async fn two_instances_revoke_real_websockets_after_account_erasure() {
    let cfg = config();
    let a = AppState::from_config(&cfg).await.unwrap();
    let b = AppState::from_config(&cfg).await.unwrap();
    let (_, token) = member(&a, "Cross-instance member").await;
    crate::handlers::live::spawn_deliverer(a.clone());
    crate::handlers::live::spawn_deliverer(b.clone());
    let mut servers = Vec::new();
    let mut urls = Vec::new();
    for state in [a, b] {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        urls.push(format!("http://{}", listener.local_addr().unwrap()));
        servers.push(tokio::spawn(async move {
            axum::serve(
                listener,
                router(state).into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await
            .unwrap();
        }));
    }
    let scratch = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.scratch/account_erasure_test");
    std::fs::create_dir_all(&scratch).unwrap();
    let fixture = scratch.join(format!("ws-fixture-{}.json", Uuid::new_v4()));
    std::fs::write(
        &fixture,
        serde_json::to_vec(&json!({"urls":urls,"token":token})).unwrap(),
    )
    .unwrap();
    let output = tokio::time::timeout(
        std::time::Duration::from_secs(40),
        tokio::process::Command::new("node")
            .arg(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/account-erasure-ws.mjs"
            ))
            .arg(&fixture)
            .output(),
    )
    .await
    .unwrap()
    .unwrap();
    for server in servers {
        server.abort();
    }
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    println!("{}", String::from_utf8_lossy(&output.stdout));
}

#[tokio::test]
#[ignore = "requires owned PostgreSQL/Redis via ACCOUNT_ERASURE_TEST_* variables"]
async fn erasure_before_intent_does_not_claim_acceptance_or_automatic_completion() {
    let cfg = config();
    let s = AppState::from_config(&cfg).await.unwrap();
    let (user, token) = member(&s, "Journal unavailable").await;
    let path = std::path::Path::new(&cfg.erasure_journal_dir);
    let moved = path.with_extension("temporarily-unavailable");
    std::fs::rename(path, &moved).unwrap();
    let response = delete(&s, &token).await;
    std::fs::rename(&moved, path).unwrap();
    assert_eq!(response.0, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(response.1["error"], "deletion_unconfirmed");
    assert!(
        s.uow
            .user_repo()
            .find_by_id(user.id)
            .await
            .unwrap()
            .is_some()
    );
    assert!(!s.live.account_blocked(&user.id.to_string()).await.unwrap());
    assert!(
        !committed_events(path)
            .iter()
            .any(|event| event["user_id"] == user.id.to_string())
    );
    s.erasure_journal.recover_pending(&s).await.unwrap();
    assert!(
        s.uow
            .user_repo()
            .find_by_id(user.id)
            .await
            .unwrap()
            .is_some()
    );
    assert_eq!(delete(&s, &token).await.0, StatusCode::OK);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let (user, token) = member(&s, "Journal write denied").await;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o500)).unwrap();
        let result = delete(&s, &token).await;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(
            result.0,
            StatusCode::SERVICE_UNAVAILABLE,
            "write-denial fixture must enforce owner permissions"
        );
        assert_eq!(result.1["error"], "deletion_unconfirmed");
        assert!(!s.live.account_blocked(&user.id.to_string()).await.unwrap());
        assert!(
            s.uow
                .user_repo()
                .find_by_id(user.id)
                .await
                .unwrap()
                .is_some()
        );
        assert!(
            !committed_events(path)
                .iter()
                .any(|event| event["user_id"] == user.id.to_string())
        );
        assert_eq!(delete(&s, &token).await.0, StatusCode::OK);
    }
}

#[tokio::test]
#[ignore = "requires owned PostgreSQL/Redis via ACCOUNT_ERASURE_TEST_* variables"]
async fn terminal_claim_keeps_its_replay_handoff_when_erasure_removes_the_room() {
    use live_match::ReplaySink;
    use std::future::Future;
    use std::task::Poll;
    let cfg = config();
    let s = AppState::from_config(&cfg).await.unwrap();
    let rooms = live_match::RedisRoomStore::connect(&cfg.redis_url)
        .await
        .unwrap();
    let (host, token) = member(&s, "Handoff host").await;
    let (guest, _) = member(&s, "Handoff guest").await;
    let room = rooms
        .create_room(&host.id.to_string(), "Handoff host", "Handoff", None)
        .await
        .unwrap();
    rooms
        .join_room(&room.id, &guest.id.to_string(), "Handoff guest", None)
        .await
        .unwrap();
    let mut rec = record(&s, None);
    rec.cont.committed.result = Some(engine_core::GameResult::Win { player: 0 });
    let (mid, _) = s.match_store.new_match(rec.clone()).await.unwrap();
    rooms.mark_in_game(&room.id, &mid).await.unwrap();
    assert!(
        rooms
            .mark_finished("missing-warm-finish-script")
            .await
            .unwrap()
            .is_none()
    );
    let mut claim = Box::pin(rooms.mark_finished(&room.id));
    // Suspend the claim response before any Rust-side post-read can run.
    std::future::poll_fn(|cx| {
        assert!(claim.as_mut().poll(cx).is_pending());
        Poll::Ready(())
    })
    .await;
    let mut conn = redis::Client::open(cfg.redis_url.as_str())
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap();
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        loop {
            let phase: Option<String> = redis::cmd("HGET")
                .arg(format!("dm:room:{}", room.id))
                .arg("status")
                .query_async(&mut conn)
                .await
                .unwrap();
            if phase.as_deref() == Some("finished") {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    assert_eq!(delete(&s, &token).await.0, StatusCode::OK);
    assert!(rooms.get_room(&room.id).await.unwrap().is_none());
    let captured = claim
        .await
        .unwrap()
        .expect("the finish claim must retain its atomic room snapshot");
    let replay = live_match::materialize_replay(
        &s.registry,
        &rec,
        Some(engine_core::GameResult::Win { player: 0 }),
    )
    .unwrap();
    let seats = std::array::from_fn(|index| {
        let seat = captured.seats[index].as_ref().unwrap();
        live_match::SeatIdentity {
            token: seat.token.clone(),
            display_name: seat.display_name.clone(),
        }
    });
    crate::handlers::replays::DbReplaySink { uow: s.uow.clone() }
        .persist(live_match::FinishedReplay { replay, seats })
        .await;
    let saved = s
        .uow
        .replay_repo()
        .list_by_participant(guest.id, 100, None)
        .await
        .unwrap();
    assert_eq!(saved.len(), 1);
    assert!(saved[0].player0_deleted);
    assert_eq!(saved[0].winner, Some(0));
    assert_eq!(saved[0].player0_name, "");
}

fn journal_snapshot(
    path: &std::path::Path,
) -> std::collections::BTreeMap<std::path::PathBuf, Vec<u8>> {
    std::fs::read_dir(path)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            let bytes = std::fs::read(&path).unwrap();
            (path, bytes)
        })
        .collect()
}

fn committed_events(path: &std::path::Path) -> Vec<Value> {
    std::fs::read_dir(path)
        .unwrap()
        .filter_map(|entry| {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|ext| ext == "commit") {
                assert!(std::fs::read(&path).unwrap().is_empty());
                Some(
                    serde_json::from_slice(
                        &std::fs::read(path.with_extension("event.json")).unwrap(),
                    )
                    .unwrap(),
                )
            } else {
                None
            }
        })
        .collect()
}

struct Replica {
    child: std::process::Child,
    url: String,
}

impl Drop for Replica {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Replica {
    async fn start(cfg: &config::AppConfig, scratch: &std::path::Path, durability: &str) -> Self {
        let id = Uuid::new_v4();
        let fixture = scratch.join(format!("{id}.json"));
        let ready = scratch.join(format!("{id}.ready"));
        std::fs::write(
            &fixture,
            serde_json::to_vec(&json!({
                "journal":cfg.erasure_journal_dir, "ready":ready, "durability":durability,
            }))
            .unwrap(),
        )
        .unwrap();
        let log = std::fs::File::create(scratch.join(format!("{id}.log"))).unwrap();
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--ignored",
                "--exact",
                "account_erasure::replica_test::serve_replica",
                "--nocapture",
            ])
            .env("ACCOUNT_ERASURE_REPLICA_FIXTURE", &fixture)
            .stdout(log.try_clone().unwrap())
            .stderr(log)
            .spawn()
            .unwrap();
        let mut replica = Self {
            child,
            url: String::new(),
        };
        tokio::time::timeout(std::time::Duration::from_secs(20), async {
            loop {
                assert!(
                    replica.child.try_wait().unwrap().is_none(),
                    "replica exited; see {}",
                    fixture.display()
                );
                if let Ok(url) = std::fs::read_to_string(&ready) {
                    replica.url = url;
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("replica startup");
        replica
    }
}

async fn concurrent_http(scratch: &std::path::Path, fixture: Value) {
    let path = scratch.join(format!("http-{}.json", Uuid::new_v4()));
    std::fs::write(&path, serde_json::to_vec(&fixture).unwrap()).unwrap();
    let output = tokio::time::timeout(
        std::time::Duration::from_secs(30),
        tokio::process::Command::new("node")
            .arg(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/account-erasure-concurrency.mjs"
            ))
            .arg(path)
            .kill_on_drop(true)
            .output(),
    )
    .await
    .unwrap()
    .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[tokio::test]
#[ignore = "requires owned PostgreSQL/Redis and Node 22+ via ACCOUNT_ERASURE_TEST_* variables"]
async fn independent_processes_retry_immutable_intents_and_restore_old_accounts() {
    for durability in ["filesystem", "object-mount"] {
        let mut cfg = config();
        cfg.erasure_journal_durability = durability.parse().unwrap();
        let s = AppState::from_config(&cfg).await.unwrap();
        let scratch = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../.scratch/account-erasure-replicas")
            .join(Uuid::new_v4().to_string());
        std::fs::create_dir_all(&scratch).unwrap();
        let a = Replica::start(&cfg, &scratch, durability).await;
        let b = Replica::start(&cfg, &scratch, durability).await;
        let c = Replica::start(&cfg, &scratch, durability).await;
        let (alice, token) = member(&s, "Concurrent account").await;
        let (bob, bob_token) = member(&s, "Concurrent other").await;
        let (carol, carol_token) = member(&s, "Concurrent third").await;
        let requests = json!([
            {"url":a.url,"token":token,"status":200},
            {"url":b.url,"token":token,"status":200},
            {"url":c.url,"token":token,"status":200},
            {"url":a.url,"token":bob_token,"status":200},
            {"url":b.url,"token":carol_token,"status":200},
        ]);
        concurrent_http(&scratch, json!({"requests":requests})).await;
        let path = std::path::Path::new(&cfg.erasure_journal_dir);
        let before = journal_snapshot(path);
        let events = committed_events(path);
        assert_eq!(
            events
                .iter()
                .filter(|e| e["completion_of"].is_null())
                .count(),
            5
        );
        assert_eq!(
            events
                .iter()
                .filter(|e| !e["completion_of"].is_null())
                .count(),
            5
        );
        concurrent_http(
            &scratch,
            json!({"requests":[
                {"url":b.url,"token":token,"status":200},
                {"url":c.url,"token":token,"status":200},
                {"url":a.url,"token":bob_token,"status":200},
                {"url":b.url,"token":carol_token,"status":200}
            ]}),
        )
        .await;
        concurrent_http(
            &scratch,
            json!({"requests":[
                {"url":a.url,"token":token,"status":429,"error":"too many requests"}
            ]}),
        )
        .await;
        for (path, bytes) in before {
            assert_eq!(std::fs::read(path).unwrap(), bytes);
        }

        let (lost, lost_token) = member(&s, "Lost acknowledgement").await;
        concurrent_http(
            &scratch,
            json!({"requests":[
                {"url":a.url,"token":lost_token,"status":200,"lose_reply":true}
            ]}),
        )
        .await;
        assert!(
            s.uow
                .user_repo()
                .find_by_id(lost.id)
                .await
                .unwrap()
                .is_none()
        );
        let before = journal_snapshot(path);
        concurrent_http(
            &scratch,
            json!({"requests":[
                {"url":b.url,"token":lost_token,"status":200}
            ]}),
        )
        .await;
        for (path, bytes) in before {
            assert_eq!(std::fs::read(path).unwrap(), bytes);
        }

        let (pending, pending_token) = member(&s, "Interrupted cleanup").await;
        let function = format!("erasure_fault_{}", pending.id.simple());
        s.uow.db().execute_unprepared(&format!(
            "CREATE FUNCTION {function}() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION 'injected replica deletion failure'; END $$; CREATE TRIGGER {function} BEFORE DELETE ON users FOR EACH ROW WHEN (OLD.id = '{}') EXECUTE FUNCTION {function}()", pending.id
        )).await.unwrap();
        concurrent_http(
            &scratch,
            json!({"requests":[
                {"url":a.url,"token":pending_token,"status":503,"error":"deletion_pending"}
            ]}),
        )
        .await;
        drop(a);
        assert!(
            s.uow
                .user_repo()
                .find_by_id(pending.id)
                .await
                .unwrap()
                .is_some()
        );
        let pending_events = committed_events(path);
        let intent = pending_events
            .iter()
            .find(|e| e["user_id"] == pending.id.to_string())
            .unwrap();
        assert!(intent["completion_of"].is_null());
        assert!(
            !pending_events
                .iter()
                .any(|e| e["completion_of"] == intent["event_id"])
        );
        s.uow
            .db()
            .execute_unprepared(&format!(
                "DROP TRIGGER {function} ON users; DROP FUNCTION {function}()"
            ))
            .await
            .unwrap();
        concurrent_http(
            &scratch,
            json!({"requests":[
                {"url":b.url,"token":pending_token,"status":200},
                {"url":c.url,"token":pending_token,"status":200}
            ]}),
        )
        .await;
        s.erasure_journal.recover_pending(&s).await.unwrap();
        let completed = committed_events(path);
        for intent in completed.iter().filter(|e| e["completion_of"].is_null()) {
            assert!(
                completed
                    .iter()
                    .any(|e| e["completion_of"] == intent["event_id"])
            );
        }
        drop(b);
        drop(c);

        let saved = journal_snapshot(path);
        for user in [&alice, &bob, &carol, &lost, &pending] {
            let mut restored = user.clone().into_active_model().reset_all();
            restored.id = Set(user.id);
            restored.insert(s.uow.db()).await.unwrap();
        }
        let (fresh_a, fresh_b) = tokio::join!(
            Replica::start(&cfg, &scratch, durability),
            Replica::start(&cfg, &scratch, durability)
        );
        assert_eq!(journal_snapshot(path), saved);
        for user in [&alice, &bob, &carol, &lost, &pending] {
            assert!(
                s.uow
                    .user_repo()
                    .find_by_id(user.id)
                    .await
                    .unwrap()
                    .is_none()
            );
        }
        concurrent_http(&scratch, json!({
            "requests":[{"url":fresh_a.url,"token":token,"status":429,"error":"too many requests"}],
            "revoked":[{"url":fresh_a.url,"token":token},{"url":fresh_b.url,"token":pending_token}]
        })).await;
        drop(fresh_a);
        drop(fresh_b);
        println!(
            "replica processes passed: {durability}; concurrent retries, failed cleanup, cold restart and old-user restore"
        );
        std::fs::remove_dir_all(path).unwrap();
        std::fs::remove_dir_all(scratch).unwrap();
    }
}
