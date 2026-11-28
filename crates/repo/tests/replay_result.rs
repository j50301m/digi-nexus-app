use repo::{UnitOfWork, replay::NewReplay};
use sea_orm::Database;
use serde_json::json;
use uuid::Uuid;

#[tokio::test]
#[ignore = "requires DATABASE_URL + a migrated Postgres"]
async fn replay_verdicts_round_trip_in_details_and_owner_scoped_summaries() {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL");
    let uow = UnitOfWork::new(Database::connect(url).await.unwrap());
    let tx = uow.begin().await.unwrap();
    let owner = tx
        .user_repo()
        .insert(&format!("replay-{}@test.local", Uuid::new_v4()), "h", "P1")
        .await
        .unwrap();
    let mut expected = Vec::new();
    for (winner, result) in [
        (Some(0), Some(json!({"kind":"win", "player":0}))),
        (Some(1), Some(json!({"kind":"win", "player":1}))),
        (None, Some(json!({"kind":"draw"}))),
        (None, None),
    ] {
        let id = Uuid::new_v4();
        let data = json!({"result": result, "frames": [], "fixture": "frozen artifact"});
        let row = tx
            .replay_repo()
            .insert(NewReplay {
                player0_deleted: false,
                player1_deleted: false,
                id,
                player0_user_id: Some(owner.id),
                player1_user_id: None,
                player0_name: "P1".into(),
                player1_name: "P2".into(),
                winner,
                result: result.clone(),
                turn_count: 3,
                data: data.clone(),
            })
            .await
            .unwrap();
        assert_eq!(row.result, result);
        assert_eq!(row.winner, winner);
        let detail = tx.replay_repo().get(id).await.unwrap().unwrap();
        assert_eq!(detail.result, result);
        assert_eq!(detail.data, data);
        expected.push((id, winner, result));
    }
    let rows = tx
        .replay_repo()
        .list_by_participant(owner.id, 50, None)
        .await
        .unwrap();
    assert_eq!(rows.len(), expected.len());
    for (id, winner, result) in expected {
        let summary = rows.iter().find(|row| row.id == id).unwrap();
        assert_eq!(summary.winner, winner);
        assert_eq!(summary.result, result);
    }
    assert!(
        tx.replay_repo()
            .list_by_participant(Uuid::new_v4(), 50, None)
            .await
            .unwrap()
            .is_empty()
    );
    tx.rollback().await.unwrap();
}
