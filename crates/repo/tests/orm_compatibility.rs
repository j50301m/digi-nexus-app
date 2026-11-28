//! Run explicitly with DATABASE_URL pointing to a dedicated migrated Postgres.
use repo::{RepoError, UnitOfWork};
use sea_orm::{Database, SqlErr};
use uuid::Uuid;

#[tokio::test]
#[ignore = "requires DATABASE_URL + a migrated Postgres"]
async fn transactions_preserve_uuid_timestamps_and_typed_errors() {
    let db = Database::connect(std::env::var("DATABASE_URL").expect("DATABASE_URL"))
        .await
        .unwrap();
    let uow = UnitOfWork::new(db);
    let tx = uow.begin().await.unwrap();
    let email = format!("orm-{}@test.local", Uuid::new_v4());
    let inserted = tx
        .user_repo()
        .insert(&email, "test-hash", "資料庫測試")
        .await
        .unwrap();
    assert!(!inserted.id.is_nil());
    assert!(inserted.created_at.timestamp() > 0);
    assert_eq!(inserted.created_at, inserted.updated_at);
    let deck = tx
        .deck_repo()
        .insert(inserted.id, "Deck", "opaque-code")
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(
        uow.user_repo().find_by_id(inserted.id).await.unwrap(),
        Some(inserted.clone())
    );
    assert_eq!(
        uow.deck_repo().list(inserted.id).await.unwrap(),
        vec![deck.clone()]
    );
    let updated = uow
        .deck_repo()
        .update(inserted.id, deck.id, Some("Renamed"), None)
        .await
        .unwrap();
    assert_eq!(updated.id, deck.id);
    assert_eq!(updated.created_at, deck.created_at);
    assert!(updated.updated_at >= deck.updated_at);
    assert_eq!(updated.code, deck.code);
    uow.deck_repo().delete(inserted.id, deck.id).await.unwrap();
    assert!(uow.deck_repo().list(inserted.id).await.unwrap().is_empty());
    assert!(matches!(
        uow.user_repo()
            .insert(&email.to_uppercase(), "h", "Duplicate")
            .await,
        Err(RepoError::Conflict)
    ));
    assert!(matches!(
        uow.user_repo()
            .set_display_name(Uuid::new_v4(), "Missing")
            .await,
        Err(RepoError::NotFound)
    ));
    let error = uow
        .deck_repo()
        .insert(Uuid::new_v4(), "Orphan", "code")
        .await
        .unwrap_err();
    match error {
        RepoError::Db(db) => assert!(matches!(
            db.sql_err(),
            Some(SqlErr::ForeignKeyConstraintViolation(_))
        )),
        other => panic!("foreign-key violation lost its database error: {other:?}"),
    }
    let tx = uow.begin().await.unwrap();
    let rolled = tx
        .user_repo()
        .insert(
            &format!("rollback-{}@test.local", Uuid::new_v4()),
            "h",
            "Rollback",
        )
        .await
        .unwrap();
    tx.rollback().await.unwrap();
    assert!(
        uow.user_repo()
            .find_by_id(rolled.id)
            .await
            .unwrap()
            .is_none()
    );
}
