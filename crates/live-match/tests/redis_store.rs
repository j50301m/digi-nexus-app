//! Redis integration tests for [`RedisStore`]. `#[ignore]` by default — they need a
//! running Redis. Run with:
//!   docker compose up -d redis
//!   cargo test -p live-match --test redis_store -- --ignored
//! (override the URL with `REDIS_URL=redis://host:port`).

use engine_core::{Continuation, Game};
use live_match::{MatchOrigin, MatchRecord, MatchStore, RedisStore, StoreError};

fn redis_url() -> String {
    // Defaults to the docker-compose redis (host port 6381); override with REDIS_URL.
    std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6381".into())
}

/// A minimal match record; `memory` distinguishes otherwise-identical records.
fn sample_record(memory: i32) -> MatchRecord {
    let mut g = Game::new();
    g.memory = memory;
    MatchRecord {
        cont: Continuation {
            committed: g,
            in_flight: None,
            answers: vec![],
            pregame: None,
        },
        log: vec![],
        next_seq: 0,
        inputs: vec![],
        events_delivered: 0,
        board_seq: 0,
        origin: MatchOrigin {
            deck_a: "DECK_A".into(),
            deck_b: "DECK_B".into(),
            first: 0,
            seed: 7,
            bot: None,
            manual_breeding_skip: false,
            playground: false,
            owner: None,
        },
        replay_id: None,
        recording: None,
    }
}

fn json(rec: &MatchRecord) -> serde_json::Value {
    serde_json::to_value(rec).expect("serialize record")
}

#[tokio::test]
#[ignore = "needs a running Redis (docker compose up -d redis)"]
async fn round_trip_survives_a_fresh_store_instance() {
    let rec = sample_record(42);
    let want = json(&rec);

    // Write via one instance...
    let writer = RedisStore::connect(&redis_url()).await.expect("connect");
    let (id, ver) = writer.new_match(rec).await.expect("new_match");
    assert_eq!(ver, 1, "a fresh match starts at version 1");

    // ...load via a SECOND, independently-connected instance (no shared in-process state) —
    // proving the match lives entirely in Redis and any node can resume it.
    let reader = RedisStore::connect(&redis_url()).await.expect("connect 2");
    let (loaded, lver) = reader
        .load_match(&id)
        .await
        .expect("load_match")
        .expect("the match exists");
    assert_eq!(lver, 1);
    assert_eq!(json(&loaded), want, "round-trip is byte-equivalent");
}

#[tokio::test]
#[ignore = "needs a running Redis (docker compose up -d redis)"]
async fn cas_rejects_a_lost_update() {
    let store = RedisStore::connect(&redis_url()).await.expect("connect");
    let (id, v1) = store.new_match(sample_record(1)).await.expect("new_match");
    assert_eq!(v1, 1);

    // First writer at the loaded version wins; the store advances to version 2.
    let v2 = store
        .store_match(&id, sample_record(2), v1)
        .await
        .expect("first store wins");
    assert_eq!(v2, 2);

    // A second writer still holding the stale version 1 is rejected (lost update).
    let err = store
        .store_match(&id, sample_record(3), v1)
        .await
        .expect_err("stale write must conflict");
    assert!(
        matches!(
            err,
            StoreError::Conflict {
                expected: 1,
                found: 2
            }
        ),
        "expected Conflict {{expected: 1, found: 2}}, got {err:?}"
    );

    // Retrying at the current version succeeds.
    let v3 = store
        .store_match(&id, sample_record(3), v2)
        .await
        .expect("retry at current version");
    assert_eq!(v3, 3);

    // The last successful write is what persists.
    let (loaded, _) = store.load_match(&id).await.unwrap().unwrap();
    assert_eq!(loaded.cont.committed.memory, 3);
}

#[tokio::test]
#[ignore = "needs a running Redis (docker compose up -d redis)"]
async fn missing_match_loads_none() {
    let store = RedisStore::connect(&redis_url()).await.expect("connect");
    let got = store
        .load_match("does-not-exist-deadbeef")
        .await
        .expect("load_match ok");
    assert!(got.is_none(), "an absent match loads as None");
}

#[tokio::test]
#[ignore = "needs a running Redis (docker compose up -d redis)"]
async fn half_present_match_loads_none() {
    // A match whose `:ver` key is gone (e.g. externally evicted under maxmemory) must read as
    // absent — not as a misleading version-1 record. (Revert load_match's "require both keys"
    // → this returns Some(..) → fails.)
    let store = RedisStore::connect(&redis_url()).await.expect("connect");
    let (id, _) = store.new_match(sample_record(5)).await.expect("new_match");

    // Delete just the version key via a raw connection.
    let client = redis::Client::open(redis_url()).expect("client");
    let mut conn = client
        .get_multiplexed_async_connection()
        .await
        .expect("raw conn");
    let _: () = redis::cmd("DEL")
        .arg(format!("dm:match:{id}:ver"))
        .query_async(&mut conn)
        .await
        .expect("del ver key");

    assert!(
        store.load_match(&id).await.expect("load").is_none(),
        "a half-present match (blob without version) reads as None"
    );
}

#[tokio::test]
#[ignore = "needs a running Redis"]
async fn concurrent_writers_preserve_one_winner_and_ttl() {
    let first = RedisStore::connect(&redis_url()).await.unwrap();
    let second = RedisStore::connect(&redis_url()).await.unwrap();
    let (id, version) = first.new_match(sample_record(1)).await.unwrap();
    let mut conn = redis::Client::open(redis_url())
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap();
    let keys = [format!("dm:match:{id}"), format!("dm:match:{id}:ver")];
    for key in &keys {
        let ttl: i64 = redis::cmd("TTL")
            .arg(key)
            .query_async(&mut conn)
            .await
            .unwrap();
        assert!((43190..=43200).contains(&ttl));
        let _: i64 = redis::cmd("EXPIRE")
            .arg(key)
            .arg(600)
            .query_async(&mut conn)
            .await
            .unwrap();
    }
    let (a, b) = tokio::join!(
        first.store_match(&id, sample_record(2), version),
        second.store_match(&id, sample_record(3), version),
    );
    let winner = match (&a, &b) {
        (
            Ok(2),
            Err(StoreError::Conflict {
                expected: 1,
                found: 2,
            }),
        ) => 2,
        (
            Err(StoreError::Conflict {
                expected: 1,
                found: 2,
            }),
            Ok(2),
        ) => 3,
        _ => panic!("exactly one writer must win: {a:?}, {b:?}"),
    };
    let (record, found) = first.load_match(&id).await.unwrap().unwrap();
    assert_eq!(found, 2);
    assert_eq!(record.cont.committed.memory, winner);
    assert_eq!(
        json(&record),
        json(&sample_record(winner)),
        "the entire winning record survives"
    );
    for key in &keys {
        let ttl: i64 = redis::cmd("TTL")
            .arg(key)
            .query_async(&mut conn)
            .await
            .unwrap();
        assert!((43190..=43200).contains(&ttl), "CAS must refresh both keys");
        let _: i64 = redis::cmd("EXPIRE")
            .arg(key)
            .arg(600)
            .query_async(&mut conn)
            .await
            .unwrap();
    }
    assert!(matches!(
        first.store_match(&id, sample_record(4), version).await,
        Err(StoreError::Conflict { .. })
    ));
    for key in &keys {
        let ttl: i64 = redis::cmd("TTL")
            .arg(key)
            .query_async(&mut conn)
            .await
            .unwrap();
        assert!(
            (590..=600).contains(&ttl),
            "failed CAS and read cannot extend TTL"
        );
    }
}
