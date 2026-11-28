//! Database repositories and Unit-of-Work transaction wrapper.
//!
//! Callers never touch SeaORM `entity` directly; they go through [`UnitOfWork`]
//! for reads and [`TransactionContext`] for writes. Per-entity query functions
//! live in [`card`]; the typed [`traits::CardRepoRef`] binds either a
//! `&DatabaseConnection` or a `&DatabaseTransaction` so the same call sites work
//! inside and outside transactions.

pub mod card;
pub mod deck;
pub mod erasure;
pub mod recording;
pub mod replay;
pub mod site_status;
pub mod traits;
pub mod user;

use sea_orm::{DatabaseConnection, DatabaseTransaction, TransactionTrait};

use traits::{CardRepoRef, DeckRepoRef, ReplayRepoRef, UserRepoRef};

/// Errors returned by the repository layer.
#[derive(Debug, thiserror::Error)]
pub enum RepoError {
    /// Raw database error from SeaORM.
    #[error("database error: {0}")]
    Db(#[from] sea_orm::DbErr),
    /// JSON (de)serialization error building/reading a JSON column.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    /// `commit()` / `rollback()` called twice on the same context.
    #[error("transaction already consumed")]
    TransactionConsumed,
    #[error("invalid replay: {0}")]
    InvalidReplay(&'static str),
    /// Expected row was absent.
    #[error("not found")]
    NotFound,
    /// A uniqueness constraint rejected the write (e.g. `users.email` already taken).
    #[error("conflict")]
    Conflict,
}

/// Non-transactional database access for reads; also the factory for
/// [`TransactionContext`].
#[derive(Debug, Clone)]
pub struct UnitOfWork {
    db: DatabaseConnection,
}

impl UnitOfWork {
    /// Wraps an existing SeaORM connection.
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// Begins a new database transaction.
    pub async fn begin(&self) -> Result<TransactionContext, RepoError> {
        let txn = self.db.begin().await?;
        Ok(TransactionContext { txn: Some(txn) })
    }

    /// The underlying connection, for ad-hoc reads.
    pub fn db(&self) -> &DatabaseConnection {
        &self.db
    }

    /// Card repository bound to the non-transactional connection.
    pub fn card_repo(&self) -> CardRepoRef<'_, DatabaseConnection> {
        CardRepoRef(&self.db)
    }

    /// User repository bound to the non-transactional connection.
    pub fn user_repo(&self) -> UserRepoRef<'_, DatabaseConnection> {
        UserRepoRef(&self.db)
    }

    /// Saved-deck repository bound to the non-transactional connection.
    pub fn deck_repo(&self) -> DeckRepoRef<'_, DatabaseConnection> {
        DeckRepoRef(&self.db)
    }

    /// Replay repository bound to the non-transactional connection.
    pub fn replay_repo(&self) -> ReplayRepoRef<'_, DatabaseConnection> {
        ReplayRepoRef(&self.db)
    }
}

/// Scope for a single database transaction. Consume exactly once with
/// [`Self::commit`] or [`Self::rollback`].
pub struct TransactionContext {
    txn: Option<DatabaseTransaction>,
}

impl TransactionContext {
    /// The underlying transaction handle.
    ///
    /// # Panics
    /// Panics if the transaction was already committed or rolled back.
    pub fn txn(&self) -> &DatabaseTransaction {
        self.txn.as_ref().expect("transaction not consumed")
    }

    /// Commits the transaction.
    pub async fn commit(mut self) -> Result<(), RepoError> {
        let txn = self.txn.take().ok_or(RepoError::TransactionConsumed)?;
        txn.commit().await.map_err(RepoError::from)
    }

    /// Rolls back the transaction.
    pub async fn rollback(mut self) -> Result<(), RepoError> {
        let txn = self.txn.take().ok_or(RepoError::TransactionConsumed)?;
        txn.rollback().await.map_err(RepoError::from)
    }

    /// Card repository bound to this transaction.
    pub fn card_repo(&self) -> CardRepoRef<'_, DatabaseTransaction> {
        CardRepoRef(self.txn())
    }

    /// User repository bound to this transaction.
    pub fn user_repo(&self) -> UserRepoRef<'_, DatabaseTransaction> {
        UserRepoRef(self.txn())
    }

    /// Saved-deck repository bound to this transaction.
    pub fn deck_repo(&self) -> DeckRepoRef<'_, DatabaseTransaction> {
        DeckRepoRef(self.txn())
    }

    /// Replay repository bound to this transaction.
    pub fn replay_repo(&self) -> ReplayRepoRef<'_, DatabaseTransaction> {
        ReplayRepoRef(self.txn())
    }
}
