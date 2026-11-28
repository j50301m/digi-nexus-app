//! Redis integration tests for [`RedisRoomStore`] — the Lua-scripted room state
//! machine that the in-memory unit tests can't cover. `#[ignore]` by default; run with:
//!   docker compose up -d redis
//!   cargo test -p live-match --test redis_room -- --ignored

use live_match::{RedisRoomStore, RoomPhase, RoomStore, StoreError};

fn redis_url() -> String {
    std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6381".into())
}

async fn store() -> RedisRoomStore {
    RedisRoomStore::connect(&redis_url())
        .await
        .expect("connect")
}

fn tok(prefix: &str) -> String {
    format!("{prefix}-{}", uuid_like())
}

#[tokio::test]
#[ignore = "needs a running Redis"]
async fn binding_versions_and_retired_presence_survive_new_connections() {
    let first = store().await;
    let second = store().await;
    let member = tok("binding");
    let old = first
        .create_room(&member, "Member", "old", None)
        .await
        .unwrap();
    let new = second
        .create_room(&member, "Member", "new", None)
        .await
        .unwrap();
    let old_version = old.binding_version(&member).unwrap();
    let new_version = new.binding_version(&member).unwrap();
    assert!(new_version > old_version);
    second
        .bind_presence(&member, &new.id, new_version)
        .await
        .unwrap();
    first
        .bind_presence(&member, &old.id, old_version)
        .await
        .unwrap();
    first.clear_presence(&member, &old.id).await.unwrap();
    assert_eq!(
        first.lookup_presence(&member).await.unwrap(),
        Some(new.id.clone())
    );
    second.clear_presence(&member, &new.id).await.unwrap();
    assert_eq!(
        first.presence_binding(&member).await.unwrap().version,
        new_version
    );
    first
        .bind_presence(&member, &old.id, old_version)
        .await
        .unwrap();
    second
        .bind_presence(&member, &new.id, new_version)
        .await
        .unwrap();
    assert!(first.lookup_presence(&member).await.unwrap().is_none());
    let guest = tok("guest");
    let joined = first
        .join_room(&old.id, &guest, "Guest", None)
        .await
        .unwrap()
        .unwrap();
    assert!(joined.binding_version(&guest).unwrap() > new_version);
    assert!(joined.revision > old.revision);
    let closed = second.close_room(&old.id).await.unwrap().unwrap();
    assert!(closed.revision > joined.revision);
    assert_eq!(
        closed.view_for(&member).unwrap().binding_version,
        old_version.to_string()
    );
    assert_eq!(
        closed.view_for(&member).unwrap().revision,
        closed.revision.to_string()
    );
    first.close_room(&new.id).await.unwrap();
}
fn uuid_like() -> u128 {
    // Unique-enough per test run without pulling rand into dev-deps.
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

#[tokio::test]
#[ignore = "needs a running Redis"]
async fn concurrent_ready_claims_begin_once() {
    let first = store().await;
    let second = store().await;
    let host = tok("race-host");
    let room = first
        .create_room(&host, "Host", "Ready race", None)
        .await
        .unwrap();
    second
        .join_room(&room.id, &tok("race-guest"), "Guest", None)
        .await
        .unwrap()
        .unwrap();
    first
        .set_deck(&room.id, 0, Some("DECK0".into()))
        .await
        .unwrap();
    second
        .set_deck(&room.id, 1, Some("DECK1".into()))
        .await
        .unwrap();
    let (a, b) = tokio::join!(
        first.set_ready(&room.id, 0, true),
        second.set_ready(&room.id, 1, true)
    );
    let begin_a = a.unwrap().unwrap().begin;
    let begin_b = b.unwrap().unwrap().begin;
    assert_ne!(
        begin_a, begin_b,
        "one Lua transition owns starting the game"
    );
    assert_eq!(
        first.get_room(&room.id).await.unwrap().unwrap().phase,
        RoomPhase::Starting
    );
    first.reopen_selecting(&room.id).await.unwrap();
    first.close_room(&room.id).await.unwrap();
}

#[tokio::test]
#[ignore = "needs a running Redis (docker compose up -d redis)"]
async fn join_is_atomic_and_guards_host_and_third() {
    let s = store().await;
    let (host, guest, third) = (tok("h"), tok("g"), tok("t"));
    let room = s
        .create_room(&host, "Host", "lua", None)
        .await
        .expect("create");

    // The host can't join its own room.
    assert!(matches!(
        s.join_room(&room.id, &host, "Guest", None).await,
        Err(StoreError::Conflict { .. })
    ));
    // First guest claims the seat; the room moves to Selecting and leaves the open index.
    let joined = s
        .join_room(&room.id, &guest, "Guest", None)
        .await
        .expect("join")
        .unwrap();
    assert_eq!(joined.phase, RoomPhase::Selecting);
    // A huge limit: the assertion must see the WHOLE open list — a page-1-only check
    // passes vacuously when a shared dev Redis already holds >50 older rooms.
    let (open, _) = s.list_open_page(None, 0, 100_000).await.expect("list");
    assert!(open.iter().all(|r| r.id != room.id));
    // A third joiner is rejected.
    assert!(matches!(
        s.join_room(&room.id, &third, "Guest", None).await,
        Err(StoreError::Conflict { .. })
    ));
    // A missing room reads as None.
    assert!(
        s.join_room("no-such-room", &guest, "Guest", None)
            .await
            .expect("ok")
            .is_none()
    );
}

#[tokio::test]
#[ignore = "needs a running Redis (docker compose up -d redis)"]
async fn ready_fires_begin_exactly_once_and_deck_change_rearms() {
    let s = store().await;
    let (host, guest) = (tok("h"), tok("g"));
    let room = s
        .create_room(&host, "Host", "lua", None)
        .await
        .expect("create");
    s.join_room(&room.id, &guest, "Guest", None)
        .await
        .expect("join")
        .unwrap();

    // Ready without a deck is rejected (the 'nodeck' guard).
    assert!(matches!(
        s.set_ready(&room.id, 0, true).await,
        Err(StoreError::Conflict { .. })
    ));

    s.set_deck(&room.id, 0, Some("DECK0".into()))
        .await
        .expect("d0");
    s.set_deck(&room.id, 1, Some("DECK1".into()))
        .await
        .expect("d1");
    let first = s.set_ready(&room.id, 0, true).await.expect("r0").unwrap();
    assert!(!first.begin, "one ready is not enough");

    // Changing the deck re-arms that seat's ready flag.
    s.set_deck(&room.id, 0, Some("DECK0b".into()))
        .await
        .expect("re-pick");
    let r = s.get_room(&room.id).await.expect("get").unwrap();
    assert!(!r.seats[0].as_ref().unwrap().ready, "re-pick cleared ready");

    // Re-ready seat 0, then seat 1's ready fires begin EXACTLY once.
    let again = s.set_ready(&room.id, 0, true).await.expect("r0b").unwrap();
    assert!(!again.begin);
    let fire = s.set_ready(&room.id, 1, true).await.expect("r1").unwrap();
    assert!(fire.begin, "the second ready performs Selecting→Starting");
    assert_eq!(fire.room.phase, RoomPhase::Starting);
    // Any further ready toggle hits the 'locked' guard — begin can never fire twice.
    assert!(matches!(
        s.set_ready(&room.id, 0, true).await,
        Err(StoreError::Conflict { .. })
    ));
}

#[tokio::test]
#[ignore = "needs a running Redis (docker compose up -d redis)"]
async fn close_is_pregame_only_and_reopen_recovers_starting() {
    let s = store().await;
    let (host, guest) = (tok("h"), tok("g"));

    // Pre-game close works (and is reported).
    let waiting = s
        .create_room(&host, "Host", "lua", None)
        .await
        .expect("create");
    let closed = s.close_room(&waiting.id).await.expect("close").unwrap();
    assert_eq!(closed.phase, RoomPhase::Closed);

    // Drive a second room to Starting → close must be a guarded no-op; reopen recovers it.
    let room = s
        .create_room(&host, "Host", "lua", None)
        .await
        .expect("create2");
    s.join_room(&room.id, &guest, "Guest", None)
        .await
        .expect("join")
        .unwrap();
    s.set_deck(&room.id, 0, Some("D0".into()))
        .await
        .expect("d0");
    s.set_deck(&room.id, 1, Some("D1".into()))
        .await
        .expect("d1");
    s.set_ready(&room.id, 0, true).await.expect("r0");
    let fire = s.set_ready(&room.id, 1, true).await.expect("r1").unwrap();
    assert!(fire.begin);

    assert!(
        s.close_room(&room.id).await.expect("guarded").is_none(),
        "a Starting/InGame room cannot be closed by a leave"
    );
    let r = s.get_room(&room.id).await.expect("get").unwrap();
    assert_eq!(
        r.phase,
        RoomPhase::Starting,
        "phase untouched by the guarded close"
    );

    // Failed-begin recovery: Starting → Selecting with ready flags cleared.
    let reopened = s.reopen_selecting(&room.id).await.expect("reopen").unwrap();
    assert_eq!(reopened.phase, RoomPhase::Selecting);
    assert!(reopened.seats.iter().flatten().all(|seat| !seat.ready));

    // InGame is also protected from close (and from reopen).
    s.set_ready(&room.id, 0, true).await.expect("r0b");
    let fire = s.set_ready(&room.id, 1, true).await.expect("r1b").unwrap();
    assert!(fire.begin);
    s.mark_in_game(&room.id, "m-test").await.expect("in_game");
    assert!(s.close_room(&room.id).await.expect("ok").is_none());
    assert!(s.reopen_selecting(&room.id).await.expect("ok").is_none());
    let r = s.get_room(&room.id).await.expect("get").unwrap();
    assert_eq!(r.phase, RoomPhase::InGame);
    assert_eq!(r.match_id.as_deref(), Some("m-test"));
}

#[tokio::test]
#[ignore = "needs a running Redis (docker compose up -d redis)"]
async fn presence_and_disconnect_forfeit_luas() {
    let s = store().await;
    let (host, guest) = (tok("h"), tok("g"));

    // Presence round-trip.
    s.bind_presence(&host, "room-x", 1).await.expect("bind");
    assert_eq!(
        s.lookup_presence(&host).await.expect("lookup").as_deref(),
        Some("room-x")
    );
    s.clear_presence(&host, "room-x").await.expect("clear");
    assert!(s.lookup_presence(&host).await.expect("lookup2").is_none());

    // Drive a room to InGame.
    let room = s
        .create_room(&host, "Host", "lua", None)
        .await
        .expect("create");
    s.join_room(&room.id, &guest, "Guest", None)
        .await
        .expect("join")
        .unwrap();
    s.set_deck(&room.id, 0, Some("D0".into()))
        .await
        .expect("d0");
    s.set_deck(&room.id, 1, Some("D1".into()))
        .await
        .expect("d1");
    s.set_ready(&room.id, 0, true).await.expect("r0");
    s.set_ready(&room.id, 1, true).await.expect("r1");
    let scenario = serde_json::from_value(serde_json::json!({"players":[{},{}]})).unwrap();
    let record = live_match::scenario_record(&engine_core::card_registry(), &scenario).unwrap();
    let matches = live_match::RedisStore::connect(&redis_url()).await.unwrap();
    let (mid, _) = live_match::MatchStore::new_match(&matches, record)
        .await
        .unwrap();
    s.mark_in_game(&room.id, &mid).await.expect("in_game");

    // Pre-game-only guard: marking is in_game-only (a fresh waiting room refuses).
    let other = s
        .create_room(&tok("h2"), "Host", "w", None)
        .await
        .expect("waiting room");
    assert!(
        s.mark_disconnected(&other.id, 0, 1)
            .await
            .expect("ok")
            .is_none()
    );

    // Mark seat 1 offline with an already-due deadline → the claim forfeits exactly once.
    let marked = s
        .mark_disconnected(&room.id, 1, 1_000)
        .await
        .expect("mark")
        .unwrap();
    assert_eq!(marked.dc_deadlines[1], Some(1_000));
    let claimed = s.claim_due_forfeits(2_000).await.expect("claim");
    assert!(
        claimed.iter().any(|(r, w)| r.id == room.id && *w == 0),
        "host (seat 0) wins the forfeit"
    );
    let again = s.claim_due_forfeits(3_000).await.expect("claim2");
    assert!(
        again.iter().all(|(r, _)| r.id != room.id),
        "claimed exactly once"
    );
    let r = s.get_room(&room.id).await.expect("get").unwrap();
    assert_eq!(r.phase, RoomPhase::Finished);

    // clear_disconnected cancels a pending deadline (fresh room, not yet due).
    let room2 = s
        .create_room(&tok("h3"), "Host", "lua2", None)
        .await
        .expect("create3");
    s.join_room(&room2.id, &tok("g3"), "Guest", None)
        .await
        .expect("join")
        .unwrap();
    s.set_deck(&room2.id, 0, Some("D0".into()))
        .await
        .expect("d0");
    s.set_deck(&room2.id, 1, Some("D1".into()))
        .await
        .expect("d1");
    s.set_ready(&room2.id, 0, true).await.expect("r0");
    s.set_ready(&room2.id, 1, true).await.expect("r1");
    s.mark_in_game(&room2.id, "m-y").await.expect("in_game");
    s.mark_disconnected(&room2.id, 0, u64::MAX)
        .await
        .expect("mark")
        .unwrap();
    let cleared = s
        .clear_disconnected(&room2.id, 0)
        .await
        .expect("clear")
        .unwrap();
    assert!(cleared.dc_deadlines[0].is_none());
    // Clearing again is a no-op (nothing was set).
    assert!(
        s.clear_disconnected(&room2.id, 0)
            .await
            .expect("ok")
            .is_none()
    );
}

/// Pagination + search on the Redis store, and the name-index lifecycle.
#[tokio::test]
#[ignore = "needs a running Redis (docker compose up -d redis)"]
async fn list_open_page_paginates_and_searches() {
    let s = store().await;
    let tag = format!("{:x}", uuid_like());
    // 45 rooms: "alpha-<tag>-NN" hosted by HostA, except every 9th named "beta-<tag>-NN".
    let mut ids = Vec::new();
    for i in 0..45 {
        let name = if i % 9 == 0 {
            format!("beta-{tag}-{i:02}")
        } else {
            format!("alpha-{tag}-{i:02}")
        };
        let host = format!("host-{tag}-{i}");
        let display = format!("Captain-{tag}-{i:02}");
        let room = s
            .create_room(&host, &display, &name, None)
            .await
            .expect("create");
        ids.push(room.id);
    }
    // Page through with a tag filter so parallel/leftover rooms can't interfere.
    let (p1, total) = s.list_open_page(Some(&tag), 0, 20).await.expect("p1");
    assert_eq!(total, 45);
    assert_eq!(p1.len(), 20);
    let (p3, _) = s.list_open_page(Some(&tag), 40, 20).await.expect("p3");
    assert_eq!(p3.len(), 5, "last partial page");
    // Oldest first: page 1 starts at the first created room.
    assert_eq!(p1.first().map(|r| r.id.clone()), ids.first().cloned());
    // Search hits name AND host, case-insensitively.
    let (beta, beta_total) = s
        .list_open_page(Some(&format!("BETA-{tag}")), 0, 50)
        .await
        .expect("beta");
    assert_eq!(beta_total, 5);
    assert!(beta.iter().all(|r| r.name.starts_with("beta-")));
    let (by_host, _) = s
        .list_open_page(Some(&format!("captain-{tag}-44")), 0, 50)
        .await
        .expect("host");
    assert_eq!(by_host.len(), 1, "host display-name search");
    // Joining a room drops it from BOTH indexes: the list and the search.
    let victim = ids[0].clone();
    s.join_room(&victim, "guest-x", "GuestX", None)
        .await
        .expect("join")
        .expect("joined");
    let (after, after_total) = s.list_open_page(Some(&tag), 0, 50).await.expect("after");
    assert_eq!(after_total, 44);
    assert!(after.iter().all(|r| r.id != victim));
    // Cleanup: close every room this test created.
    for id in ids {
        let _ = s.close_room(&id).await;
    }
}

/// The Redis JOIN_LUA password gate + has_password projection.
#[tokio::test]
#[ignore = "needs a running Redis (docker compose up -d redis)"]
async fn locked_room_password_gate() {
    let s = store().await;
    let host = tok("pw-host");
    // Passwords are stored and compared as plaintext at store level.
    let room = s
        .create_room(&host, "Host", "locked", Some("HASH"))
        .await
        .expect("create");
    let (page, _) = s.list_open_page(Some("locked"), 0, 50).await.expect("list");
    assert!(
        page.iter()
            .find(|r| r.id == room.id)
            .expect("listed")
            .summary()
            .has_password
    );
    // Wrong / missing hash refused; room stays joinable afterwards.
    assert!(matches!(
        s.join_room(&room.id, &tok("g1"), "G", Some("WRONG")).await,
        Err(StoreError::PasswordMismatch)
    ));
    assert!(matches!(
        s.join_room(&room.id, &tok("g2"), "G", None).await,
        Err(StoreError::PasswordMismatch)
    ));
    let joined = s
        .join_room(&room.id, &tok("g3"), "G", Some("HASH"))
        .await
        .expect("join")
        .expect("seated");
    assert_eq!(joined.phase, RoomPhase::Selecting);
    let _ = s.close_room(&room.id).await;
}

/// SET_PASSWORD_LUA — host-only + pre-game guards, set/change/clear round-trip.
#[tokio::test]
#[ignore = "needs a running Redis (docker compose up -d redis)"]
async fn set_room_password_lua_guards() {
    let s = store().await;
    let host = tok("spw-host");
    let room = s
        .create_room(&host, "Host", "spw", Some("Abc123"))
        .await
        .expect("create");
    // A non-host caller is refused atomically.
    assert!(matches!(
        s.set_room_password(&room.id, &tok("intruder"), Some("Hij4ck"))
            .await,
        Err(StoreError::Conflict { .. })
    ));
    // Host changes it: the old password stops gating, the new one admits.
    s.set_room_password(&room.id, &host, Some("Xyz789"))
        .await
        .expect("set")
        .expect("room");
    assert!(matches!(
        s.join_room(&room.id, &tok("g1"), "G", Some("Abc123")).await,
        Err(StoreError::PasswordMismatch)
    ));
    // Host clears it → the room reads public and joins openly.
    s.set_room_password(&room.id, &host, None)
        .await
        .expect("clear")
        .expect("room");
    let reread = s.get_room(&room.id).await.expect("get").expect("room");
    assert!(!reread.summary().has_password);
    let joined = s
        .join_room(&room.id, &tok("g2"), "G", None)
        .await
        .expect("join")
        .expect("seated");
    assert_eq!(joined.phase, RoomPhase::Selecting);
    // `selecting` still allows a change (pre-game); after close it is refused.
    s.set_room_password(&room.id, &host, Some("Late001"))
        .await
        .expect("late-lock")
        .expect("room");
    let _ = s.close_room(&room.id).await;
    assert!(matches!(
        s.set_room_password(&room.id, &host, Some("Nope123")).await,
        Err(StoreError::Conflict { .. })
    ));
}
