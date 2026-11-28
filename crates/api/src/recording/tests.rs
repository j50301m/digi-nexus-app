use super::*;
use live_match::{
    EngineInput, FrameProjection, MatchOrigin, MatchRecord, MatchStore, RedisStore, StepOp,
    WriteFence, advance_record, record_opening, run_step_with,
};
use sea_orm::{ConnectionTrait, Database, DatabaseBackend, Statement};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

async fn fixture() -> (PgArchive, String, redis::aio::ConnectionManager) {
    let project = std::env::var("TEST_REPLAY_PROJECT").expect("isolated fixture required");
    let url = std::env::var("TEST_REPLAY_DATABASE_URL").expect("isolated database required");
    let redis = std::env::var("TEST_REPLAY_REDIS_URL").expect("isolated Redis required");
    let db = Database::connect(url).await.unwrap();
    let owner = db
        .query_one_raw(Statement::from_string(
            DatabaseBackend::Postgres,
            "SELECT project FROM replay_test_fixture_owner WHERE id=1",
        ))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(owner.try_get::<String>("", "project").unwrap(), project);
    let client = redis::Client::open(redis.clone()).unwrap();
    let mut conn = redis::aio::ConnectionManager::new(client).await.unwrap();
    let owner: String = redis::cmd("GET")
        .arg("diginexus:load-fixture-owner")
        .query_async(&mut conn)
        .await
        .unwrap();
    assert_eq!(owner, project);
    let _: () = redis::cmd("SET")
        .arg("dm:recording:retired-through")
        .arg(0)
        .arg("NX")
        .query_async(&mut conn)
        .await
        .unwrap();
    let _: () = redis::cmd("SET")
        .arg("dm:recording:mode")
        .arg("recorded")
        .query_async(&mut conn)
        .await
        .unwrap();
    (
        PgArchive {
            uow: UnitOfWork::new(db),
        },
        redis,
        conn,
    )
}

async fn member(archive: &PgArchive, name: &str) -> Uuid {
    let id = Uuid::new_v4();
    archive.uow.db().execute_raw(Statement::from_sql_and_values(DatabaseBackend::Postgres,
        "INSERT INTO users (id,email,password_hash,display_name,email_verified,created_at,updated_at) VALUES ($1,$2,'test-only-no-login',$3,true,CURRENT_TIMESTAMP,CURRENT_TIMESTAMP)",
        vec![id.into(),format!("{id}@example.test").into(),name.into()])).await.unwrap();
    id
}

async fn captured(archive: &PgArchive) -> (MatchRecord, engine_core::Registry) {
    let id = member(archive, "Recording player").await;
    let deck = deck_codec::Deck {
        name: "Captured game".into(),
        language: "en".into(),
        icon: None,
        digi_eggs: Vec::new(),
        sideboard: Vec::new(),
        deck: vec![deck_codec::Card {
            number: "ST1-03".into(),
            count: 50,
            parallel_id: 0,
        }],
    };
    let code = deck_codec::encode(&deck).unwrap();
    let registry = engine_core::card_registry();
    let (cont, mut projection) = run_step_with(
        &registry,
        EngineInput::Begin {
            d0: live_match::to_engine_deck(&deck),
            d1: live_match::to_engine_deck(&deck),
            first: 0,
            seed: 123,
        },
        FrameProjection::Recorded,
    )
    .unwrap();
    let origin = MatchOrigin {
        deck_a: code.clone(),
        deck_b: code,
        first: 0,
        seed: 123,
        bot: None,
        manual_breeding_skip: false,
        playground: false,
        owner: Some(id.to_string()),
    };
    let recording = live_match::Recording::new(std::array::from_fn(|_| live_match::SeatIdentity {
        token: id.to_string(),
        display_name: "Recording player".into(),
    }));
    let mut record =
        record_opening(&registry, cont, &mut projection, origin, Some(recording)).unwrap();
    for _ in 0..2 {
        record = advance_record(
            &registry,
            record,
            StepOp::Resume(engine_core::Answer::Bool(false)),
        )
        .unwrap()
        .0;
    }
    assert!(record.next_seq > 0);
    (record, registry)
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn recording_store_persists_actual_frames_without_exposing_or_reexecuting_them() {
    let (archive, url, mut redis) = fixture().await;
    let (record, registry) = captured(&archive).await;
    let recording_id = record.recording.as_ref().unwrap().id;
    let store = RedisStore::connect(&url)
        .await
        .unwrap()
        .with_recordings(Arc::new(archive));
    let (id, version) = store.new_match(record).await.unwrap();
    let (record, loaded) = store.load_match(&id).await.unwrap().unwrap();
    assert_eq!(version, loaded);
    let (mut record, _) =
        advance_record(&registry, record, StepOp::Act(engine_core::Action::Pass)).unwrap();
    let mut reference = record.clone();
    reference.recording = None;
    let result = engine_core::GameResult::Win { player: 0 };
    let mut expected = live_match::materialize_replay(&registry, &reference, Some(result)).unwrap();
    record.cont.committed.result = Some(result);
    drop(registry);
    let next = store.store_match(&id, record, version).await.unwrap();
    let (_record, loaded) = store.load_match(&id).await.unwrap().unwrap();
    assert_eq!(next, loaded);
    let db = fixture().await.0;
    let header = repo::recording::get(db.uow.db(), recording_id)
        .await
        .unwrap()
        .unwrap();
    expected.origin = serde_json::from_value(header.origin.clone()).unwrap();
    assert_eq!(header.state, "pending");
    assert_eq!(header.version, next as i64);
    assert!(
        db.uow
            .replay_repo()
            .get(recording_id)
            .await
            .unwrap()
            .is_none()
    );
    let captured = repo::recording::captured_terminal(db.uow.db(), recording_id)
        .await
        .unwrap();
    let frozen = assemble_captured(captured).unwrap();
    assert_eq!(frozen.data, serde_json::to_value(&expected).unwrap());
    let duplicate = assemble_captured(
        repo::recording::captured_terminal(db.uow.db(), recording_id)
            .await
            .unwrap(),
    )
    .unwrap();
    let (first, second) = tokio::join!(
        repo::recording::publish(
            db.uow.db(),
            recording_id,
            header.head,
            header.version,
            frozen
        ),
        repo::recording::publish(
            db.uow.db(),
            recording_id,
            header.head,
            header.version,
            duplicate
        )
    );
    assert_eq!(first.unwrap(), recording_id);
    assert_eq!(second.unwrap(), recording_id);
    let ready = db
        .uow
        .replay_repo()
        .get(recording_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(Some(ready.created_at), header.finished_at);
    let mut expected = serde_json::to_value(expected).unwrap();
    repo::erasure::clear_origin_owner(&mut expected);
    assert_eq!(ready.data, expected);
    assert_eq!(
        repo::recording::get(db.uow.db(), recording_id)
            .await
            .unwrap()
            .unwrap()
            .state,
        "ready"
    );
    let raw: String = redis::cmd("GET")
        .arg(format!("dm:match:{id}"))
        .query_async(&mut redis)
        .await
        .unwrap();
    let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert!(value["recording"].get("pending").is_none());
    assert!(value["recording"].get("seats").is_none());
    let receipt: Option<String> = redis::cmd("GET")
        .arg(format!("dm:replay:receipt:{id}"))
        .query_async(&mut redis)
        .await
        .unwrap();
    assert!(receipt.is_none());
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn publication_rechecks_erasure_after_assembly_for_private_and_shared_games() {
    for shared in [false, true] {
        let (archive, url, _) = fixture().await;
        let (mut record, registry) = captured(&archive).await;
        drop(registry);
        let erased = Uuid::parse_str(record.origin.owner.as_deref().unwrap()).unwrap();
        let retained = if shared {
            Some(member(&archive, "Retained player").await)
        } else {
            None
        };
        if let Some(retained) = retained {
            record.origin.owner = None;
            record.recording.as_mut().unwrap().seats = Some([
                live_match::SeatIdentity {
                    token: erased.to_string(),
                    display_name: "Original private name".into(),
                },
                live_match::SeatIdentity {
                    token: retained.to_string(),
                    display_name: "Retained player".into(),
                },
            ]);
        }
        let recording_id = record.recording.as_ref().unwrap().id;
        record.cont.committed.result = Some(engine_core::GameResult::Win { player: 0 });
        let archive = Arc::new(archive);
        let store = RedisStore::connect(&url)
            .await
            .unwrap()
            .with_recordings(archive.clone());
        store.new_match(record).await.unwrap();
        let captured = repo::recording::captured_terminal(archive.uow.db(), recording_id)
            .await
            .unwrap();
        let head = captured.recording.head;
        let version = captured.recording.version;
        let frozen = assemble_captured(captured).unwrap();
        store.erase_owner(&erased.to_string()).await.unwrap();
        let tx = archive.uow.begin().await.unwrap();
        repo::erasure::lock(tx.txn()).await.unwrap();
        repo::erasure::erase_user(tx.txn(), erased).await.unwrap();
        tx.commit().await.unwrap();
        let published =
            repo::recording::publish(archive.uow.db(), recording_id, head, version, frozen).await;
        if let Some(retained) = retained {
            assert_eq!(published.unwrap(), recording_id);
            let row = archive
                .uow
                .replay_repo()
                .get(recording_id)
                .await
                .unwrap()
                .unwrap();
            assert!(row.player0_deleted);
            assert!(row.player0_user_id.is_none());
            assert!(row.player0_name.is_empty());
            assert_eq!(row.player1_user_id, Some(retained));
            let deck = deck_codec::decode(row.data["origin"]["deck_a"].as_str().unwrap()).unwrap();
            assert!(deck.name.is_empty());
        } else {
            assert!(matches!(published, Err(repo::RepoError::NotFound)));
            assert!(
                archive
                    .uow
                    .replay_repo()
                    .get(recording_id)
                    .await
                    .unwrap()
                    .is_none()
            );
        }
    }
}

fn application_config() -> config::AppConfig {
    let mut cfg = config::AppConfig::init();
    cfg.app_env = "development".into();
    cfg.database_url = std::env::var("TEST_REPLAY_DATABASE_URL").unwrap();
    cfg.redis_url = std::env::var("TEST_REPLAY_REDIS_URL").unwrap();
    cfg.meili_url = "http://127.0.0.1:9".into();
    cfg.smtp_url.clear();
    cfg.otel_endpoint.clear();
    cfg.turnstile_site_key.clear();
    cfg.turnstile_secret_key.clear();
    cfg.jwt_secret = "recording-fixture-only-secret-not-for-production".into();
    cfg.erasure_journal_dir = crate::state::test_erasure_journal();
    cfg.erasure_journal_durability = config::JournalDurability::Filesystem;
    cfg.storage_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.scratch/replay_recording_test/storage/files")
        .to_string_lossy()
        .into_owned();
    cfg
}

async fn application_state() -> crate::state::AppState {
    let _ = fixture().await;
    crate::state::AppState::from_config(&application_config())
        .await
        .unwrap()
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and durable Redis plus Node >=22"]
async fn service_restart_recovers_exact_board_and_interrupts_unverified_matches() {
    use live_match::{RedisRoomStore, RoomPhase, RoomStore};
    use std::io::Write;
    use std::process::{Command, Stdio};

    let (archive, url, mut redis) = fixture().await;
    let cfg = application_config();
    let old = crate::state::AppState::from_config(&cfg).await.unwrap();
    let rooms = RedisRoomStore::connect(&url).await.unwrap();
    let seats = [
        member(&archive, "Recovery host").await,
        member(&archive, "Recovery guest").await,
    ];
    let room = old
        .live
        .create_room(&seats[0].to_string(), "Host", "Recovery", None)
        .await
        .unwrap();
    old.live
        .join_room(&seats[1].to_string(), "Guest", &room.id, None)
        .await
        .unwrap();
    for seat in 0..2 {
        rooms
            .set_deck(&room.id, seat, Some("fixture".into()))
            .await
            .unwrap();
        rooms.set_ready(&room.id, seat, true).await.unwrap();
    }
    let (mut record, _) = captured(&archive).await;
    record.origin.owner = None;
    let cursor = record.recording.as_mut().unwrap();
    cursor.room_id = Some(room.id.clone());
    cursor.seats = Some(seats.map(|user| live_match::SeatIdentity {
        token: user.to_string(),
        display_name: "Player".into(),
    }));
    let (id, version) = old.match_store.new_match(record).await.unwrap();
    rooms.mark_in_game(&room.id, &id).await.unwrap();
    let before = old.match_store.load_match(&id).await.unwrap().unwrap().0;
    let stable_room = rooms.get_room(&room.id).await.unwrap().unwrap();
    let _: () = redis::cmd("SET")
        .arg("dm:forfeit:deadlines")
        .arg("damaged index")
        .query_async(&mut redis)
        .await
        .unwrap();
    assert!(
        rooms
            .stage_service_recovery(&stable_room, RoomPhase::Recovering)
            .await
            .is_err()
    );
    assert_eq!(
        rooms.get_room(&room.id).await.unwrap().unwrap().phase,
        RoomPhase::InGame
    );
    let _: i64 = redis::cmd("DEL")
        .arg("dm:forfeit:deadlines")
        .query_async(&mut redis)
        .await
        .unwrap();

    let (missing, _) = captured(&archive).await;
    let (missing_id, _) = old.match_store.new_match(missing).await.unwrap();
    let _: i64 = redis::cmd("DEL")
        .arg(format!("dm:match:{missing_id}:ver"))
        .query_async(&mut redis)
        .await
        .unwrap();
    let (corrupt, _) = captured(&archive).await;
    let (corrupt_id, _) = old.match_store.new_match(corrupt).await.unwrap();
    let (mut changed, _) = old
        .match_store
        .load_match(&corrupt_id)
        .await
        .unwrap()
        .unwrap();
    changed.cont.committed.memory += 1;
    let _: () = redis::cmd("SET")
        .arg(format!("dm:match:{corrupt_id}"))
        .arg(serde_json::to_string(&changed).unwrap())
        .query_async(&mut redis)
        .await
        .unwrap();
    let (wrong_type, _) = captured(&archive).await;
    let (wrong_type_id, _) = old.match_store.new_match(wrong_type).await.unwrap();
    let _: u64 = redis::cmd("HSET")
        .arg(format!("dm:replay:receipt:{wrong_type_id}"))
        .arg("invalid")
        .arg("receipt")
        .query_async(&mut redis)
        .await
        .unwrap();
    let (opening, _) = captured(&archive).await;
    let (opening_id, _) = old.match_store.new_match(opening).await.unwrap();
    let row = repo::recording::by_match(archive.uow.db(), &opening_id)
        .await
        .unwrap()
        .unwrap();
    let commit = repo::recording::get_commit(archive.uow.db(), row.head.unwrap())
        .await
        .unwrap()
        .unwrap();
    for (query, id) in [
        (
            "UPDATE replay_recording_commits SET state='prepared' WHERE id=$1",
            commit.id,
        ),
        (
            "UPDATE replay_recordings SET version=0,head=NULL,next_seq=0 WHERE id=$1",
            row.id,
        ),
    ] {
        archive
            .uow
            .db()
            .execute_raw(Statement::from_sql_and_values(
                DatabaseBackend::Postgres,
                query,
                [id.into()],
            ))
            .await
            .unwrap();
    }
    let receipt_key = format!("dm:replay:receipt:{opening_id}");
    let _: () = redis::cmd("SET")
        .arg(&receipt_key)
        .arg(
            serde_json::to_string(&live_match::RecordingReceipt {
                match_id: opening_id.clone(),
                room_id: None,
                recording_id: row.id,
                commit_id: commit.id,
                ticket: commit.ticket,
                version: 1,
                next_seq: u32::try_from(commit.next_seq).unwrap(),
                payload_hash: commit.payload_hash,
                recovery_needed: true,
                created_at_ms: live_match::epoch_ms(),
            })
            .unwrap(),
        )
        .query_async(&mut redis)
        .await
        .unwrap();
    let _: i64 = redis::cmd("DEL")
        .arg(format!("dm:match:{opening_id}"))
        .arg(format!("dm:match:{opening_id}:ver"))
        .query_async(&mut redis)
        .await
        .unwrap();
    let stale_rooms = RedisRoomStore::connect(&url).await.unwrap();
    let dir = std::env::temp_dir().join(format!("recovery-control-{}", Uuid::new_v4()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("api.lock");
    std::fs::write(&path, Uuid::new_v4().to_string()).unwrap();
    let owner = crate::service_recovery::OwnerLock::acquire(path).unwrap();
    let state = crate::state::AppState::from_config_with_epoch(&cfg, Some(owner.epoch))
        .await
        .unwrap();
    let same_owner = format!("{}/{}", owner.id(), Uuid::new_v4());
    let foreign = format!("{}/{}", Uuid::new_v4(), Uuid::new_v4());
    let local_claim = "diginexus:{ai}:match:recovery-local-control";
    let foreign_claim = "diginexus:{ai}:match:recovery-foreign-control";
    for (key, token) in [(local_claim, &same_owner), (foreign_claim, &foreign)] {
        let _: () = redis::cmd("SET")
            .arg(key)
            .arg(format!("diginexus:{{ai}}:job:expired-control|{token}"))
            .query_async(&mut redis)
            .await
            .unwrap();
    }
    let rooms = crate::service_recovery::reconcile(&cfg, &state, &owner, false)
        .await
        .unwrap();
    let (late, _) = captured(&archive).await;
    assert!(matches!(
        old.match_store.new_match(late).await,
        Err(live_match::StoreError::RecordingUnavailable)
    ));
    assert!(stale_rooms.mark_in_game(&room.id, "delayed").await.is_err());
    assert!(stale_rooms.request_finish(&room.id, 0).await.is_err());
    drop(old);
    let claims: (Option<String>, Option<String>) = redis::cmd("MGET")
        .arg(&[local_claim, foreign_claim])
        .query_async(&mut redis)
        .await
        .unwrap();
    assert!(claims.0.is_none());
    assert!(claims.1.unwrap().ends_with(&foreign));
    assert_eq!(
        repo::recording::by_match(state.uow.db(), &corrupt_id)
            .await
            .unwrap()
            .unwrap()
            .state,
        "interrupted"
    );
    assert_eq!(
        repo::recording::by_match(state.uow.db(), &missing_id)
            .await
            .unwrap()
            .unwrap()
            .state,
        "interrupted"
    );
    assert_eq!(
        repo::recording::by_match(state.uow.db(), &wrong_type_id)
            .await
            .unwrap()
            .unwrap()
            .state,
        "interrupted"
    );
    assert_eq!(
        repo::recording::by_match(state.uow.db(), &opening_id)
            .await
            .unwrap()
            .unwrap()
            .state,
        "interrupted"
    );
    let receipt: Option<String> = redis::cmd("GET")
        .arg(receipt_key)
        .query_async(&mut redis)
        .await
        .unwrap();
    assert!(receipt.is_none());
    let now = live_match::epoch_ms();
    assert!(
        rooms
            .due_interruptions(now + 360_000)
            .await
            .unwrap()
            .is_empty()
    );
    rooms.open_recovery_windows().await.unwrap();
    assert_eq!(
        rooms.get_room(&room.id).await.unwrap().unwrap().phase,
        RoomPhase::Recovering
    );
    let after = state.match_store.load_match(&id).await.unwrap().unwrap();
    assert_eq!(version, after.1);
    assert_eq!(
        serde_json::to_value(before.cont).unwrap(),
        serde_json::to_value(after.0.cont).unwrap()
    );

    let (url, server) = crate::abuse_tests::serve(state.clone()).await;
    let tokens = seats.map(|user| {
        auth::issue_session(
            &state.jwt_keys,
            &user.to_string(),
            "Player",
            chrono::Utc::now().timestamp() as u64,
            300,
        )
        .unwrap()
    });
    let fixture = serde_json::to_vec(&serde_json::json!({
        "url": url, "tokens": tokens, "room": room.id, "match": id, "version": version,
    }))
    .unwrap();
    let child = tokio::task::spawn_blocking(move || {
        let mut process = Command::new("node")
            .arg(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../scripts/service-recovery.mjs"
            ))
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        process.stdin.take().unwrap().write_all(&fixture).unwrap();
        process.wait().unwrap()
    });
    assert!(
        tokio::time::timeout(std::time::Duration::from_secs(30), child)
            .await
            .unwrap()
            .unwrap()
            .success()
    );
    server.abort();
    assert_eq!(
        rooms.get_room(&room.id).await.unwrap().unwrap().phase,
        RoomPhase::InGame
    );
    assert_eq!(
        state.match_store.load_match(&id).await.unwrap().unwrap().1,
        version + 1
    );
    let playing = rooms.get_room(&room.id).await.unwrap().unwrap();
    rooms
        .stage_service_recovery(&playing, RoomPhase::Recovering)
        .await
        .unwrap();
    let deadline = rooms.open_recovery_windows().await.unwrap();
    crate::service_recovery::expire(&state, deadline - 1)
        .await
        .unwrap();
    assert_eq!(
        rooms.get_room(&room.id).await.unwrap().unwrap().phase,
        RoomPhase::Recovering
    );
    crate::service_recovery::expire(&state, deadline)
        .await
        .unwrap();
    assert_eq!(
        rooms.get_room(&room.id).await.unwrap().unwrap().phase,
        RoomPhase::Interrupted
    );
    let interrupted = repo::recording::by_match(state.uow.db(), &id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(interrupted.state, "interrupted");
    assert!(interrupted.result.is_none());
    crate::service_recovery::expire(&state, deadline + 1)
        .await
        .unwrap();
    assert_eq!(
        repo::recording::by_match(state.uow.db(), &id)
            .await
            .unwrap()
            .unwrap()
            .finished_at,
        interrupted.finished_at,
    );
    let (backup, _) = captured(&archive).await;
    let (backup_id, _) = state.match_store.new_match(backup).await.unwrap();
    drop(state);

    // A self-consistent older archive lacks retained-service provenance.
    std::fs::write(dir.join("pending.json"), "{}").unwrap();
    let restored = crate::state::AppState::from_config_with_epoch(&cfg, Some(owner.epoch))
        .await
        .unwrap();
    crate::service_recovery::reconcile(&cfg, &restored, &owner, true)
        .await
        .unwrap();
    let summary = repo::recording::by_match(restored.uow.db(), &backup_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(summary.state, "interrupted");
    assert!(summary.result.is_none());
    assert!(
        restored
            .uow
            .replay_repo()
            .get(summary.id)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        restored
            .uow
            .replay_repo()
            .list_by_participant(seats[0], 100, None)
            .await
            .unwrap()
            .iter()
            .any(|row| row.id == interrupted.id && row.status == "interrupted")
    );
    drop(owner);
    std::fs::remove_dir_all(dir).unwrap();
    std::fs::remove_dir_all(&cfg.erasure_journal_dir).unwrap();
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn recovery_worker_keeps_busy_publication_durable_and_finishes_without_card_rules() {
    let state = application_state().await;
    let archive = PgArchive {
        uow: state.uow.clone(),
    };
    let (mut record, registry) = captured(&archive).await;
    drop(registry);
    let recording_id = record.recording.as_ref().unwrap().id;
    record.cont.committed.result = Some(engine_core::GameResult::Win { player: 0 });
    state.match_store.new_match(record).await.unwrap();
    let mut busy = Vec::new();
    for _ in 0..4 {
        let (started, waiting) = tokio::sync::oneshot::channel();
        let (release, held) = std::sync::mpsc::channel();
        let state = state.clone();
        let job = tokio::spawn(async move {
            crate::ai_work::cpu(&state, move || {
                started.send(()).unwrap();
                held.recv().unwrap();
            })
            .await
        });
        waiting.await.unwrap();
        busy.push((release, job));
    }
    let mut cursor = WorkerCursor::default();
    process_once(&state, &mut cursor).await;
    assert_eq!(
        repo::recording::get(state.uow.db(), recording_id)
            .await
            .unwrap()
            .unwrap()
            .state,
        "pending"
    );
    assert!(
        state
            .uow
            .replay_repo()
            .get(recording_id)
            .await
            .unwrap()
            .is_none()
    );
    for (release, job) in busy {
        release.send(()).unwrap();
        job.await.unwrap().unwrap();
    }
    drop(state);
    let mut restarted = application_state().await;
    restarted.registry = Arc::new(engine_core::Registry::new(Vec::new()));
    for _ in 0..20 {
        process_once(&restarted, &mut cursor).await;
        if restarted
            .uow
            .replay_repo()
            .get(recording_id)
            .await
            .unwrap()
            .is_some()
        {
            break;
        }
    }
    let ready = restarted
        .uow
        .replay_repo()
        .get(recording_id)
        .await
        .unwrap()
        .unwrap();
    assert!(!ready.data["frames"].as_array().unwrap().is_empty());
    assert_eq!(
        repo::recording::get(restarted.uow.db(), recording_id)
            .await
            .unwrap()
            .unwrap()
            .state,
        "ready"
    );
}

struct LoseConfirmation {
    inner: PgArchive,
    once: AtomicBool,
    after_commit: bool,
}

struct HoldPreparation {
    inner: PgArchive,
    prepared: tokio::sync::Mutex<Option<tokio::sync::oneshot::Sender<RecordingReceipt>>>,
    release: tokio::sync::Mutex<Option<tokio::sync::oneshot::Receiver<()>>>,
}

#[async_trait::async_trait]
impl RecordingArchive for HoldPreparation {
    async fn may_cancel(&self, id: Uuid, ticket: i64) -> Result<bool, StoreError> {
        self.inner.may_cancel(id, ticket).await
    }

    async fn prepare(&self, batch: RecordingBatch) -> Result<RecordingReceipt, StoreError> {
        let mut receipt = self.inner.prepare(batch).await?;
        if let Some(sender) = self.prepared.lock().await.take() {
            sender
                .send(receipt.clone())
                .map_err(|_| StoreError::RecordingUnavailable)?;
        }
        let release = self
            .release
            .lock()
            .await
            .take()
            .ok_or(StoreError::RecordingUnavailable)?;
        release
            .await
            .map_err(|_| StoreError::RecordingUnavailable)?;
        receipt.created_at_ms = receipt.created_at_ms.saturating_add(3_600_000);
        Ok(receipt)
    }
    async fn confirm(&self, receipt: &RecordingReceipt) -> Result<ConfirmedRecording, StoreError> {
        self.inner.confirm(receipt).await
    }
    async fn current(&self, id: Uuid) -> Result<Option<ConfirmedRecording>, StoreError> {
        self.inner.current(id).await
    }
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn recording_retirement_fences_a_late_publication_even_with_a_future_deadline() {
    let reconciler = application_state().await;
    let mut cursor = WorkerCursor::default();
    for _ in 0..32 {
        process_once(&reconciler, &mut cursor).await;
    }
    let (archive, url, mut redis) = fixture().await;
    let (record, registry) = captured(&archive).await;
    drop(registry);
    let db = archive.uow.clone();
    let fence = WriteFence {
        key: format!("replay_recording_test:test-fence:{}", Uuid::new_v4()),
        token: Uuid::new_v4().to_string(),
        match_id: Uuid::new_v4().simple().to_string(),
    };
    let _: () = redis::cmd("SET")
        .arg(&fence.key)
        .arg(&fence.token)
        .query_async(&mut redis)
        .await
        .unwrap();
    let match_id = fence.match_id.clone();
    let (prepared, observed) = tokio::sync::oneshot::channel();
    let (release, resume) = tokio::sync::oneshot::channel();
    let control = RedisStore::connect(&url)
        .await
        .unwrap()
        .with_recordings(Arc::new(PgArchive { uow: db.clone() }));
    let writer = RedisStore::connect(&url)
        .await
        .unwrap()
        .with_recordings(Arc::new(HoldPreparation {
            inner: archive,
            prepared: tokio::sync::Mutex::new(Some(prepared)),
            release: tokio::sync::Mutex::new(Some(resume)),
        }));
    let work = tokio::spawn(async move { writer.new_match_guarded(record, &fence).await });
    let receipt = observed.await.unwrap();
    let revoked = control
        .cancel_recording_attempt(&match_id, receipt.commit_id, receipt.ticket)
        .await
        .unwrap();
    let live_match::RecordingCancellation::Retired { through } = revoked else {
        panic!("candidate has not published")
    };
    assert!(through >= receipt.ticket);
    assert!(
        repo::recording::retire_attempt(db.db(), receipt.commit_id, through)
            .await
            .unwrap()
    );
    release.send(()).unwrap();
    assert!(matches!(
        work.await.unwrap(),
        Err(StoreError::RecordingUnavailable)
    ));
    let blob: Option<String> = redis::cmd("GET")
        .arg(format!("dm:match:{match_id}"))
        .query_async(&mut redis)
        .await
        .unwrap();
    assert!(
        blob.is_none(),
        "a fenced late candidate must not create a match"
    );
    let candidate = repo::recording::get_commit(db.db(), receipt.commit_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(candidate.state, "retired");
    assert!(candidate.frames.is_none());
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn a_late_acknowledgement_cannot_expire_a_newer_receipt() {
    let (archive, url, mut redis) = fixture().await;
    let (record, registry) = captured(&archive).await;
    let recording_id = record.recording.as_ref().unwrap().id;
    let store = RedisStore::connect(&url)
        .await
        .unwrap()
        .with_recordings(Arc::new(archive));
    let (id, first) = store.new_match(record).await.unwrap();
    let (record, _) = store.load_match(&id).await.unwrap().unwrap();
    let (mut record, _) =
        advance_record(&registry, record, StepOp::Act(engine_core::Action::Pass)).unwrap();
    record.recording.as_mut().unwrap().room_id = Some("controlled-room".into());
    let second = store.store_match(&id, record, first).await.unwrap();
    store
        .complete_recording_delivery(&id, recording_id, first)
        .await
        .unwrap();
    let raw: String = redis::cmd("GET")
        .arg(format!("dm:replay:receipt:{id}"))
        .query_async(&mut redis)
        .await
        .unwrap();
    let receipt: RecordingReceipt = serde_json::from_str(&raw).unwrap();
    assert_eq!(receipt.version, second);
    for key in [
        format!("dm:match:{id}"),
        format!("dm:match:{id}:ver"),
        format!("dm:replay:receipt:{id}"),
    ] {
        let ttl: i64 = redis::cmd("TTL")
            .arg(key)
            .query_async(&mut redis)
            .await
            .unwrap();
        assert_eq!(ttl, -1);
    }
    store
        .complete_recording_delivery(&id, recording_id, second)
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn recorder_enable_requires_drained_games_operations_and_legacy_finalization() {
    let (archive, url, mut redis) = fixture().await;
    let (mut record, registry) = captured(&archive).await;
    drop(registry);
    record.recording = None;
    let _: () = redis::cmd("SET")
        .arg("dm:recording:mode")
        .arg("legacy")
        .query_async(&mut redis)
        .await
        .unwrap();
    let archive = Arc::new(archive);
    let store = RedisStore::connect(&url)
        .await
        .unwrap()
        .with_recordings(archive.clone());
    let (id, version) = store.new_match(record.clone()).await.unwrap();
    let gate = store.pause_recording_admission().await.unwrap();
    assert!(
        store.new_match(record).await.is_err(),
        "computed legacy creations cannot bypass drain"
    );
    let floor = repo::recording::retired_through(archive.uow.db())
        .await
        .unwrap();
    assert!(store.enable_recording(&gate, floor).await.is_err());
    let (mut record, _) = store.load_match(&id).await.unwrap().unwrap();
    record.cont.committed.result = Some(engine_core::GameResult::Win { player: 0 });
    let finished = store.store_match(&id, record, version).await.unwrap();
    let status = store.recording_status().await.unwrap();
    assert_eq!(status.legacy_running, 0);
    assert!(status.legacy_finalizing > 0);
    assert!(store.enable_recording(&gate, floor).await.is_err());
    store
        .complete_legacy_finalization(&id, finished + 1)
        .await
        .unwrap();
    assert!(store.enable_recording(&gate, floor).await.is_err());
    store
        .complete_legacy_finalization(&id, finished)
        .await
        .unwrap();
    let token = Uuid::new_v4().to_string();
    let _: () = redis::cmd("ZADD")
        .arg("diginexus:{ai}:active")
        .arg(9_000_000_000_000u64)
        .arg(&token)
        .query_async(&mut redis)
        .await
        .unwrap();
    assert!(store.enable_recording(&gate, floor).await.is_err());
    let _: () = redis::cmd("ZREM")
        .arg("diginexus:{ai}:active")
        .arg(&token)
        .query_async(&mut redis)
        .await
        .unwrap();
    let newer = store.pause_recording_admission().await.unwrap();
    assert!(
        store.enable_recording(&gate, floor).await.is_err(),
        "an old operator cannot override a newer drain"
    );
    store.enable_recording(&newer, floor).await.unwrap();
    assert_eq!(
        store.recording_mode().await.unwrap(),
        live_match::RecordingMode::Recorded
    );
    let (_, after) = store.load_match(&id).await.unwrap().unwrap();
    assert_eq!(
        after, finished,
        "drain bookkeeping must not advance the game"
    );
}

#[async_trait::async_trait]
impl RecordingArchive for LoseConfirmation {
    async fn may_cancel(&self, id: Uuid, ticket: i64) -> Result<bool, StoreError> {
        self.inner.may_cancel(id, ticket).await
    }

    async fn prepare(&self, batch: RecordingBatch) -> Result<RecordingReceipt, StoreError> {
        let mut receipt = self.inner.prepare(batch).await?;
        receipt.created_at_ms = 9_007_199_254_740_991;
        Ok(receipt)
    }
    async fn confirm(&self, receipt: &RecordingReceipt) -> Result<ConfirmedRecording, StoreError> {
        if self.once.swap(false, Ordering::SeqCst) {
            if self.after_commit {
                self.inner.confirm(receipt).await?;
            }
            return Err(StoreError::RecordingUnavailable);
        }
        self.inner.confirm(receipt).await
    }
    async fn current(&self, id: Uuid) -> Result<Option<ConfirmedRecording>, StoreError> {
        self.inner.current(id).await
    }
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn recording_store_recovers_before_and_after_a_lost_confirmation_reply() {
    for after_commit in [false, true] {
        let (archive, url, mut redis) = fixture().await;
        let (record, registry) = captured(&archive).await;
        drop(registry);
        let recording_id = record.recording.as_ref().unwrap().id;
        let board_seq = record.board_seq;
        let fence = WriteFence {
            key: format!("replay_recording_test:test-fence:{}", Uuid::new_v4()),
            token: Uuid::new_v4().to_string(),
            match_id: Uuid::new_v4().simple().to_string(),
        };
        let _: () = redis::cmd("SET")
            .arg(&fence.key)
            .arg(&fence.token)
            .query_async(&mut redis)
            .await
            .unwrap();
        let recovery = PgArchive {
            uow: archive.uow.clone(),
        };
        let store = RedisStore::connect(&url)
            .await
            .unwrap()
            .with_recordings(Arc::new(LoseConfirmation {
                inner: archive,
                once: AtomicBool::new(true),
                after_commit,
            }));
        assert!(matches!(
            store.new_match_guarded(record, &fence).await,
            Err(StoreError::PublicationUncertain)
        ));
        let raw: String = redis::cmd("GET")
            .arg(format!("dm:replay:receipt:{}", fence.match_id))
            .query_async(&mut redis)
            .await
            .unwrap();
        let receipt: RecordingReceipt = serde_json::from_str(&raw).unwrap();
        assert!(
            receipt.recovery_needed,
            "the immediate recovery marker must be durable"
        );
        assert_eq!(
            receipt.created_at_ms, 9_007_199_254_740_991,
            "Lua must preserve the original JSON integers"
        );
        for key in [
            format!("dm:match:{}", fence.match_id),
            format!("dm:match:{}:ver", fence.match_id),
            format!("dm:replay:receipt:{}", fence.match_id),
        ] {
            let ttl: i64 = redis::cmd("TTL")
                .arg(key)
                .query_async(&mut redis)
                .await
                .unwrap();
            assert_eq!(ttl, -1, "unresolved responsibility must not expire");
        }
        let restarted = RedisStore::connect(&url)
            .await
            .unwrap()
            .with_recordings(Arc::new(recovery));
        let observed = restarted.peek_match(&fence.match_id).await;
        if after_commit {
            assert_eq!(observed.unwrap().unwrap().1, 1);
        } else {
            assert!(matches!(observed, Err(StoreError::PublicationUncertain)));
        }
        let (recovered, version) = restarted
            .load_match(&fence.match_id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(version, 1);
        assert_eq!(recovered.board_seq, board_seq);
        restarted
            .complete_recording_delivery(&fence.match_id, recording_id, version)
            .await
            .unwrap();
        let (_, retained_version) = restarted
            .load_match(&fence.match_id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            retained_version, version,
            "acknowledgement is not a game input"
        );
    }
}

struct InterruptArchive {
    inner: PgArchive,
    prepare_fail: AtomicBool,
    confirm_fail: AtomicBool,
}

#[async_trait::async_trait]
impl RecordingArchive for InterruptArchive {
    async fn may_cancel(&self, id: Uuid, ticket: i64) -> Result<bool, StoreError> {
        self.inner.may_cancel(id, ticket).await
    }

    async fn prepare(&self, batch: RecordingBatch) -> Result<RecordingReceipt, StoreError> {
        if self.prepare_fail.load(Ordering::SeqCst) {
            return Err(StoreError::RecordingUnavailable);
        }
        self.inner.prepare(batch).await
    }
    async fn confirm(&self, receipt: &RecordingReceipt) -> Result<ConfirmedRecording, StoreError> {
        if self.confirm_fail.swap(false, Ordering::SeqCst) {
            return Err(StoreError::RecordingUnavailable);
        }
        self.inner.confirm(receipt).await
    }
    async fn current(&self, id: Uuid) -> Result<Option<ConfirmedRecording>, StoreError> {
        self.inner.current(id).await
    }
}

async fn online_record(
    archive: &PgArchive,
    url: &str,
) -> (
    MatchRecord,
    engine_core::Registry,
    Arc<live_match::RedisRoomStore>,
    live_match::Room,
    [String; 2],
) {
    use live_match::RoomStore;
    let (mut record, registry) = captured(archive).await;
    let host = record.origin.owner.take().unwrap();
    let guest = member(archive, "Retained opponent").await.to_string();
    let rooms = Arc::new(live_match::RedisRoomStore::connect(url).await.unwrap());
    let room = rooms
        .create_room(&host, "Erased player", "Recovery fixture", None)
        .await
        .unwrap();
    rooms
        .join_room(&room.id, &guest, "Retained opponent", None)
        .await
        .unwrap();
    let recording = record.recording.as_mut().unwrap();
    recording.room_id = Some(room.id.clone());
    recording.seats = Some([
        live_match::SeatIdentity {
            token: host.clone(),
            display_name: "Erased player".into(),
        },
        live_match::SeatIdentity {
            token: guest.clone(),
            display_name: "Retained opponent".into(),
        },
    ]);
    (record, registry, rooms, room, [host, guest])
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn online_finish_retries_a_pre_cas_failure_without_losing_its_winner_or_retention() {
    use live_match::RoomStore;
    for via_disconnect in [false, true] {
        let (archive, url, mut redis) = fixture().await;
        let (record, registry, rooms, room, members) = online_record(&archive, &url).await;
        let recording = record.recording.as_ref().unwrap().id;
        let fault = Arc::new(InterruptArchive {
            inner: archive,
            prepare_fail: AtomicBool::new(false),
            confirm_fail: AtomicBool::new(false),
        });
        let store = Arc::new(
            RedisStore::connect(&url)
                .await
                .unwrap()
                .with_recordings(fault.clone()),
        );
        let (mid, version) = store.new_match(record).await.unwrap();
        rooms.mark_in_game(&room.id, &mid).await.unwrap();
        store
            .complete_recording_delivery(&mid, recording, version)
            .await
            .unwrap();
        let service = live_match::LiveService::new(
            rooms.clone(),
            store.clone(),
            Arc::new(live_match::MemBus::new()),
            Arc::new(registry),
        );
        fault.prepare_fail.store(true, Ordering::SeqCst);
        if via_disconnect {
            rooms
                .mark_disconnected(&room.id, 0, live_match::epoch_ms())
                .await
                .unwrap();
            assert_eq!(
                service.forfeit_due(live_match::epoch_ms()).await.unwrap(),
                1
            );
        } else {
            let error = service.concede(&members[0], &room.id).await.unwrap_err();
            assert_eq!(
                error.message, "recording_commit_uncertain",
                "an accepted finish is not a safe-to-repeat busy rejection"
            );
        }
        let pending = rooms.get_room(&room.id).await.unwrap().unwrap();
        assert_eq!(pending.pending_winner, Some(1));
        assert!(
            store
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
        for key in [
            format!("dm:room:{}", room.id),
            format!("dm:match:{mid}"),
            format!("dm:match:{mid}:ver"),
        ] {
            let ttl: i64 = redis::cmd("TTL")
                .arg(key)
                .query_async(&mut redis)
                .await
                .unwrap();
            assert_eq!(
                ttl, -1,
                "pending finish must retain its inputs across the prior expiry"
            );
        }
        fault.prepare_fail.store(false, Ordering::SeqCst);
        let bad = Uuid::new_v4().simple().to_string();
        let bad_key = format!("dm:room:{bad}");
        let _: () = redis::cmd("LPUSH")
            .arg(&bad_key)
            .arg("wrongtype")
            .query_async(&mut redis)
            .await
            .unwrap();
        let _: () = redis::cmd("ZADD")
            .arg("dm:forfeit:deadlines")
            .arg(-1)
            .arg(&bad)
            .query_async(&mut redis)
            .await
            .unwrap();
        let (first, second) = tokio::join!(
            service.forfeit_due(live_match::epoch_ms()),
            service.forfeit_due(live_match::epoch_ms())
        );
        let _: () = redis::cmd("DEL")
            .arg(bad_key)
            .query_async(&mut redis)
            .await
            .unwrap();
        let _: () = redis::cmd("ZREM")
            .arg("dm:forfeit:deadlines")
            .arg(bad)
            .query_async(&mut redis)
            .await
            .unwrap();
        assert_eq!(first.unwrap(), 0);
        assert_eq!(second.unwrap(), 0);
        let (saved, after) = store.load_match(&mid).await.unwrap().unwrap();
        assert_eq!(after, version + 1);
        assert_eq!(
            saved.cont.committed.result,
            Some(engine_core::GameResult::Win { player: 1 })
        );
        assert!(
            rooms
                .get_room(&room.id)
                .await
                .unwrap()
                .unwrap()
                .pending_winner
                .is_none()
        );
        assert!(
            repo::recording::get(fault.inner.uow.db(), recording)
                .await
                .unwrap()
                .unwrap()
                .result
                .is_some()
        );
    }
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn shared_erasure_keeps_an_unconfirmed_terminal_receipt_recoverable_for_the_opponent() {
    use live_match::RoomStore;
    let (archive, url, mut redis) = fixture().await;
    let (record, registry, rooms, room, members) = online_record(&archive, &url).await;
    let recording = record.recording.as_ref().unwrap().id;
    let fault = Arc::new(InterruptArchive {
        inner: archive,
        prepare_fail: AtomicBool::new(false),
        confirm_fail: AtomicBool::new(false),
    });
    let store = Arc::new(
        RedisStore::connect(&url)
            .await
            .unwrap()
            .with_recordings(fault.clone()),
    );
    let (mid, version) = store.new_match(record).await.unwrap();
    rooms.mark_in_game(&room.id, &mid).await.unwrap();
    store
        .complete_recording_delivery(&mid, recording, version)
        .await
        .unwrap();
    let service = live_match::LiveService::new(
        rooms.clone(),
        store.clone(),
        Arc::new(live_match::MemBus::new()),
        Arc::new(registry),
    );
    fault.confirm_fail.store(true, Ordering::SeqCst);
    assert!(service.concede(&members[0], &room.id).await.is_err());
    assert_eq!(
        repo::recording::get(fault.inner.uow.db(), recording)
            .await
            .unwrap()
            .unwrap()
            .state,
        "active"
    );
    assert!(rooms.begin_account_erasure(&members[0]).await.unwrap());
    rooms.erase_account_data(&members[0]).await.unwrap();
    store.erase_owner(&members[0]).await.unwrap();
    let erased = Uuid::parse_str(&members[0]).unwrap();
    repo::erasure::erase_user(fault.inner.uow.db(), erased)
        .await
        .unwrap();
    let raw: String = redis::cmd("GET")
        .arg(format!("dm:match:{mid}"))
        .query_async(&mut redis)
        .await
        .unwrap();
    let anonymous: MatchRecord = serde_json::from_str(&raw).unwrap();
    assert!(anonymous.origin.owner.is_none());
    assert!(
        deck_codec::decode(&anonymous.origin.deck_a)
            .unwrap()
            .name
            .is_empty()
    );
    let state = application_state().await;
    let mut cursor = WorkerCursor::default();
    for _ in 0..20 {
        process_once(&state, &mut cursor).await;
        if state
            .uow
            .replay_repo()
            .get(recording)
            .await
            .unwrap()
            .is_some()
        {
            break;
        }
    }
    let ready = state
        .uow
        .replay_repo()
        .get(recording)
        .await
        .unwrap()
        .unwrap();
    assert!(ready.player0_deleted);
    assert!(ready.player0_user_id.is_none());
    assert_eq!(
        ready.player1_user_id,
        Some(Uuid::parse_str(&members[1]).unwrap())
    );
    assert_eq!(ready.winner, Some(1));
    let receipt: bool = redis::cmd("EXISTS")
        .arg(format!("dm:replay:receipt:{mid}"))
        .query_async(&mut redis)
        .await
        .unwrap();
    assert!(!receipt);
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn recovery_scan_isolates_bad_receipts_and_finishes_healthy_work() {
    let state = application_state().await;
    let (archive, url, mut redis) = fixture().await;
    let (mut record, registry) = captured(&archive).await;
    drop(registry);
    let recording = record.recording.as_ref().unwrap().id;
    record.recording.as_mut().unwrap().room_id = Some("missing-room-no-private-identities".into());
    let store = RedisStore::connect(&url)
        .await
        .unwrap()
        .with_recordings(Arc::new(LoseConfirmation {
            inner: archive,
            once: AtomicBool::new(true),
            after_commit: true,
        }));
    let fence = WriteFence {
        key: format!("recording:test-fence:{}", Uuid::new_v4()),
        token: Uuid::new_v4().to_string(),
        match_id: Uuid::new_v4().simple().to_string(),
    };
    let _: () = redis::cmd("SET")
        .arg(&fence.key)
        .arg(&fence.token)
        .query_async(&mut redis)
        .await
        .unwrap();
    assert!(matches!(
        store.new_match_guarded(record, &fence).await,
        Err(StoreError::PublicationUncertain)
    ));
    let bad = format!("dm:replay:receipt:{}", Uuid::new_v4());
    let malformed = format!("dm:replay:receipt:{}", Uuid::new_v4());
    let _: () = redis::cmd("LPUSH")
        .arg(&bad)
        .arg("wrongtype")
        .query_async(&mut redis)
        .await
        .unwrap();
    let _: () = redis::cmd("SET")
        .arg(&malformed)
        .arg("invalid-json")
        .query_async(&mut redis)
        .await
        .unwrap();
    let mut cursor = WorkerCursor::default();
    let mut done = false;
    for _ in 0..30 {
        process_once(&state, &mut cursor).await;
        let exists: bool = redis::cmd("EXISTS")
            .arg(format!("dm:replay:receipt:{}", fence.match_id))
            .query_async(&mut redis)
            .await
            .unwrap();
        if !exists {
            done = true;
            break;
        }
    }
    let _: () = redis::cmd("DEL")
        .arg(&[bad, malformed, fence.key])
        .query_async(&mut redis)
        .await
        .unwrap();
    assert!(
        done,
        "one corrupt receipt must not starve confirmed recovery"
    );
    assert_eq!(
        repo::recording::get(state.uow.db(), recording)
            .await
            .unwrap()
            .unwrap()
            .state,
        "active"
    );
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn expired_games_release_archive_capacity_without_fabricating_a_result() {
    let state = application_state().await;
    let (archive, _, mut redis) = fixture().await;
    let (record, registry) = captured(&archive).await;
    drop(registry);
    let recording = record.recording.as_ref().unwrap().id;
    let (mid, _) = state.match_store.new_match(record).await.unwrap();
    archive.uow.db().execute_raw(Statement::from_sql_and_values(DatabaseBackend::Postgres,
        "UPDATE replay_recordings SET created_at=CURRENT_TIMESTAMP-INTERVAL '1 hour' WHERE id=$1",
        vec![recording.into()])).await.unwrap();
    for key in [format!("dm:match:{mid}"), format!("dm:match:{mid}:ver")] {
        let _: i64 = redis::cmd("PEXPIRE")
            .arg(key)
            .arg(1)
            .query_async(&mut redis)
            .await
            .unwrap();
    }
    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    let mut cursor = WorkerCursor::default();
    for _ in 0..100 {
        cursor.maintenance = None;
        process_once(&state, &mut cursor).await;
        if repo::recording::get(state.uow.db(), recording)
            .await
            .unwrap()
            .unwrap()
            .state
            == "unavailable"
        {
            break;
        }
    }
    let retired = repo::recording::get(state.uow.db(), recording)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(retired.state, "unavailable");
    assert!(retired.result.is_none());
    assert!(
        state
            .uow
            .replay_repo()
            .get(recording)
            .await
            .unwrap()
            .is_none()
    );
    let row=archive.uow.db().query_one_raw(Statement::from_sql_and_values(DatabaseBackend::Postgres,
        "SELECT count(*)::bigint AS count FROM replay_recording_commits WHERE recording_id=$1 AND frames IS NOT NULL",
        vec![recording.into()])).await.unwrap().unwrap();
    assert_eq!(row.try_get::<i64>("", "count").unwrap(), 0);
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn wrong_key_types_never_publish_a_partial_recorded_match() {
    for wrong in 0..3 {
        let (archive, url, mut redis) = fixture().await;
        let (record, registry) = captured(&archive).await;
        drop(registry);
        let recording = record.recording.as_ref().unwrap().id;
        let db = archive.uow.clone();
        let store = RedisStore::connect(&url)
            .await
            .unwrap()
            .with_recordings(Arc::new(archive));
        let fence = WriteFence {
            key: format!("recording:test-fence:{}", Uuid::new_v4()),
            token: Uuid::new_v4().to_string(),
            match_id: Uuid::new_v4().simple().to_string(),
        };
        let keys = [
            format!("dm:match:{}", fence.match_id),
            format!("dm:match:{}:ver", fence.match_id),
            format!("dm:replay:receipt:{}", fence.match_id),
        ];
        let _: () = redis::cmd("SET")
            .arg(&fence.key)
            .arg(&fence.token)
            .query_async(&mut redis)
            .await
            .unwrap();
        let _: () = redis::cmd("LPUSH")
            .arg(&keys[wrong])
            .arg("wrongtype")
            .query_async(&mut redis)
            .await
            .unwrap();
        let result = store.new_match_guarded(record, &fence).await;
        let mut types = Vec::new();
        for key in &keys {
            types.push(
                redis::cmd("TYPE")
                    .arg(key)
                    .query_async::<String>(&mut redis)
                    .await
                    .unwrap(),
            );
        }
        let _: () = redis::cmd("DEL")
            .arg(&keys)
            .arg(&fence.key)
            .query_async(&mut redis)
            .await
            .unwrap();
        assert!(result.is_err());
        for (index, kind) in types.iter().enumerate() {
            assert_eq!(kind, if index == wrong { "list" } else { "none" });
        }
        if let Some(row) = repo::recording::get(db.db(), recording).await.unwrap() {
            assert_eq!(row.version, 0);
        }
    }
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn redis_command_denials_preserve_the_old_game_or_its_confirmed_receipt() {
    for denied in ["mset", "expire"] {
        let (archive, url, mut redis) = fixture().await;
        let (record, registry) = captured(&archive).await;
        drop(registry);
        let recording = record.recording.as_ref().unwrap().id;
        let db = archive.uow.clone();
        let username = format!("recording-fixture-{}", Uuid::new_v4());
        let _: () = redis::cmd("ACL")
            .arg("SETUSER")
            .arg(&username)
            .arg("on")
            .arg(">recording-fixture-only-password")
            .arg("~*")
            .arg("+@all")
            .arg(format!("-{denied}"))
            .query_async(&mut redis)
            .await
            .unwrap();
        let mut limited = reqwest::Url::parse(&url).unwrap();
        limited.set_username(&username).unwrap();
        limited
            .set_password(Some("recording-fixture-only-password"))
            .unwrap();
        let mut authenticated =
            redis::aio::ConnectionManager::new(redis::Client::open(limited.as_str()).unwrap())
                .await
                .unwrap();
        let actual: String = redis::cmd("ACL")
            .arg("WHOAMI")
            .query_async(&mut authenticated)
            .await
            .unwrap();
        assert_eq!(
            actual, username,
            "the denial control must use the restricted fixture user"
        );
        drop(authenticated);
        let store = RedisStore::connect(limited.as_str())
            .await
            .unwrap()
            .with_recordings(Arc::new(archive));
        let fence = WriteFence {
            key: format!("recording:test-fence:{}", Uuid::new_v4()),
            token: Uuid::new_v4().to_string(),
            match_id: Uuid::new_v4().simple().to_string(),
        };
        let _: () = redis::cmd("SET")
            .arg(&fence.key)
            .arg(&fence.token)
            .query_async(&mut redis)
            .await
            .unwrap();
        let result = store.new_match_guarded(record, &fence).await;
        drop(store);
        let _: i64 = redis::cmd("ACL")
            .arg("DELUSER")
            .arg(&username)
            .query_async(&mut redis)
            .await
            .unwrap();
        let row = repo::recording::get(db.db(), recording)
            .await
            .unwrap()
            .unwrap();
        let keys = [
            format!("dm:match:{}", fence.match_id),
            format!("dm:match:{}:ver", fence.match_id),
            format!("dm:replay:receipt:{}", fence.match_id),
        ];
        if denied == "mset" {
            assert!(
                matches!(result, Err(StoreError::PublicationUncertain)),
                "unexpected publication outcome: {result:?}"
            );
            assert_eq!(row.version, 0);
            let count: i64 = redis::cmd("EXISTS")
                .arg(&keys)
                .query_async(&mut redis)
                .await
                .unwrap();
            assert_eq!(count, 0, "a failed MSET cannot leave a partial game");
        } else {
            assert_eq!(result.unwrap().1, 1);
            assert_eq!(row.version, 1);
            for key in &keys {
                let ttl: i64 = redis::cmd("TTL")
                    .arg(key)
                    .query_async(&mut redis)
                    .await
                    .unwrap();
                assert_eq!(
                    ttl, -1,
                    "failed retention cleanup must keep its confirmed receipt"
                );
            }
            let healthy = RedisStore::connect(&url)
                .await
                .unwrap()
                .with_recordings(Arc::new(PgArchive { uow: db }));
            healthy
                .complete_recording_delivery(&fence.match_id, recording, 1)
                .await
                .unwrap();
            let ttl: i64 = redis::cmd("TTL")
                .arg(&keys[0])
                .query_async(&mut redis)
                .await
                .unwrap();
            assert!(ttl > 0);
        }
        let _: () = redis::cmd("DEL")
            .arg(&fence.key)
            .query_async(&mut redis)
            .await
            .unwrap();
    }
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn cutover_rejects_orphan_versions_and_starting_rooms_without_inventing_results() {
    use live_match::RoomStore;
    let (archive, url, mut redis) = fixture().await;
    let store = RedisStore::connect(&url)
        .await
        .unwrap()
        .with_recordings(Arc::new(PgArchive {
            uow: archive.uow.clone(),
        }));
    let gate = store.pause_recording_admission().await.unwrap();
    let floor = repo::recording::retired_through(archive.uow.db())
        .await
        .unwrap();
    let missing = Uuid::new_v4().simple().to_string();
    let key = format!("dm:match:{missing}:ver");
    let _: () = redis::cmd("SET")
        .arg(&key)
        .arg(1)
        .query_async(&mut redis)
        .await
        .unwrap();
    let orphan = store.enable_recording(&gate, floor).await;
    let _: () = redis::cmd("DEL")
        .arg(key)
        .query_async(&mut redis)
        .await
        .unwrap();
    assert!(orphan.is_err());
    let rooms = live_match::RedisRoomStore::connect(&url).await.unwrap();
    let host = Uuid::new_v4().to_string();
    let room = rooms
        .create_room(&host, "Host", "Cutover fixture", None)
        .await
        .unwrap();
    rooms
        .join_room(&room.id, &Uuid::new_v4().to_string(), "Guest", None)
        .await
        .unwrap();
    for seat in 0..2 {
        rooms
            .set_deck(&room.id, seat, Some("fixture-only-unstarted-deck".into()))
            .await
            .unwrap();
        rooms.set_ready(&room.id, seat, true).await.unwrap();
    }
    assert_eq!(
        rooms.get_room(&room.id).await.unwrap().unwrap().phase,
        live_match::RoomPhase::Starting
    );
    assert!(store.enable_recording(&gate, floor).await.is_err());
    rooms.mark_in_game(&room.id, &missing).await.unwrap();
    assert!(store.enable_recording(&gate, floor).await.is_err());
    let blocked = rooms.get_room(&room.id).await.unwrap().unwrap();
    assert_eq!(blocked.phase, live_match::RoomPhase::InGame);
    // Only this fixture's synthetic room is removed, never an operator game.
    let _: () = redis::cmd("DEL")
        .arg(format!("dm:room:{}", room.id))
        .query_async(&mut redis)
        .await
        .unwrap();
    store.enable_recording(&gate, floor).await.unwrap();
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn redis_memory_rejection_keeps_the_prior_version_and_prepared_payload() {
    let (archive, url, mut redis) = fixture().await;
    let (record, registry) = captured(&archive).await;
    let recording = record.recording.as_ref().unwrap().id;
    let db = archive.uow.clone();
    let store = RedisStore::connect(&url)
        .await
        .unwrap()
        .with_recordings(Arc::new(archive));
    let (mid, version) = store.new_match(record).await.unwrap();
    let (record, _) = store.load_match(&mid).await.unwrap().unwrap();
    let (next, _) =
        advance_record(&registry, record, StepOp::Act(engine_core::Action::Pass)).unwrap();
    let before = repo::recording::get(db.db(), recording)
        .await
        .unwrap()
        .unwrap();
    let original: std::collections::HashMap<String, String> = redis::cmd("CONFIG")
        .arg("GET")
        .arg("maxmemory")
        .query_async(&mut redis)
        .await
        .unwrap();
    let _: () = redis::cmd("CONFIG")
        .arg("SET")
        .arg("maxmemory")
        .arg(1)
        .query_async(&mut redis)
        .await
        .unwrap();
    let outcome = store.store_match(&mid, next, version).await;
    let _: () = redis::cmd("CONFIG")
        .arg("SET")
        .arg("maxmemory")
        .arg(&original["maxmemory"])
        .query_async(&mut redis)
        .await
        .unwrap();
    assert!(matches!(outcome, Err(StoreError::PublicationUncertain)));
    let (_, retained) = store.load_match(&mid).await.unwrap().unwrap();
    assert_eq!(retained, version);
    let after = repo::recording::get(db.db(), recording)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(after.head, before.head);
    let row=db.db().query_one_raw(Statement::from_sql_and_values(DatabaseBackend::Postgres,
        "SELECT count(*)::bigint AS count FROM replay_recording_commits WHERE recording_id=$1 AND state='prepared' AND frames IS NOT NULL",
        vec![recording.into()])).await.unwrap().unwrap();
    assert_eq!(row.try_get::<i64>("", "count").unwrap(), 1);
}

struct CrashOnConfirmation {
    inner: PgArchive,
    after: bool,
}

#[async_trait::async_trait]
impl RecordingArchive for CrashOnConfirmation {
    async fn may_cancel(&self, id: Uuid, ticket: i64) -> Result<bool, StoreError> {
        self.inner.may_cancel(id, ticket).await
    }

    async fn prepare(&self, batch: RecordingBatch) -> Result<RecordingReceipt, StoreError> {
        self.inner.prepare(batch).await
    }
    async fn current(&self, id: Uuid) -> Result<Option<ConfirmedRecording>, StoreError> {
        self.inner.current(id).await
    }
    async fn confirm(&self, receipt: &RecordingReceipt) -> Result<ConfirmedRecording, StoreError> {
        if self.after {
            self.inner.confirm(receipt).await?;
        }
        std::process::exit(73)
    }
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis; exits a child process"]
async fn process_restart_finishes_a_captured_game_without_card_rules() {
    if let Ok(path) = std::env::var("TEST_RECORDING_CRASH_FILE") {
        let (archive, url, mut redis) = fixture().await;
        let (mut record, registry) = captured(&archive).await;
        drop(registry);
        let recording = record.recording.as_ref().unwrap().id;
        record.cont.committed.result = Some(engine_core::GameResult::Win { player: 0 });
        let fence = WriteFence {
            key: format!("recording:test-fence:{}", Uuid::new_v4()),
            token: Uuid::new_v4().to_string(),
            match_id: Uuid::new_v4().simple().to_string(),
        };
        let _: () = redis::cmd("SET")
            .arg(&fence.key)
            .arg(&fence.token)
            .query_async(&mut redis)
            .await
            .unwrap();
        std::fs::write(
            path,
            serde_json::to_vec(
                &serde_json::json!({"recording":recording,"match_id":fence.match_id}),
            )
            .unwrap(),
        )
        .unwrap();
        let store = RedisStore::connect(&url)
            .await
            .unwrap()
            .with_recordings(Arc::new(CrashOnConfirmation {
                inner: archive,
                after: std::env::var("TEST_RECORDING_CRASH_AFTER").unwrap() == "true",
            }));
        let _ = store.new_match_guarded(record, &fence).await;
        panic!("the child did not reach its durable crash boundary");
    }
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.scratch/replay_recording_test/process-restart");
    std::fs::create_dir_all(&directory).unwrap();
    for after in [false, true] {
        let file = directory.join(format!("{}.json", Uuid::new_v4()));
        let status = tokio::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--ignored",
                "--exact",
                "recording::tests::process_restart_finishes_a_captured_game_without_card_rules",
                "--test-threads=1",
            ])
            .env("TEST_RECORDING_CRASH_FILE", &file)
            .env("TEST_RECORDING_CRASH_AFTER", after.to_string())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .await
            .unwrap();
        assert_eq!(status.code(), Some(73));
        let saved: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        let id = Uuid::parse_str(saved["recording"].as_str().unwrap()).unwrap();
        let mid = saved["match_id"].as_str().unwrap();
        let mut restarted = application_state().await;
        restarted.registry = Arc::new(engine_core::Registry::new(Vec::new()));
        let before = repo::recording::get(restarted.uow.db(), id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(before.state, if after { "pending" } else { "active" });
        tokio::time::sleep(std::time::Duration::from_secs(31)).await;
        let mut cursor = WorkerCursor::default();
        let (_, _, mut redis) = fixture().await;
        for _ in 0..100 {
            process_once(&restarted, &mut cursor).await;
            let remains: bool = redis::cmd("EXISTS")
                .arg(format!("dm:replay:receipt:{mid}"))
                .query_async(&mut redis)
                .await
                .unwrap();
            if !remains && restarted.uow.replay_repo().get(id).await.unwrap().is_some() {
                break;
            }
        }
        let replay = restarted.uow.replay_repo().get(id).await.unwrap().unwrap();
        assert_eq!(replay.winner, Some(0));
        assert!(!replay.data["frames"].as_array().unwrap().is_empty());
        let remains: bool = redis::cmd("EXISTS")
            .arg(format!("dm:replay:receipt:{mid}"))
            .query_async(&mut redis)
            .await
            .unwrap();
        assert!(
            !remains,
            "the worker must acknowledge this receipt before a player reload"
        );
        let (_, version) = restarted
            .match_store
            .load_match(mid)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            version, 1,
            "recovery is metadata, never another player input"
        );
    }
}

struct PendingTerminal {
    store: Arc<RedisStore>,
    rooms: Arc<live_match::RedisRoomStore>,
    room: live_match::Room,
    recording: Uuid,
    match_id: String,
    version: u64,
    members: [String; 2],
}

async fn pending_terminal() -> PendingTerminal {
    use live_match::RoomStore;
    let (archive, url, mut redis) = fixture().await;
    let (record, registry, rooms, room, members) = online_record(&archive, &url).await;
    drop(registry);
    let recording = record.recording.as_ref().unwrap().id;
    let store = Arc::new(
        RedisStore::connect(&url)
            .await
            .unwrap()
            .with_recordings(Arc::new(archive)),
    );
    let (mid, initial) = store.new_match(record).await.unwrap();
    rooms.mark_in_game(&room.id, &mid).await.unwrap();
    let room = rooms.request_finish(&room.id, 1).await.unwrap().unwrap();
    store
        .complete_recording_delivery(&mid, recording, initial)
        .await
        .unwrap();
    let remains: bool = redis::cmd("EXISTS")
        .arg(format!("dm:replay:receipt:{mid}"))
        .query_async(&mut redis)
        .await
        .unwrap();
    assert!(
        !remains,
        "a previous nonterminal receipt must not block the accepted finish"
    );
    let (mut record, version) = store.load_match(&mid).await.unwrap().unwrap();
    record.cont.committed.result = Some(engine_core::GameResult::Win { player: 1 });
    let version = store.store_match(&mid, record, version).await.unwrap();
    PendingTerminal {
        store,
        rooms,
        room,
        recording,
        match_id: mid,
        version,
        members,
    }
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn terminal_cleanup_failures_retain_the_finish_intent_until_retry() {
    use live_match::RoomStore;
    for fault in ["expire", "zrem", "index-type"] {
        let terminal = pending_terminal().await;
        let (_, url, mut redis) = fixture().await;
        let username = format!("finish-fixture-{}", Uuid::new_v4());
        let backup = format!("recording:deadline-backup:{}", Uuid::new_v4());
        let limited = if fault == "index-type" {
            let _: () = redis::cmd("RENAME")
                .arg("dm:forfeit:deadlines")
                .arg(&backup)
                .query_async(&mut redis)
                .await
                .unwrap();
            let _: () = redis::cmd("LPUSH")
                .arg("dm:forfeit:deadlines")
                .arg("wrongtype")
                .query_async(&mut redis)
                .await
                .unwrap();
            live_match::RedisRoomStore::connect(&url).await.unwrap()
        } else {
            let _: () = redis::cmd("ACL")
                .arg("SETUSER")
                .arg(&username)
                .arg("on")
                .arg(">finish-fixture-only-password")
                .arg("~*")
                .arg("+@all")
                .arg(format!("-{fault}"))
                .query_async(&mut redis)
                .await
                .unwrap();
            let mut restricted = reqwest::Url::parse(&url).unwrap();
            restricted.set_username(&username).unwrap();
            restricted
                .set_password(Some("finish-fixture-only-password"))
                .unwrap();
            live_match::RedisRoomStore::connect(restricted.as_str())
                .await
                .unwrap()
        };
        let result = limited.complete_finish(&terminal.room).await;
        drop(limited);
        let retained = terminal
            .rooms
            .get_room(&terminal.room.id)
            .await
            .unwrap()
            .unwrap()
            .pending_winner;
        if fault == "index-type" {
            let _: () = redis::pipe()
                .atomic()
                .del("dm:forfeit:deadlines")
                .ignore()
                .cmd("RENAME")
                .arg(&backup)
                .arg("dm:forfeit:deadlines")
                .ignore()
                .query_async(&mut redis)
                .await
                .unwrap();
        } else {
            let _: i64 = redis::cmd("ACL")
                .arg("DELUSER")
                .arg(username)
                .query_async(&mut redis)
                .await
                .unwrap();
        }
        assert!(result.is_err());
        assert_eq!(
            retained,
            Some(1),
            "{fault} must not destroy the finish responsibility"
        );
        terminal
            .rooms
            .complete_finish(&terminal.room)
            .await
            .unwrap();
        terminal
            .store
            .complete_recording_delivery(&terminal.match_id, terminal.recording, terminal.version)
            .await
            .unwrap();
        for key in [
            format!("dm:room:{}", terminal.room.id),
            format!("dm:match:{}", terminal.match_id),
            format!("dm:match:{}:ver", terminal.match_id),
        ] {
            let ttl: i64 = redis::cmd("TTL")
                .arg(key)
                .query_async(&mut redis)
                .await
                .unwrap();
            assert!(ttl > 0, "cleanup retry must restore bounded retention");
        }
        let (record, version) = terminal
            .store
            .load_match(&terminal.match_id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(version, terminal.version);
        assert_eq!(
            record.cont.committed.result,
            Some(engine_core::GameResult::Win { player: 1 })
        );
    }
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn terminal_ack_keeps_responsibility_when_erasure_wins_before_room_cleanup() {
    use live_match::RoomStore;
    let terminal = pending_terminal().await;
    let (archive, _, mut redis) = fixture().await;
    terminal
        .store
        .complete_recording_delivery(&terminal.match_id, terminal.recording, terminal.version)
        .await
        .unwrap();
    let remains: bool = redis::cmd("EXISTS")
        .arg(format!("dm:replay:receipt:{}", terminal.match_id))
        .query_async(&mut redis)
        .await
        .unwrap();
    assert!(
        remains,
        "all terminal ACK callers must retain responsibility while the room has a pending finish"
    );
    assert!(
        terminal
            .rooms
            .begin_account_erasure(&terminal.members[0])
            .await
            .unwrap()
    );
    terminal
        .rooms
        .erase_account_data(&terminal.members[0])
        .await
        .unwrap();
    terminal
        .store
        .erase_owner(&terminal.members[0])
        .await
        .unwrap();
    repo::erasure::erase_user(
        archive.uow.db(),
        Uuid::parse_str(&terminal.members[0]).unwrap(),
    )
    .await
    .unwrap();
    let state = application_state().await;
    let mut cursor = WorkerCursor::default();
    for _ in 0..50 {
        let receipts = terminal
            .store
            .recording_receipts(cursor.receipts)
            .await
            .unwrap();
        cursor.receipts = receipts.0;
        for receipt in receipts.1 {
            if receipt.recording_id == terminal.recording {
                recover_receipt(&state, &receipt).await.unwrap();
            }
        }
        if cursor.receipts == 0 {
            break;
        }
    }
    terminal
        .rooms
        .complete_finish(&terminal.room)
        .await
        .unwrap();
    for key in [
        format!("dm:match:{}", terminal.match_id),
        format!("dm:match:{}:ver", terminal.match_id),
    ] {
        let ttl: i64 = redis::cmd("TTL")
            .arg(key)
            .query_async(&mut redis)
            .await
            .unwrap();
        assert!(
            ttl > 0,
            "erasure and late room cleanup must not leave a permanent match"
        );
    }
    let (record, version) = terminal
        .store
        .load_match(&terminal.match_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(version, terminal.version);
    assert_eq!(
        record.cont.committed.result,
        Some(engine_core::GameResult::Win { player: 1 })
    );
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn forfeit_scan_is_bounded_and_reaches_due_games_past_pending_finishes() {
    use live_match::RoomStore;
    fn calls(info: &str) -> u64 {
        info.lines()
            .filter(|line| {
                line.starts_with("cmdstat_evalsha:") || line.starts_with("cmdstat_eval:")
            })
            .filter_map(|line| {
                line.split("calls=")
                    .nth(1)?
                    .split(',')
                    .next()?
                    .parse::<u64>()
                    .ok()
            })
            .sum()
    }
    let (archive, url, mut redis) = fixture().await;
    let (record, registry, rooms, room, _members) = online_record(&archive, &url).await;
    let recording = record.recording.as_ref().unwrap().id;
    let store = Arc::new(
        RedisStore::connect(&url)
            .await
            .unwrap()
            .with_recordings(Arc::new(archive)),
    );
    let (mid, version) = store.new_match(record).await.unwrap();
    rooms.mark_in_game(&room.id, &mid).await.unwrap();
    store
        .complete_recording_delivery(&mid, recording, version)
        .await
        .unwrap();
    rooms
        .mark_disconnected(&room.id, 0, live_match::epoch_ms())
        .await
        .unwrap();
    let ids: Vec<String> = (0..300)
        .map(|_| Uuid::new_v4().simple().to_string())
        .collect();
    let keys: Vec<String> = ids.iter().map(|id| format!("dm:room:{id}")).collect();
    let mut pipe = redis::pipe();
    for (id, key) in ids.iter().zip(&keys) {
        pipe.cmd("HSET")
            .arg(key)
            .arg("status")
            .arg("finished")
            .arg("pending_winner")
            .arg(1)
            .ignore()
            .cmd("ZADD")
            .arg("dm:forfeit:deadlines")
            .arg(0)
            .arg(id)
            .ignore();
    }
    let _: () = pipe.query_async(&mut redis).await.unwrap();
    let before: String = redis::cmd("INFO")
        .arg("commandstats")
        .query_async(&mut redis)
        .await
        .unwrap();
    let first = rooms
        .claim_due_forfeits(live_match::epoch_ms())
        .await
        .unwrap();
    let after: String = redis::cmd("INFO")
        .arg("commandstats")
        .query_async(&mut redis)
        .await
        .unwrap();
    let commands = calls(&after) - calls(&before);
    let mut found = first.iter().any(|(claimed, _)| claimed.id == room.id);
    for _ in 0..100 {
        if found {
            break;
        }
        found = rooms
            .claim_due_forfeits(live_match::epoch_ms())
            .await
            .unwrap()
            .iter()
            .any(|(claimed, _)| claimed.id == room.id);
    }
    let _: () = redis::pipe()
        .atomic()
        .del(&keys)
        .ignore()
        .cmd("ZREM")
        .arg("dm:forfeit:deadlines")
        .arg(&ids)
        .ignore()
        .query_async(&mut redis)
        .await
        .unwrap();
    assert!(
        commands < 128,
        "one tick scanned the entire pending backlog: {commands} Lua calls"
    );
    assert!(
        found,
        "pending finish entries must not starve a new due game"
    );
    let service = live_match::LiveService::new(
        rooms,
        store.clone(),
        Arc::new(live_match::MemBus::new()),
        Arc::new(registry),
    );
    service.forfeit_due(live_match::epoch_ms()).await.unwrap();
    let (record, after) = store.load_match(&mid).await.unwrap().unwrap();
    assert_eq!(after, version + 1);
    assert_eq!(
        record.cont.committed.result,
        Some(engine_core::GameResult::Win { player: 1 })
    );
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn reported_corpus_capture_matches_legacy_and_bounds_rewritten_history() {
    let (archive, url, _) = fixture().await;
    let corpus: serde_json::Value = serde_json::from_str(include_str!(
        "../../../match-ai/fixtures/reported-expert-game.json"
    ))
    .unwrap();
    let deck = |key: &str| {
        let cards = |part: &str| {
            let mut counts = std::collections::BTreeMap::<String, u32>::new();
            for id in corpus[key][part].as_array().unwrap() {
                *counts.entry(id.as_str().unwrap().into()).or_default() += 1;
            }
            counts
                .into_iter()
                .map(|(number, count)| deck_codec::Card {
                    number,
                    count,
                    parallel_id: 0,
                })
                .collect()
        };
        deck_codec::Deck {
            name: "Reported corpus".into(),
            language: "en".into(),
            icon: None,
            digi_eggs: cards("eggs"),
            deck: cards("main"),
            sideboard: Vec::new(),
        }
    };
    let decks = [deck("deck_a"), deck("deck_b")];
    let registry = engine_core::card_registry();
    let owner = member(&archive, "Corpus fixture").await;
    let origin = MatchOrigin {
        deck_a: deck_codec::encode(&decks[0]).unwrap(),
        deck_b: deck_codec::encode(&decks[1]).unwrap(),
        first: corpus["first"].as_u64().unwrap() as usize,
        seed: corpus["seed"].as_u64().unwrap(),
        manual_breeding_skip: corpus["manual_breeding_skip"].as_bool().unwrap(),
        bot: None,
        playground: false,
        owner: Some(owner.to_string()),
    };
    let opening = |mode, recording| {
        let (mut cont, mut projection) = run_step_with(
            &registry,
            EngineInput::Begin {
                d0: live_match::to_engine_deck(&decks[0]),
                d1: live_match::to_engine_deck(&decks[1]),
                first: origin.first,
                seed: origin.seed,
            },
            mode,
        )
        .unwrap();
        cont.committed.manual_breeding_skip = origin.manual_breeding_skip;
        record_opening(&registry, cont, &mut projection, origin.clone(), recording).unwrap()
    };
    let recorded = opening(
        FrameProjection::Recorded,
        Some(live_match::Recording::new(std::array::from_fn(|_| {
            live_match::SeatIdentity {
                token: owner.to_string(),
                display_name: "Corpus fixture".into(),
            }
        }))),
    );
    let recording = recorded.recording.as_ref().unwrap().id;
    let mut legacy = opening(FrameProjection::PerSeat, None);
    let db = archive.uow.clone();
    let store = RedisStore::connect(&url)
        .await
        .unwrap()
        .with_recordings(Arc::new(archive));
    let (mid, _) = store.new_match(recorded).await.unwrap();
    let mut redis_bytes = 0usize;
    let mut legacy_bytes = 0usize;
    let mut maximum_extra = 0usize;
    let mut captured_seconds = 0.0;
    let mut legacy_seconds = 0.0;
    for input in corpus["inputs"].as_array().unwrap() {
        let op = if let Some(action) = input.get("Act") {
            StepOp::Act(serde_json::from_value(action.clone()).unwrap())
        } else {
            StepOp::Resume(serde_json::from_value(input["Resume"].clone()).unwrap())
        };
        let start = std::time::Instant::now();
        let (next, baseline) = advance_record(&registry, legacy, op.clone()).unwrap();
        legacy_seconds += start.elapsed().as_secs_f64();
        legacy = next;
        let (record, version) = store.load_match(&mid).await.unwrap().unwrap();
        let start = std::time::Instant::now();
        let (record, projection) = advance_record(&registry, record, op).unwrap();
        captured_seconds += start.elapsed().as_secs_f64();
        assert_eq!(
            serde_json::to_value(&projection.output).unwrap(),
            serde_json::to_value(&baseline.output).unwrap()
        );
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(&projection.views[seat].view).unwrap(),
                serde_json::to_value(&baseline.views[seat].view).unwrap()
            );
            assert_eq!(
                projection.views[seat].card_ids,
                baseline.views[seat].card_ids
            );
            assert_eq!(
                projection.views[seat].board_card_ids,
                baseline.views[seat].board_card_ids
            );
        }
        store.store_match(&mid, record, version).await.unwrap();
        let (saved, _) = store.load_match(&mid).await.unwrap().unwrap();
        let bytes = serde_json::to_vec(&saved).unwrap().len();
        let baseline_bytes = serde_json::to_vec(&legacy).unwrap().len();
        redis_bytes += bytes;
        legacy_bytes += baseline_bytes;
        maximum_extra = maximum_extra.max(bytes.saturating_sub(baseline_bytes));
    }
    assert_eq!(
        legacy.cont.committed.result,
        Some(engine_core::GameResult::Win { player: 1 })
    );
    let start = std::time::Instant::now();
    let reference = live_match::materialize_replay(&registry, &legacy, None).unwrap();
    let legacy_finalize_seconds = start.elapsed().as_secs_f64();
    let captured = repo::recording::captured_terminal(db.db(), recording)
        .await
        .unwrap();
    let start = std::time::Instant::now();
    let frozen = assemble_captured(captured).unwrap();
    let assembly_seconds = start.elapsed().as_secs_f64();
    assert_eq!(
        frozen.data["frames"],
        serde_json::to_value(&reference.frames).unwrap()
    );
    assert!(
        maximum_extra < 1024,
        "a recording cursor must not rewrite its accumulated boards into Redis"
    );
    let payload=db.db().query_one_raw(Statement::from_sql_and_values(DatabaseBackend::Postgres,
        "SELECT COALESCE(sum(payload_bytes),0)::bigint AS bytes,count(*)::bigint AS batches FROM replay_recording_commits WHERE recording_id=$1",
        vec![recording.into()])).await.unwrap().unwrap();
    let report = serde_json::json!({
        "profile":"debug, sequential reported-game component probe; not a capacity estimate",
        "inputs":corpus["inputs"].as_array().unwrap().len(),"frames":reference.frames.len(),
        "redis_blob_bytes_total":redis_bytes,"legacy_blob_bytes_total":legacy_bytes,"max_extra_blob_bytes":maximum_extra,
        "private_frame_bytes":payload.try_get::<i64>("","bytes").unwrap(),"private_batches":payload.try_get::<i64>("","batches").unwrap(),
        "frozen_json_bytes":serde_json::to_vec(&frozen.data).unwrap().len(),
        "captured_step_seconds":captured_seconds,"legacy_step_seconds":legacy_seconds,
        "captured_assembly_seconds":assembly_seconds,"legacy_finalize_seconds":legacy_finalize_seconds,
    });
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.scratch/replay_recording_test");
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(
        directory.join("reported-corpus-byte-probe.json"),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn independent_instances_cannot_publish_a_stale_prepared_step() {
    let (archive, url, _) = fixture().await;
    let (record, registry) = captured(&archive).await;
    let recording = record.recording.as_ref().unwrap().id;
    let db = archive.uow.clone();
    let first = RedisStore::connect(&url)
        .await
        .unwrap()
        .with_recordings(Arc::new(archive));
    let (mid, version) = first.new_match(record).await.unwrap();
    let (before, _) = first.load_match(&mid).await.unwrap().unwrap();
    let (next, _) = advance_record(
        &registry,
        before.clone(),
        StepOp::Act(engine_core::Action::Pass),
    )
    .unwrap();
    let (prepared, waiting) = tokio::sync::oneshot::channel();
    let (release, held) = tokio::sync::oneshot::channel();
    let (archive, _, _) = fixture().await;
    let second = RedisStore::connect(&url)
        .await
        .unwrap()
        .with_recordings(Arc::new(HoldPreparation {
            inner: archive,
            prepared: tokio::sync::Mutex::new(Some(prepared)),
            release: tokio::sync::Mutex::new(Some(held)),
        }));
    let stale_mid = mid.clone();
    let stale_next = next.clone();
    let losing =
        tokio::spawn(async move { second.store_match(&stale_mid, stale_next, version).await });
    let candidate = waiting.await.unwrap();
    let accepted = first.store_match(&mid, next, version).await.unwrap();
    release.send(()).unwrap();
    assert!(
        matches!(losing.await.unwrap(),Err(StoreError::Conflict{expected,found}) if expected==version && found==accepted)
    );
    let (saved, after) = first.load_match(&mid).await.unwrap().unwrap();
    assert_eq!(after, version + 1);
    assert_eq!(saved.inputs.len(), before.inputs.len() + 1);
    let header = repo::recording::get(db.db(), recording)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(header.head, saved.recording.unwrap().head);
    assert_ne!(header.head, Some(candidate.commit_id));
    assert_eq!(header.next_seq, saved.next_seq as i32);
    let loser = repo::recording::get_commit(db.db(), candidate.commit_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(loser.state, "prepared");
    assert!(db.replay_repo().get(recording).await.unwrap().is_none());
}

async fn retirement_request(
    state: &crate::state::AppState,
    row: &repo::recording::Recording,
) -> live_match::RecordingRetirement {
    let through = repo::recording::freeze_retirement(state.uow.db(), row.id, row.head, row.version)
        .await
        .unwrap()
        .unwrap();
    let head = if let Some(id) = row.head {
        repo::recording::get_commit(state.uow.db(), id)
            .await
            .unwrap()
    } else {
        None
    };
    live_match::RecordingRetirement {
        match_id: row.match_id.clone(),
        room_id: row.room_id.clone(),
        generation: row.id,
        head: row.head,
        version: row.version as u64,
        next_seq: row.next_seq as u32,
        result: row
            .result
            .clone()
            .map(serde_json::from_value)
            .transpose()
            .unwrap(),
        through,
        head_ticket: head.as_ref().map(|commit| commit.ticket),
        head_hash: head.map(|commit| commit.payload_hash),
    }
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn gc_waits_for_an_older_healthy_prepare_without_revoking_it() {
    let state = application_state().await;
    let (archive, url, mut redis) = fixture().await;
    let (old, registry) = captured(&archive).await;
    drop(registry);
    let (prepared, waiting) = tokio::sync::oneshot::channel();
    let (release, held) = tokio::sync::oneshot::channel();
    let second = RedisStore::connect(&url)
        .await
        .unwrap()
        .with_recordings(Arc::new(HoldPreparation {
            inner: archive,
            prepared: tokio::sync::Mutex::new(Some(prepared)),
            release: tokio::sync::Mutex::new(Some(held)),
        }));
    let healthy = tokio::spawn(async move { second.new_match(old).await });
    let earlier = waiting.await.unwrap();
    let (archive, _, _) = fixture().await;
    let (record, registry) = captured(&archive).await;
    drop(registry);
    let id = record.recording.as_ref().unwrap().id;
    let (mid, _) = state.match_store.new_match(record).await.unwrap();
    let row = repo::recording::get(state.uow.db(), id)
        .await
        .unwrap()
        .unwrap();
    let head = repo::recording::get_commit(state.uow.db(), row.head.unwrap())
        .await
        .unwrap()
        .unwrap();
    assert!(head.ticket > earlier.ticket);
    assert!(
        !repo::recording::may_cancel(state.uow.db(), head.id, head.ticket)
            .await
            .unwrap()
    );
    for key in [format!("dm:match:{mid}"), format!("dm:match:{mid}:ver")] {
        let _: i64 = redis::cmd("PEXPIRE")
            .arg(key)
            .arg(1)
            .query_async(&mut redis)
            .await
            .unwrap();
    }
    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    maintain_recording(&state, row.clone()).await.unwrap();
    assert_eq!(
        repo::recording::get(state.uow.db(), id)
            .await
            .unwrap()
            .unwrap()
            .state,
        "active"
    );
    release.send(()).unwrap();
    let (healthy_id, _) = healthy.await.unwrap().unwrap();
    assert!(
        state
            .match_store
            .load_match(&healthy_id)
            .await
            .unwrap()
            .is_some()
    );
    maintain_recording(&state, row).await.unwrap();
    assert_eq!(
        repo::recording::get(state.uow.db(), id)
            .await
            .unwrap()
            .unwrap()
            .state,
        "unavailable"
    );
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn gc_fences_delayed_creations_and_recovers_a_lost_retirement_reply() {
    for publish_first in [false, true] {
        let state = application_state().await;
        let (archive, url, _) = fixture().await;
        let (record, registry) = captured(&archive).await;
        drop(registry);
        let id = record.recording.as_ref().unwrap().id;
        let (prepared, waiting) = tokio::sync::oneshot::channel();
        let (release, held) = tokio::sync::oneshot::channel();
        let store = RedisStore::connect(&url)
            .await
            .unwrap()
            .with_recordings(Arc::new(HoldPreparation {
                inner: archive,
                prepared: tokio::sync::Mutex::new(Some(prepared)),
                release: tokio::sync::Mutex::new(Some(held)),
            }));
        let producer = tokio::spawn(async move { store.new_match(record).await });
        let receipt = waiting.await.unwrap();
        let row = repo::recording::get(state.uow.db(), id)
            .await
            .unwrap()
            .unwrap();
        let request = retirement_request(&state, &row).await;
        if publish_first {
            release.send(()).unwrap();
            let (mid, ver) = producer.await.unwrap().unwrap();
            assert!(
                state
                    .match_store
                    .retire_recording(&request)
                    .await
                    .unwrap()
                    .is_none()
            );
            repo::recording::finish_retirement(state.uow.db(), id, row.head, row.version, None)
                .await
                .unwrap();
            assert_eq!(
                state.match_store.load_match(&mid).await.unwrap().unwrap().1,
                ver
            );
        } else {
            let proof = state
                .match_store
                .retire_recording(&request)
                .await
                .unwrap()
                .unwrap();
            assert!(proof.through >= receipt.ticket);
            // A lost reply must leave the PG payload available for another worker.
            assert_eq!(
                repo::recording::get(state.uow.db(), id)
                    .await
                    .unwrap()
                    .unwrap()
                    .state,
                "retiring"
            );
            assert!(
                repo::recording::get_commit(state.uow.db(), receipt.commit_id)
                    .await
                    .unwrap()
                    .unwrap()
                    .frames
                    .is_some()
            );
            release.send(()).unwrap();
            assert!(matches!(
                producer.await.unwrap(),
                Err(StoreError::RecordingUnavailable)
            ));
            let row = repo::recording::get(state.uow.db(), id)
                .await
                .unwrap()
                .unwrap();
            maintain_recording(&state, row).await.unwrap();
            assert_eq!(
                repo::recording::get(state.uow.db(), id)
                    .await
                    .unwrap()
                    .unwrap()
                    .state,
                "unavailable"
            );
            assert!(
                repo::recording::get_commit(state.uow.db(), receipt.commit_id)
                    .await
                    .unwrap()
                    .is_none()
            );
        }
    }
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn gc_compacts_unavailable_frames_but_keeps_results_and_outstanding_ack_proof() {
    use live_match::RoomStore;
    let terminal = pending_terminal().await;
    terminal
        .rooms
        .complete_finish(&terminal.room)
        .await
        .unwrap();
    let state = application_state().await;
    let row = repo::recording::get(state.uow.db(), terminal.recording)
        .await
        .unwrap()
        .unwrap();
    state.uow.db().execute_raw(Statement::from_sql_and_values(DatabaseBackend::Postgres,
        "UPDATE replay_recording_commits SET payload_hash=repeat('0',64) WHERE id=(SELECT id FROM replay_recording_commits WHERE recording_id=$1 AND jsonb_array_length(frames)>0 ORDER BY ticket LIMIT 1)",vec![row.id.into()])).await.unwrap();
    assert!(matches!(
        repo::recording::captured_terminal(state.uow.db(), row.id).await,
        Err(repo::RepoError::InvalidReplay(_))
    ));
    repo::recording::mark_unavailable(state.uow.db(), row.id, row.head, row.version)
        .await
        .unwrap();
    let unavailable = repo::recording::get(state.uow.db(), row.id)
        .await
        .unwrap()
        .unwrap();
    maintain_recording(&state, unavailable.clone())
        .await
        .unwrap();
    let after = repo::recording::get(state.uow.db(), row.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(after.result, row.result);
    assert_eq!(after.finished_at, row.finished_at);
    let head = repo::recording::get_commit(state.uow.db(), row.head.unwrap())
        .await
        .unwrap()
        .unwrap();
    assert!(head.frames.is_none());
    terminal
        .store
        .complete_recording_delivery(&terminal.match_id, terminal.recording, terminal.version)
        .await
        .unwrap();
    maintain_recording(&state, after).await.unwrap();
    assert!(
        repo::recording::get_commit(state.uow.db(), row.head.unwrap())
            .await
            .unwrap()
            .is_none()
    );
    let (record, version) = terminal
        .store
        .load_match(&terminal.match_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(version, terminal.version);
    assert_eq!(
        record.cont.committed.result,
        Some(engine_core::GameResult::Win { player: 1 })
    );
    assert!(state.uow.replay_repo().get(row.id).await.unwrap().is_none());
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn gc_keeps_capture_when_a_room_still_owns_a_missing_runtime_match() {
    use live_match::RoomStore;
    let state = application_state().await;
    let (archive, url, mut redis) = fixture().await;
    let (record, registry, rooms, room, _) = online_record(&archive, &url).await;
    drop(registry);
    let id = record.recording.as_ref().unwrap().id;
    let (mid, version) = state.match_store.new_match(record).await.unwrap();
    rooms.mark_in_game(&room.id, &mid).await.unwrap();
    state
        .match_store
        .complete_recording_delivery(&mid, id, version)
        .await
        .unwrap();
    for key in [format!("dm:match:{mid}"), format!("dm:match:{mid}:ver")] {
        let _: i64 = redis::cmd("PEXPIRE")
            .arg(key)
            .arg(1)
            .query_async(&mut redis)
            .await
            .unwrap();
    }
    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    let row = repo::recording::get(state.uow.db(), id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.room_id.as_deref(), Some(room.id.as_str()));
    rooms
        .mark_disconnected(&room.id, 0, live_match::epoch_ms())
        .await
        .unwrap();
    assert_eq!(
        state
            .live
            .forfeit_due(live_match::epoch_ms())
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        rooms.get_room(&room.id).await.unwrap().unwrap().phase,
        live_match::RoomPhase::InGame
    );
    maintain_recording(&state, row.clone()).await.unwrap();
    assert_eq!(
        repo::recording::get(state.uow.db(), id)
            .await
            .unwrap()
            .unwrap()
            .state,
        "active"
    );
    assert!(
        repo::recording::get_commit(state.uow.db(), row.head.unwrap())
            .await
            .unwrap()
            .unwrap()
            .frames
            .is_some()
    );
    rooms.mark_finished(&room.id).await.unwrap();
    maintain_recording(&state, row.clone()).await.unwrap();
    assert_eq!(
        repo::recording::get(state.uow.db(), id)
            .await
            .unwrap()
            .unwrap()
            .state,
        "active"
    );
    let _: () = redis::cmd("DEL")
        .arg(format!("dm:room:{}", room.id))
        .query_async(&mut redis)
        .await
        .unwrap();
    maintain_recording(&state, row).await.unwrap();
    assert_eq!(
        repo::recording::get(state.uow.db(), id)
            .await
            .unwrap()
            .unwrap()
            .state,
        "unavailable"
    );
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn gc_preserves_payload_on_terminal_conflict_or_partial_runtime_keys() {
    use live_match::RoomStore;
    let terminal = pending_terminal().await;
    terminal
        .rooms
        .complete_finish(&terminal.room)
        .await
        .unwrap();
    let state = application_state().await;
    let (_, _, mut redis) = fixture().await;
    let row = repo::recording::get(state.uow.db(), terminal.recording)
        .await
        .unwrap()
        .unwrap();
    repo::recording::mark_unavailable(state.uow.db(), row.id, row.head, row.version)
        .await
        .unwrap();
    let row = repo::recording::get(state.uow.db(), row.id)
        .await
        .unwrap()
        .unwrap();
    let key = format!("dm:match:{}", terminal.match_id);
    let ver = format!("{key}:ver");
    let original: String = redis::cmd("GET")
        .arg(&key)
        .query_async(&mut redis)
        .await
        .unwrap();
    let mut conflict: MatchRecord = serde_json::from_str(&original).unwrap();
    conflict.cont.committed.result = Some(engine_core::GameResult::Draw);
    let _: () = redis::cmd("SET")
        .arg(&key)
        .arg(serde_json::to_string(&conflict).unwrap())
        .query_async(&mut redis)
        .await
        .unwrap();
    maintain_recording(&state, row.clone()).await.unwrap();
    assert!(
        repo::recording::get_commit(state.uow.db(), row.head.unwrap())
            .await
            .unwrap()
            .unwrap()
            .frames
            .is_some()
    );
    let _: () = redis::cmd("SET")
        .arg(&key)
        .arg(original)
        .query_async(&mut redis)
        .await
        .unwrap();
    let _: () = redis::cmd("DEL")
        .arg(&ver)
        .query_async(&mut redis)
        .await
        .unwrap();
    maintain_recording(&state, row.clone()).await.unwrap();
    assert!(
        repo::recording::get_commit(state.uow.db(), row.head.unwrap())
            .await
            .unwrap()
            .unwrap()
            .frames
            .is_some()
    );
    let _: () = redis::cmd("SET")
        .arg(&ver)
        .arg(terminal.version)
        .query_async(&mut redis)
        .await
        .unwrap();
    let head = row.head.unwrap();
    maintain_recording(&state, row).await.unwrap();
    assert!(
        repo::recording::get_commit(state.uow.db(), head)
            .await
            .unwrap()
            .unwrap()
            .frames
            .is_none()
    );
    terminal
        .store
        .complete_recording_delivery(&terminal.match_id, terminal.recording, terminal.version)
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "requires explicitly owned isolated Postgres and Redis"]
async fn gc_rechecks_shared_erasure_flags_after_its_frozen_snapshot() {
    use live_match::RoomStore;
    let terminal = pending_terminal().await;
    terminal
        .rooms
        .complete_finish(&terminal.room)
        .await
        .unwrap();
    let state = application_state().await;
    let row = repo::recording::get(state.uow.db(), terminal.recording)
        .await
        .unwrap()
        .unwrap();
    repo::recording::mark_unavailable(state.uow.db(), row.id, row.head, row.version)
        .await
        .unwrap();
    let row = repo::recording::get(state.uow.db(), row.id)
        .await
        .unwrap()
        .unwrap();
    let request = retirement_request(&state, &row).await;
    assert!(
        terminal
            .rooms
            .begin_account_erasure(&terminal.members[0])
            .await
            .unwrap()
    );
    terminal
        .rooms
        .erase_account_data(&terminal.members[0])
        .await
        .unwrap();
    terminal
        .store
        .erase_owner(&terminal.members[0])
        .await
        .unwrap();
    repo::erasure::erase_user(
        state.uow.db(),
        Uuid::parse_str(&terminal.members[0]).unwrap(),
    )
    .await
    .unwrap();
    let proof = state
        .match_store
        .retire_recording(&request)
        .await
        .unwrap()
        .unwrap();
    repo::recording::finish_retirement(
        state.uow.db(),
        row.id,
        row.head,
        row.version,
        Some((proof.through, proof.keep_head)),
    )
    .await
    .unwrap();
    let after = repo::recording::get(state.uow.db(), row.id)
        .await
        .unwrap()
        .unwrap();
    assert!(after.player0_deleted);
    assert!(after.player0_user_id.is_none());
    assert!(after.player0_name.is_empty());
    assert_eq!(after.player1_user_id, row.player1_user_id);
    assert_eq!(after.result, row.result);
    assert_eq!(after.finished_at, row.finished_at);
    terminal
        .store
        .complete_recording_delivery(&terminal.match_id, terminal.recording, terminal.version)
        .await
        .unwrap();
}
