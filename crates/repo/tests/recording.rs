use sea_orm::{
    ConnectionTrait, Database, DatabaseBackend, DatabaseConnection, Statement, TransactionTrait,
};
use serde_json::{Value, json};
use uuid::Uuid;

use repo::recording::{self, NewCommit, NewRecording};

async fn fixture() -> DatabaseConnection {
    let project = std::env::var("TEST_REPLAY_PROJECT").expect("explicit isolated fixture required");
    assert!(project.starts_with("diginexus-load-") && project.len() == 25);
    let url =
        std::env::var("TEST_REPLAY_DATABASE_URL").expect("explicit isolated database required");
    let db = Database::connect(url).await.unwrap();
    let owner = db
        .query_one_raw(Statement::from_string(
            DatabaseBackend::Postgres,
            "SELECT project FROM replay_test_fixture_owner WHERE id=1",
        ))
        .await
        .unwrap()
        .expect("refusing a database without an isolated-fixture owner");
    assert_eq!(owner.try_get::<String>("", "project").unwrap(), project);
    db
}

async fn user(db: &DatabaseConnection, name: &str) -> Uuid {
    let id = Uuid::new_v4();
    db.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "INSERT INTO users (id,email,password_hash,display_name,email_verified,created_at,updated_at) VALUES ($1,$2,'test-only-no-login',$3,true,CURRENT_TIMESTAMP,CURRENT_TIMESTAMP)",
        vec![id.into(),format!("{id}@example.test").into(),name.into()],
    )).await.unwrap();
    id
}

fn descriptor(id: Uuid, owners: [Option<Uuid>; 2], local: bool) -> NewRecording {
    let code = deck_codec::encode(&deck_codec::Deck {
        name: "Private deck name".into(),
        language: "en".into(),
        icon: None,
        digi_eggs: Vec::new(),
        sideboard: Vec::new(),
        deck: vec![deck_codec::Card {
            number: "ST1-03".into(),
            count: 4,
            parallel_id: 0,
        }],
    })
    .unwrap();
    NewRecording {
        id,
        match_id: Uuid::new_v4().simple().to_string(),
        room_id: None,
        origin: json!({"deck_a":code,"deck_b":code,"first":0,"seed":123,
            "owner":if local {owners[0].map(|id|id.to_string())} else {None},
            "bot":if local {json!({"seat":1,"difficulty":3})} else {Value::Null}}),
        owners,
        names: ["First".into(), "Second".into()],
    }
}

fn candidate(recording: Uuid, expected: i64, parent: Option<Uuid>, seq: i32) -> NewCommit {
    NewCommit {
        blob_sha256: None,
        id: Uuid::new_v4(),
        recording_id: recording,
        expected_version: expected,
        parent_id: parent,
        from_seq: seq,
        next_seq: seq + 1,
        frames: json!([{"seq":seq,"captured":"private frame"}]),
        result: None,
        turn_count: seq,
    }
}

#[tokio::test]
#[ignore = "requires an explicitly owned isolated Postgres fixture"]
async fn archive_transactions_preserve_one_contiguous_prefix_and_stable_terminal_time() {
    let db = fixture().await;
    let owners = [
        Some(user(&db, "First").await),
        Some(user(&db, "Second").await),
    ];
    let id = Uuid::new_v4();
    let first = recording::prepare(
        &db,
        Some(descriptor(id, owners, false)),
        candidate(id, 0, None, 0),
    )
    .await
    .unwrap();
    assert!(
        recording::prepare(
            &db,
            Some(descriptor(id, owners, false)),
            candidate(id, 0, None, 0)
        )
        .await
        .is_err(),
        "a generation cannot be rebound to a different match"
    );
    let state = recording::get(&db, id).await.unwrap().unwrap();
    assert_eq!(state.version, 0);
    assert_eq!(state.next_seq, 0);
    assert!(state.result.is_none());
    assert!(
        recording::confirm(&db, first.id, id, first.ticket + 1, &first.payload_hash)
            .await
            .is_err()
    );
    let second = recording::prepare(&db, None, candidate(id, 0, None, 0))
        .await
        .unwrap();
    let (a, b) = tokio::join!(
        recording::confirm(&db, first.id, id, first.ticket, &first.payload_hash),
        recording::confirm(&db, second.id, id, second.ticket, &second.payload_hash)
    );
    assert_ne!(a.is_ok(), b.is_ok());
    let winner = if a.is_ok() { first } else { second };
    let state = recording::get(&db, id).await.unwrap().unwrap();
    assert_eq!(state.version, 1);
    assert_eq!(state.next_seq, 1);
    assert_eq!(state.head, Some(winner.id));
    let mut terminal = candidate(id, 1, Some(winner.id), 1);
    terminal.frames = json!([]);
    terminal.next_seq = 1;
    terminal.result = Some(json!({"kind":"win","player":0}));
    let terminal = recording::prepare(&db, None, terminal).await.unwrap();
    let ended = recording::confirm(
        &db,
        terminal.id,
        id,
        terminal.ticket,
        &terminal.payload_hash,
    )
    .await
    .unwrap();
    assert_eq!(ended.state, "pending");
    assert_eq!(ended.next_seq, 1);
    assert_eq!(ended.version, 2);
    assert!(ended.finished_at.is_some());
    let repeated = recording::confirm(
        &db,
        terminal.id,
        id,
        terminal.ticket,
        &terminal.payload_hash,
    )
    .await
    .unwrap();
    assert_eq!(repeated.finished_at, ended.finished_at);
    assert_eq!(repeated.head, ended.head);

    let corrupt_id = Uuid::new_v4();
    let corrupt = recording::prepare(
        &db,
        Some(descriptor(corrupt_id, owners, false)),
        candidate(corrupt_id, 0, None, 0),
    )
    .await
    .unwrap();
    db.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "UPDATE replay_recording_commits SET frames='[{\"seq\":0,\"captured\":\"changed\"}]'::jsonb WHERE id=$1",
        vec![corrupt.id.into()],
    )).await.unwrap();
    assert!(
        recording::confirm(
            &db,
            corrupt.id,
            corrupt_id,
            corrupt.ticket,
            &corrupt.payload_hash
        )
        .await
        .is_err()
    );
    assert_eq!(
        recording::get(&db, corrupt_id)
            .await
            .unwrap()
            .unwrap()
            .version,
        0
    );
}

#[tokio::test]
#[ignore = "requires an explicitly owned isolated Postgres fixture"]
async fn erasure_removes_private_pending_payloads_and_redacts_shared_descriptors() {
    let db = fixture().await;
    let erased = user(&db, "Erased").await;
    let retained = user(&db, "Retained").await;
    let local_id = Uuid::new_v4();
    let local = recording::prepare(
        &db,
        Some(descriptor(local_id, [Some(erased), None], true)),
        candidate(local_id, 0, None, 0),
    )
    .await
    .unwrap();
    let shared_id = Uuid::new_v4();
    let shared = recording::prepare(
        &db,
        Some(descriptor(shared_id, [Some(erased), Some(retained)], false)),
        candidate(shared_id, 0, None, 0),
    )
    .await
    .unwrap();
    let txn = db.begin().await.unwrap();
    repo::erasure::lock(&txn).await.unwrap();
    repo::erasure::erase_user(&txn, erased).await.unwrap();
    txn.commit().await.unwrap();
    let local_state = recording::get(&db, local_id).await.unwrap().unwrap();
    assert_eq!(local_state.state, "erased");
    assert!(local_state.origin.as_object().unwrap().is_empty());
    assert!(local_state.player0_user_id.is_none());
    assert!(local_state.player0_name.is_empty());
    assert!(
        recording::get_commit(&db, local.id)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        recording::confirm(&db, local.id, local_id, local.ticket, &local.payload_hash)
            .await
            .is_err()
    );
    let shared_state = recording::get(&db, shared_id).await.unwrap().unwrap();
    assert!(shared_state.player0_user_id.is_none());
    assert!(shared_state.player0_deleted);
    assert!(shared_state.player0_name.is_empty());
    assert_eq!(shared_state.player1_user_id, Some(retained));
    assert!(
        recording::get_commit(&db, shared.id)
            .await
            .unwrap()
            .is_some()
    );
    let deck = deck_codec::decode(shared_state.origin["deck_a"].as_str().unwrap()).unwrap();
    assert!(deck.name.is_empty());
    let late_id = Uuid::new_v4();
    assert!(matches!(
        recording::prepare(
            &db,
            Some(descriptor(late_id, [Some(erased), None], true)),
            candidate(late_id, 0, None, 0),
        )
        .await,
        Err(repo::RepoError::NotFound)
    ));
}
