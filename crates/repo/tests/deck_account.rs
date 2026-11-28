//! DB integration test for the `decks` repository: ownership isolation + cap.
//!
//! Ignored by default. Run manually:
//!   DATABASE_URL=postgres://digimon:digimon@localhost:5434/digimon \
//!     cargo test -p repo --test deck_account -- --ignored

use repo::{RepoError, UnitOfWork, deck::MAX_DECKS_PER_USER};
use sea_orm::Database;

#[tokio::test]
#[ignore = "requires DATABASE_URL + a migrated Postgres"]
async fn ownership_isolation_and_cap() {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let uow = UnitOfWork::new(Database::connect(&url).await.expect("connect"));
    let users = uow.user_repo();
    let decks = uow.deck_repo();

    let a = users
        .insert(
            &format!("deck-it-a-{}@t.local", uuid::Uuid::new_v4()),
            "h",
            "A",
        )
        .await
        .expect("user a");
    let b = users
        .insert(
            &format!("deck-it-b-{}@t.local", uuid::Uuid::new_v4()),
            "h",
            "B",
        )
        .await
        .expect("user b");

    let deck = decks
        .insert(a.id, "Alpha", "DCGCODE")
        .await
        .expect("insert");
    assert_eq!(decks.list(a.id).await.expect("list").len(), 1);
    assert!(decks.list(b.id).await.expect("list").is_empty());

    // B touching A's deck: indistinguishable from a missing id (NotFound, no oracle).
    let stolen = decks.update(b.id, deck.id, Some("Stolen"), None).await;
    assert!(matches!(stolen, Err(RepoError::NotFound)), "got {stolen:?}");
    let deleted = decks.delete(b.id, deck.id).await;
    assert!(
        matches!(deleted, Err(RepoError::NotFound)),
        "got {deleted:?}"
    );
    // …and A's deck is untouched.
    let row = &decks.list(a.id).await.expect("list")[0];
    assert_eq!(row.name, "Alpha");

    // Owner update + rename works.
    let renamed = decks
        .update(a.id, deck.id, Some("Beta"), Some("DCGCODE2"))
        .await
        .expect("rename");
    assert_eq!(
        (renamed.name.as_str(), renamed.code.as_str()),
        ("Beta", "DCGCODE2")
    );

    // The cap: fill to MAX, then the next insert is the typed Conflict.
    for i in 1..MAX_DECKS_PER_USER {
        decks
            .insert(a.id, &format!("D{i}"), "DCGCODE")
            .await
            .expect("fill");
    }
    let over = decks.insert(a.id, "Over", "DCGCODE").await;
    assert!(matches!(over, Err(RepoError::Conflict)), "got {over:?}");
    // The cap is PER USER — B is unaffected.
    decks
        .insert(b.id, "Bravo", "DCGCODE")
        .await
        .expect("b insert");

    // Owner delete works.
    decks.delete(a.id, deck.id).await.expect("delete");
    assert_eq!(
        decks.list(a.id).await.expect("list").len() as u64,
        MAX_DECKS_PER_USER - 1
    );
}
