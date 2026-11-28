//! Fault injection is opt-in and must target a disposable Redis instance: Pub/Sub channels
//! and CLIENT KILL/PAUSE affect the whole server, not just the URL's selected database.

use std::time::Duration;

use live_match::{BusEvent, MatchBus, MatchStore, RedisBus, RedisRoomStore, RedisStore, RoomStore};
use tokio::time::{sleep, timeout};

fn url() -> String {
    std::env::var("REDIS_FAULT_TEST_URL").expect("explicit disposable REDIS_FAULT_TEST_URL")
}

async fn control() -> redis::aio::MultiplexedConnection {
    redis::Client::open(url())
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap()
}

fn event() -> BusEvent {
    BusEvent::SeatPresence {
        room_id: uuid::Uuid::new_v4().to_string(),
        revision: 42,
        seat_tokens: ["host".into(), "guest".into()],
        seat: 1,
        online: false,
        grace_secs: 90,
    }
}

async fn pause(conn: &mut redis::aio::MultiplexedConnection) {
    let _: () = redis::cmd("CLIENT")
        .arg("PAUSE")
        .arg(850)
        .arg("ALL")
        .query_async(conn)
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "requires disposable REDIS_FAULT_TEST_URL; pauses the entire server"]
async fn persistent_commands_keep_their_original_response_timeout() {
    let matches = RedisStore::connect(&url()).await.unwrap();
    let rooms = RedisRoomStore::connect(&url()).await.unwrap();
    let bus = RedisBus::connect(&url()).await.unwrap();
    let mut receiver = bus.subscribe();
    let room = rooms
        .create_room("slow-host", "Host", "slow", None)
        .await
        .unwrap();
    let mut conn = control().await;
    pause(&mut conn).await;
    assert!(
        timeout(Duration::from_secs(5), matches.load_match("slow-absent"))
            .await
            .unwrap()
            .unwrap()
            .is_none()
    );
    pause(&mut conn).await;
    assert_eq!(
        timeout(Duration::from_secs(5), rooms.get_room(&room.id))
            .await
            .unwrap()
            .unwrap()
            .unwrap()
            .id,
        room.id
    );
    let ev = event();
    pause(&mut conn).await;
    timeout(Duration::from_secs(5), bus.publish(&ev))
        .await
        .unwrap()
        .unwrap();
    let received = timeout(Duration::from_secs(5), receiver.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        serde_json::to_value(received).unwrap(),
        serde_json::to_value(ev).unwrap()
    );
}

#[tokio::test]
#[ignore = "requires disposable REDIS_FAULT_TEST_URL; disconnects normal clients"]
async fn managers_reconnect_without_recreating_the_room_store() {
    let matches = RedisStore::connect(&url()).await.unwrap();
    let rooms = RedisRoomStore::connect(&url()).await.unwrap();
    let publisher = RedisBus::connect(&url()).await.unwrap();
    let mut receiver = publisher.subscribe();
    let room = rooms
        .create_room("reconnect-host", "Host", "reconnect", None)
        .await
        .unwrap();
    let mut conn = control().await;
    let killed: i64 = redis::cmd("CLIENT")
        .arg("KILL")
        .arg("TYPE")
        .arg("normal")
        .arg("SKIPME")
        .arg("yes")
        .query_async(&mut conn)
        .await
        .unwrap();
    assert!(
        killed >= 3,
        "store, room and publisher managers must actually be disconnected"
    );
    // Retry reads only; an interrupted write may already have committed and must not be replayed.
    timeout(Duration::from_secs(15), async {
        loop {
            if matches!(matches.load_match("reconnect-absent").await, Ok(None))
                && let Ok(Some(found)) = rooms.get_room(&room.id).await
            {
                assert_eq!(found.id, room.id);
                break;
            }
            sleep(Duration::from_millis(25)).await;
        }
    })
    .await
    .unwrap();
    // Send each event once: an error can have an unknown delivery outcome.
    let interrupted = event();
    let first_result = publisher.publish(&interrupted).await;
    let next = event();
    timeout(Duration::from_secs(15), publisher.publish(&next))
        .await
        .unwrap()
        .unwrap();
    let interrupted = serde_json::to_value(interrupted).unwrap();
    let next = serde_json::to_value(next).unwrap();
    let mut first_deliveries = 0;
    loop {
        let received = serde_json::to_value(
            timeout(Duration::from_secs(5), receiver.recv())
                .await
                .unwrap()
                .unwrap(),
        )
        .unwrap();
        if received == interrupted {
            first_deliveries += 1;
            assert!(
                first_deliveries <= 1,
                "an interrupted event must not be duplicated"
            );
        } else {
            assert_eq!(
                received, next,
                "the recovered publisher delivers the new event"
            );
            break;
        }
    }
    if first_result.is_ok() {
        assert_eq!(first_deliveries, 1);
    }
    assert!(
        timeout(Duration::from_millis(100), receiver.recv())
            .await
            .is_err()
    );
    assert!(RedisStore::connect("invalid://redis").await.is_err());
    assert!(RedisRoomStore::connect("invalid://redis").await.is_err());
    assert!(RedisBus::connect("invalid://redis").await.is_err());
}

#[tokio::test]
#[ignore = "requires disposable REDIS_FAULT_TEST_URL; disconnects all Pub/Sub clients"]
async fn bus_recovers_a_lost_subscription_without_replaying_notifications() {
    let first = RedisBus::connect(&url()).await.unwrap();
    let second = RedisBus::connect(&url()).await.unwrap();
    let mut a = first.subscribe();
    let mut b = second.subscribe();
    let mut conn = control().await;
    let _: i64 = redis::cmd("PUBLISH")
        .arg("dm:ch:live")
        .arg("malformed-json")
        .query_async(&mut conn)
        .await
        .unwrap();
    let ev = event();
    first.publish(&ev).await.unwrap();
    for receiver in [&mut a, &mut b] {
        let received = timeout(Duration::from_secs(5), receiver.recv())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            serde_json::to_value(received).unwrap(),
            serde_json::to_value(&ev).unwrap()
        );
        assert!(
            timeout(Duration::from_millis(100), receiver.recv())
                .await
                .is_err(),
            "no duplicate or malformed delivery"
        );
    }
    let killed: i64 = redis::cmd("CLIENT")
        .arg("KILL")
        .arg("TYPE")
        .arg("pubsub")
        .arg("SKIPME")
        .arg("yes")
        .query_async(&mut conn)
        .await
        .unwrap();
    assert!(killed >= 2);
    let first_lost = wait_subscription(&first, false, 1).await;
    let second_lost = wait_subscription(&second, false, 1).await;
    first.publish(&event()).await.unwrap();
    assert!(timeout(Duration::from_millis(100), a.recv()).await.is_err());
    assert!(timeout(Duration::from_millis(100), b.recv()).await.is_err());
    wait_subscription(&first, true, 1).await;
    wait_subscription(&second, true, 1).await;
    let next = event();
    first.publish(&next).await.unwrap();
    for receiver in [&mut a, &mut b] {
        let received = timeout(Duration::from_secs(5), receiver.recv())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            serde_json::to_value(received).unwrap(),
            serde_json::to_value(&next).unwrap()
        );
        assert!(
            timeout(Duration::from_millis(100), receiver.recv())
                .await
                .is_err()
        );
    }
    let _: i64 = redis::cmd("CLIENT")
        .arg("KILL")
        .arg("TYPE")
        .arg("pubsub")
        .arg("SKIPME")
        .arg("yes")
        .query_async(&mut conn)
        .await
        .unwrap();
    wait_subscription(&first, false, first_lost.generation).await;
    wait_subscription(&second, false, second_lost.generation).await;
    wait_subscription(&first, true, first_lost.generation).await;
    wait_subscription(&second, true, second_lost.generation).await;
}

async fn wait_subscription(
    bus: &RedisBus,
    connected: bool,
    after: u64,
) -> live_match::SubscriptionState {
    let mut subscription = bus.subscription();
    *timeout(
        Duration::from_secs(20),
        subscription.wait_for(|state| state.connected == connected && state.generation > after),
    )
    .await
    .unwrap()
    .unwrap()
}

#[tokio::test]
#[ignore = "requires disposable REDIS_FAULT_TEST_URL; denies subscription commands"]
async fn subscription_retries_after_the_server_rejects_resubscription() {
    let bus = RedisBus::connect(&url()).await.unwrap();
    let mut receiver = bus.subscribe();
    let mut conn = control().await;
    let _: () = redis::cmd("ACL")
        .arg("SETUSER")
        .arg("default")
        .arg("-subscribe")
        .query_async(&mut conn)
        .await
        .unwrap();
    let _: i64 = redis::cmd("CLIENT")
        .arg("KILL")
        .arg("TYPE")
        .arg("pubsub")
        .arg("SKIPME")
        .arg("yes")
        .query_async(&mut conn)
        .await
        .unwrap();
    wait_subscription(&bus, false, 1).await;
    sleep(Duration::from_millis(1500)).await;
    assert!(!bus.subscription().borrow().connected);
    bus.publish(&event()).await.unwrap();
    assert!(
        timeout(Duration::from_millis(100), receiver.recv())
            .await
            .is_err()
    );
    let _: () = redis::cmd("ACL")
        .arg("SETUSER")
        .arg("default")
        .arg("+subscribe")
        .query_async(&mut conn)
        .await
        .unwrap();
    wait_subscription(&bus, true, 1).await;
    let next = event();
    bus.publish(&next).await.unwrap();
    let received = timeout(Duration::from_secs(5), receiver.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        serde_json::to_value(received).unwrap(),
        serde_json::to_value(next).unwrap()
    );
}

#[tokio::test]
#[ignore = "requires disposable REDIS_FAULT_TEST_URL; pauses the entire server"]
async fn a_stalled_live_subscription_is_unhealthy_before_the_tcp_stream_ends() {
    let bus = RedisBus::connect(&url()).await.unwrap();
    let mut conn = control().await;
    let _: () = redis::cmd("CLIENT")
        .arg("PAUSE")
        .arg(12000)
        .arg("ALL")
        .query_async(&mut conn)
        .await
        .unwrap();
    wait_subscription(&bus, false, 1).await;
    wait_subscription(&bus, true, 1).await;
}

#[tokio::test]
#[ignore = "requires disposable REDIS_FAULT_TEST_URL; observes subscription clients"]
async fn dropping_a_bus_stops_its_subscription_supervisor() {
    let mut conn = control().await;
    let before: String = redis::cmd("CLIENT")
        .arg("LIST")
        .arg("TYPE")
        .arg("pubsub")
        .query_async(&mut conn)
        .await
        .unwrap();
    let bus = RedisBus::connect(&url()).await.unwrap();
    let during: String = redis::cmd("CLIENT")
        .arg("LIST")
        .arg("TYPE")
        .arg("pubsub")
        .query_async(&mut conn)
        .await
        .unwrap();
    assert_eq!(during.lines().count(), before.lines().count() + 1);
    drop(bus);
    timeout(Duration::from_secs(5), async {
        loop {
            let after: String = redis::cmd("CLIENT")
                .arg("LIST")
                .arg("TYPE")
                .arg("pubsub")
                .query_async(&mut conn)
                .await
                .unwrap();
            if after.lines().count() == before.lines().count() {
                break;
            }
            sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap();
}

#[tokio::test]
#[ignore = "requires disposable REDIS_FAULT_TEST_URL; denies heartbeat commands"]
async fn a_rejected_heartbeat_is_not_a_successful_health_check() {
    let bus = RedisBus::connect(&url()).await.unwrap();
    let mut conn = control().await;
    let _: () = redis::cmd("ACL")
        .arg("SETUSER")
        .arg("default")
        .arg("-ping")
        .query_async(&mut conn)
        .await
        .unwrap();
    wait_subscription(&bus, false, 1).await;
    let _: () = redis::cmd("ACL")
        .arg("SETUSER")
        .arg("default")
        .arg("+ping")
        .query_async(&mut conn)
        .await
        .unwrap();
    wait_subscription(&bus, true, 1).await;
}
