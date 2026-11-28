use crate::{AppState, handlers::live, router};
use live_match::{RedisRoomStore, RoomStore};
use serde_json::json;
use std::{path::PathBuf, time::Duration};

async fn subscriber_ids(url: &str) -> Vec<String> {
    let mut conn = redis::Client::open(url)
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap();
    let list: String = redis::cmd("CLIENT")
        .arg("LIST")
        .arg("TYPE")
        .arg("pubsub")
        .query_async(&mut conn)
        .await
        .unwrap();
    list.lines()
        .filter_map(|line| {
            line.split_whitespace()
                .find_map(|field| field.strip_prefix("id=").map(str::to_owned))
        })
        .collect()
}

async fn fixture_room(
    state: &AppState,
    rooms: &RedisRoomStore,
    members: &[String],
) -> (String, String) {
    let room = state
        .live
        .create_room(&members[0], "Recovery host", "Recovery fixture", None)
        .await
        .unwrap();
    state
        .live
        .join_room(&members[1], "Recovery guest", &room.id, None)
        .await
        .unwrap();
    for seat in 0..2 {
        rooms
            .set_deck(&room.id, seat, Some("fixture".into()))
            .await
            .unwrap();
        rooms.set_ready(&room.id, seat, true).await.unwrap();
    }
    let scenario = serde_json::from_value(json!({"memory":6,"players":[
        {"hand":["ST1-02","BT1-010"]},{"hand":["BT1-011"]}
    ]}))
    .unwrap();
    let record = live_match::scenario_record(&state.registry, &scenario).unwrap();
    let (match_id, _) = state.match_store.new_match(record).await.unwrap();
    rooms
        .mark_in_game(&room.id, &match_id)
        .await
        .unwrap()
        .unwrap();
    (room.id, match_id)
}

#[tokio::test]
#[ignore = "requires dedicated LIVE_RECOVERY_DATABASE_URL, LIVE_RECOVERY_REDIS_URL, LIVE_RECOVERY_REDIS_CONTAINER and Node >=22"]
async fn two_nodes_recover_real_websockets_without_replaying_inputs() {
    let redis_url = std::env::var("LIVE_RECOVERY_REDIS_URL").expect("dedicated Redis URL");
    let database_url = std::env::var("LIVE_RECOVERY_DATABASE_URL").expect("dedicated database URL");
    let container = std::env::var("LIVE_RECOVERY_REDIS_CONTAINER").expect("dedicated container");
    assert!(
        subscriber_ids(&redis_url).await.is_empty(),
        "use a dedicated idle Redis"
    );
    let mut cfg = config::AppConfig::init();
    cfg.erasure_journal_dir = crate::state::test_erasure_journal();
    cfg.database_url = database_url;
    cfg.redis_url = redis_url.clone();
    cfg.jwt_secret = uuid::Uuid::new_v4().to_string();
    cfg.smtp_url.clear();
    let host = AppState::from_config(&cfg).await.unwrap();
    let host_subscriber = subscriber_ids(&redis_url).await;
    assert_eq!(host_subscriber.len(), 1);
    let guest = AppState::from_config(&cfg).await.unwrap();
    let guest_subscriber = subscriber_ids(&redis_url)
        .await
        .into_iter()
        .find(|id| !host_subscriber.contains(id))
        .unwrap();
    let password = "recovery-fixture-password";
    let hash = auth::hash_password(password).unwrap();
    let mut members = Vec::new();
    let mut tokens = Vec::new();
    let mut emails = Vec::new();
    for name in ["Recovery host", "Recovery guest", "Recovery outsider"] {
        let email = format!("recovery-{}@example.test", uuid::Uuid::new_v4());
        let user = host
            .uow
            .user_repo()
            .insert(&email, &hash, name)
            .await
            .unwrap();
        host.uow
            .user_repo()
            .set_email_verified(user.id)
            .await
            .unwrap();
        let id = user.id.to_string();
        tokens.push(
            auth::issue_session(
                &host.jwt_keys,
                &id,
                name,
                chrono::Utc::now().timestamp() as u64,
                3600,
            )
            .unwrap(),
        );
        members.push(id);
        emails.push(email);
    }
    let rooms = RedisRoomStore::connect(&redis_url).await.unwrap();
    let (room_id, match_id) = fixture_room(&host, &rooms, &members).await;
    let mut urls = Vec::new();
    let mut servers = Vec::new();
    for state in [host.clone(), guest.clone()] {
        live::spawn_deliverer(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        urls.push(format!("http://{}", listener.local_addr().unwrap()));
        servers.push(tokio::spawn(async move {
            axum::serve(
                listener,
                router::router(state).into_make_service_with_connect_info::<std::net::SocketAddr>(),
            )
            .await
            .unwrap();
        }));
    }
    let path = std::env::temp_dir().join(format!("live-recovery-{}.json", uuid::Uuid::new_v4()));
    let mut fixture = json!({"urls": urls,"tokens": tokens,"room_id":room_id,"match_id":match_id,
        "host_subscriber":host_subscriber[0],"guest_subscriber":guest_subscriber,"container":container,"redis_url":redis_url});
    std::fs::write(&path, serde_json::to_vec(&fixture).unwrap()).unwrap();
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../scripts/live-subscription-recovery.mjs");
    let child = tokio::task::spawn_blocking(move || {
        std::process::Command::new("node")
            .arg(script)
            .arg(&path)
            .status()
    });
    let result = tokio::time::timeout(Duration::from_secs(120), child)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert!(result.success(), "real WebSocket controls failed");
    let (record, nonce) = host
        .match_store
        .load_match(&match_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(nonce, 3, "one play and one concession only");
    assert_eq!(
        record.inputs.len(),
        1,
        "synchronization must not replay an input"
    );
    assert_eq!(record.cont.committed.players[0].battle.len(), 1);
    assert_eq!(record.cont.committed.memory, 4);
    assert_eq!(
        record.cont.committed.result,
        Some(engine_core::GameResult::Win { player: 1 })
    );
    if let Ok(ui_file) = std::env::var("LIVE_RECOVERY_UI_READY_FILE") {
        let (room_id, match_id) = fixture_room(&host, &rooms, &members).await;
        fixture["room_id"] = json!(room_id);
        fixture["match_id"] = json!(match_id);
        fixture["email"] = json!(emails[0]);
        fixture["password"] = json!(password);
        fixture["host_subscriber"] = json!(
            subscriber_ids(&redis_url)
                .await
                .into_iter()
                .find(|id| host_subscriber.contains(id))
                .unwrap()
        );
        std::fs::write(&ui_file, serde_json::to_vec_pretty(&fixture).unwrap()).unwrap();
        let release = format!("{ui_file}.release");
        tokio::time::timeout(Duration::from_secs(600), async {
            while !std::path::Path::new(&release).exists() {
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        })
        .await
        .expect("UI fixture release timed out");
    }
    for server in servers {
        server.abort();
    }
}
