use live_match::{RedisRoomStore, RoomStore};
use std::{
    net::SocketAddr,
    time::{Duration, Instant},
};

struct Owned(String);
impl Drop for Owned {
    fn drop(&mut self) {
        for command in [vec!["CLIENT", "UNPAUSE"], vec!["FLUSHDB"]] {
            let _ = std::process::Command::new("docker")
                .args(["exec", &self.0, "redis-cli"])
                .args(command)
                .output();
        }
    }
}

async fn fixture() -> (Owned, RedisRoomStore, redis::aio::MultiplexedConnection) {
    let url = std::env::var("ACTIVE_MATCH_METRICS_REDIS_URL").expect("dedicated Redis URL");
    let address: SocketAddr = url
        .strip_prefix("redis://")
        .unwrap()
        .trim_end_matches('/')
        .parse()
        .unwrap();
    assert!(address.ip().is_loopback() && ![6379, 6381].contains(&address.port()));
    let container =
        std::env::var("ACTIVE_MATCH_METRICS_REDIS_CONTAINER").expect("owned Redis container");
    let output = std::process::Command::new("docker")
        .args(["inspect", &container])
        .output()
        .unwrap();
    assert!(output.status.success());
    let info: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        info[0]["Config"]["Labels"]["codex.task"],
        "active_matches_test"
    );
    assert_eq!(
        info[0]["NetworkSettings"]["Ports"]["6379/tcp"][0]["HostPort"]
            .as_str()
            .unwrap(),
        address.port().to_string()
    );
    let mut conn = redis::Client::open(url.as_str())
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap();
    assert_eq!(
        redis::cmd("DBSIZE")
            .query_async::<u64>(&mut conn)
            .await
            .unwrap(),
        0
    );
    let owner = Owned(container);
    let store = RedisRoomStore::connect(&url).await.unwrap();
    (owner, store, conn)
}

#[tokio::test]
#[ignore = "requires explicitly owned empty Redis; creates legacy hashes and expiry controls"]
async fn complete_samples_cover_legacy_sparse_pages_expiry_deletion_and_races() {
    let (_owner, store, mut conn) = fixture().await;
    let mut seed = redis::pipe();
    for index in 0..1200 {
        seed.cmd("HSET")
            .arg(format!("dm:room:legacy-{index}"))
            .arg("status")
            .arg(if index < 600 { "in_game" } else { "finished" })
            .ignore();
        seed.cmd("PEXPIRE")
            .arg(format!("dm:room:legacy-{index}"))
            .arg(60_000)
            .ignore();
        seed.cmd("SET")
            .arg(format!("dm:carddisp:noise-{index}"))
            .arg("unrelated")
            .ignore();
    }
    seed.cmd("SET")
        .arg("dm:room:binding-version")
        .arg(1)
        .ignore();
    seed.query_async::<()>(&mut conn).await.unwrap();
    let before: i64 = redis::cmd("PTTL")
        .arg("dm:room:legacy-5")
        .query_async(&mut conn)
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(store.count_in_game().await.unwrap(), 600);
    let after: i64 = redis::cmd("PTTL")
        .arg("dm:room:legacy-5")
        .query_async(&mut conn)
        .await
        .unwrap();
    assert!(
        after > 0 && after <= before,
        "observation must not renew TTL"
    );
    redis::cmd("DEL")
        .arg("dm:room:legacy-0")
        .query_async::<i64>(&mut conn)
        .await
        .unwrap();
    redis::cmd("PEXPIRE")
        .arg("dm:room:legacy-1")
        .arg(1)
        .query_async::<i64>(&mut conn)
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(store.count_in_game().await.unwrap(), 598);
    let room = store
        .create_room("host", "Host", "Race", None)
        .await
        .unwrap();
    store.mark_in_game(&room.id, "fixture").await.unwrap();
    assert_eq!(store.count_in_game().await.unwrap(), 599);
    let (sample, finished) = tokio::join!(store.count_in_game(), store.mark_finished(&room.id));
    assert!(finished.unwrap().is_some());
    assert!([598, 599].contains(&sample.unwrap()));
    assert_eq!(store.count_in_game().await.unwrap(), 598);
}

#[tokio::test]
#[ignore = "requires explicitly owned empty Redis; pauses that server for a deadline control"]
async fn sample_deadline_does_not_change_persistent_player_response_policy() {
    let (_owner, store, mut conn) = fixture().await;
    let room = store
        .create_room("host", "Host", "Deadline", None)
        .await
        .unwrap();
    let before: String = redis::cmd("CLIENT")
        .arg("LIST")
        .arg("TYPE")
        .arg("NORMAL")
        .query_async(&mut conn)
        .await
        .unwrap();
    redis::cmd("CLIENT")
        .arg("PAUSE")
        .arg(2600)
        .arg("ALL")
        .query_async::<String>(&mut conn)
        .await
        .unwrap();
    let start = Instant::now();
    let (sample, player) = tokio::join!(
        async {
            let result = store.count_in_game().await;
            (start.elapsed(), result)
        },
        store.get_room(&room.id)
    );
    let error = sample.1.unwrap_err();
    assert!(error.to_string().contains("deadline"), "{error}");
    assert!(sample.0 >= Duration::from_millis(1800) && sample.0 < Duration::from_secs(3));
    assert_eq!(player.unwrap().unwrap().id, room.id);
    tokio::time::sleep(Duration::from_millis(50)).await;
    let after: String = redis::cmd("CLIENT")
        .arg("LIST")
        .arg("TYPE")
        .arg("NORMAL")
        .query_async(&mut conn)
        .await
        .unwrap();
    assert_eq!(
        after.lines().count(),
        before.lines().count(),
        "cancelled samples must not leave connections behind"
    );
    assert_eq!(store.count_in_game().await.unwrap(), 0);
}
