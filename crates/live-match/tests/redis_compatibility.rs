//! Run the writer with the old client, then the reader with the upgraded client on the same
//! isolated Redis. REDIS_COMPAT_FIXTURE names a temporary manifest, not a product fixture.

use std::{collections::BTreeMap, path::PathBuf, sync::Arc};

use engine_core::{Answer, card_registry};
use live_match::{LiveService, MatchStore, RedisBus, RedisRoomStore, RedisStore, RoomStore};
use serde_json::{Value, json};

fn url() -> String {
    std::env::var("REDIS_URL").expect("dedicated REDIS_URL")
}

fn fixture_path() -> PathBuf {
    std::env::var_os("REDIS_COMPAT_FIXTURE")
        .expect("temporary REDIS_COMPAT_FIXTURE path")
        .into()
}

async fn raw() -> redis::aio::MultiplexedConnection {
    redis::Client::open(url())
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap()
}

#[tokio::test]
#[ignore = "requires isolated REDIS_URL and REDIS_COMPAT_FIXTURE; run on the old client first"]
async fn write_cross_version_fixture() {
    let store = Arc::new(RedisStore::connect(&url()).await.unwrap());
    let rooms = Arc::new(RedisRoomStore::connect(&url()).await.unwrap());
    let service = LiveService::new(
        rooms.clone(),
        store.clone(),
        Arc::new(RedisBus::connect(&url()).await.unwrap()),
        Arc::new(card_registry()),
    );
    let host = format!("compat-{}", uuid::Uuid::new_v4());
    let guest = format!("{host}-guest");
    let room = service
        .create_room(&host, "Host", "跨版本房間", Some("secret"))
        .await
        .unwrap();
    service
        .join_room(&guest, "Guest", &room.id, Some("secret"))
        .await
        .unwrap();
    let code = deck_codec::encode(&deck_codec::Deck {
        name: "Compatibility".into(),
        language: "en".into(),
        icon: None,
        digi_eggs: vec![deck_codec::Card {
            number: "ST1-01".into(),
            count: 4,
            parallel_id: 0,
        }],
        deck: (2..=14)
            .map(|n| deck_codec::Card {
                number: format!("ST1-{n:02}"),
                count: if n == 14 { 2 } else { 4 },
                parallel_id: 0,
            })
            .collect(),
        sideboard: vec![],
    })
    .unwrap();
    for token in [&host, &guest] {
        service
            .pick_deck(token, &room.id, Some(code.clone()))
            .await
            .unwrap();
        service.set_ready(token, &room.id, true).await.unwrap();
    }
    let opening = service
        .rehydrate(&host)
        .await
        .unwrap()
        .unwrap()
        .game
        .unwrap();
    let chooser = opening.proj.output.decision.unwrap().chooser;
    service
        .answer(
            if chooser == 0 { &host } else { &guest },
            &room.id,
            Answer::Bool(false),
        )
        .await
        .unwrap();
    let id = opening.match_id;
    let (record, version) = store.load_match(&id).await.unwrap().unwrap();
    assert!(record.cont.pregame.is_some());
    assert_eq!(
        record.inputs.len(),
        1,
        "the fixture carries a partially answered opening"
    );
    record.validate().unwrap();
    let mut conn = raw().await;
    for key in [format!("dm:match:{id}"), format!("dm:match:{id}:ver")] {
        let _: i64 = redis::cmd("EXPIRE")
            .arg(key)
            .arg(7200)
            .query_async(&mut conn)
            .await
            .unwrap();
    }
    let blob: String = redis::cmd("GET")
        .arg(format!("dm:match:{id}"))
        .query_async(&mut conn)
        .await
        .unwrap();
    let hash: BTreeMap<String, String> = redis::cmd("HGETALL")
        .arg(format!("dm:room:{}", room.id))
        .query_async(&mut conn)
        .await
        .unwrap();
    std::fs::write(
        fixture_path(),
        serde_json::to_vec_pretty(&json!({
            "id": id, "version": version, "blob": blob,
            "room_id": room.id, "room_hash": hash, "host": host, "guest": guest,
        }))
        .unwrap(),
    )
    .unwrap();
}

#[tokio::test]
#[ignore = "requires the old writer's isolated REDIS_URL and REDIS_COMPAT_FIXTURE"]
async fn read_and_resume_cross_version_fixture() {
    let fixture: Value = serde_json::from_slice(&std::fs::read(fixture_path()).unwrap()).unwrap();
    let id = fixture["id"].as_str().unwrap();
    let room_id = fixture["room_id"].as_str().unwrap();
    let store = Arc::new(RedisStore::connect(&url()).await.unwrap());
    let (record, version) = store.load_match(id).await.unwrap().unwrap();
    assert_eq!(version, fixture["version"].as_u64().unwrap());
    assert_eq!(
        serde_json::to_string(&record).unwrap(),
        fixture["blob"].as_str().unwrap()
    );
    record.validate().unwrap();
    let rooms = Arc::new(RedisRoomStore::connect(&url()).await.unwrap());
    let room = rooms.get_room(room_id).await.unwrap().unwrap();
    assert_eq!(room.name, "跨版本房間");
    assert_eq!(room.password.as_deref(), Some("secret"));
    assert_eq!(
        rooms
            .lookup_presence(fixture["host"].as_str().unwrap())
            .await
            .unwrap()
            .as_deref(),
        Some(room_id)
    );
    let mut conn = raw().await;
    let hash: BTreeMap<String, String> = redis::cmd("HGETALL")
        .arg(format!("dm:room:{room_id}"))
        .query_async(&mut conn)
        .await
        .unwrap();
    assert_eq!(serde_json::to_value(hash).unwrap(), fixture["room_hash"]);
    for key in [format!("dm:match:{id}"), format!("dm:match:{id}:ver")] {
        let ttl: i64 = redis::cmd("TTL")
            .arg(key)
            .query_async(&mut conn)
            .await
            .unwrap();
        assert!(
            (1..=7200).contains(&ttl),
            "reading must not reset TTL: {ttl}"
        );
    }
    let service = LiveService::new(
        rooms.clone(),
        store.clone(),
        Arc::new(RedisBus::connect(&url()).await.unwrap()),
        Arc::new(card_registry()),
    );
    let mut chooser = 0;
    for (seat, field) in [(0, "host"), (1, "guest")] {
        let recovered = service
            .rehydrate(fixture[field].as_str().unwrap())
            .await
            .unwrap()
            .unwrap()
            .game
            .unwrap();
        assert_eq!(recovered.seat, seat);
        assert_eq!(recovered.nonce, version);
        assert_eq!(recovered.match_id, id);
        chooser = recovered.proj.output.decision.unwrap().chooser;
    }
    let token = fixture[if chooser == 0 { "host" } else { "guest" }]
        .as_str()
        .unwrap();
    service
        .answer(token, room_id, Answer::Bool(false))
        .await
        .unwrap();
    let (record, stored_version) = store.load_match(id).await.unwrap().unwrap();
    assert_eq!(stored_version, version + 1);
    assert!(record.cont.pregame.is_none());
    assert!(!record.log.is_empty());
    assert_eq!(record.inputs.len(), 2);
    record.validate().unwrap();
    let fresh = RedisStore::connect(&url()).await.unwrap();
    let (reloaded, found) = fresh.load_match(id).await.unwrap().unwrap();
    assert_eq!(found, fixture["version"].as_u64().unwrap() + 1);
    assert_eq!(
        serde_json::to_value(reloaded).unwrap(),
        serde_json::to_value(record).unwrap()
    );
    for key in [format!("dm:match:{id}"), format!("dm:match:{id}:ver")] {
        let ttl: i64 = redis::cmd("TTL")
            .arg(key)
            .query_async(&mut conn)
            .await
            .unwrap();
        assert!(
            (43190..=43200).contains(&ttl),
            "a successful write refreshes TTL: {ttl}"
        );
    }
}
