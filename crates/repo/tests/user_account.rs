//! DB integration test for the `users` repository.
//!
//! Ignored by default (CI doesn't need a DB). Run manually:
//!   DATABASE_URL=postgres://digimon:digimon@localhost:5434/digimon \
//!     cargo test -p repo --test user_account -- --ignored

use repo::{RepoError, UnitOfWork};
use sea_orm::Database;

#[tokio::test]
#[ignore = "requires DATABASE_URL + a migrated Postgres"]
async fn full_account_lifecycle() {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let uow = UnitOfWork::new(Database::connect(&url).await.expect("connect"));
    let repo = uow.user_repo();

    // Unique address per run so the test is re-runnable without cleanup.
    let email = format!("it-{}@test.local", uuid::Uuid::new_v4());

    let user = repo
        .insert(&email, "hash-1", "Tester")
        .await
        .expect("insert");
    assert!(!user.email_verified);
    assert_eq!(user.email, email.to_lowercase());

    // Duplicate email → Conflict (the typed variant, not a raw Db error).
    let dup = repo.insert(&email.to_uppercase(), "hash-2", "Other").await;
    assert!(matches!(dup, Err(RepoError::Conflict)), "got {dup:?}");

    // Case-insensitive lookup via lowercase normalization.
    let found = repo
        .find_by_email(&email.to_uppercase())
        .await
        .expect("query")
        .expect("present");
    assert_eq!(found.id, user.id);

    repo.set_display_name(user.id, "Renamed")
        .await
        .expect("rename");
    repo.set_email_verified(user.id).await.expect("verify");
    let row = repo.find_by_id(user.id).await.expect("query").expect("row");
    assert_eq!(row.display_name, "Renamed");
    assert!(row.email_verified);

    // Changing the email RESETS verification (ownership of the new address is unproven).
    let email2 = format!("it-{}@test.local", uuid::Uuid::new_v4());
    repo.set_email(user.id, &email2).await.expect("set email");
    let row = repo.find_by_id(user.id).await.expect("query").expect("row");
    assert_eq!(row.email, email2.to_lowercase());
    assert!(!row.email_verified, "email change must reset verification");

    repo.set_password_hash(user.id, "hash-3")
        .await
        .expect("set hash");
    let row = repo.find_by_id(user.id).await.expect("query").expect("row");
    assert_eq!(row.password_hash, "hash-3");
}
