//! Match storage abstraction. One match is a [`MatchRecord`] keyed by id; the store hands
//! out an optimistic-lock [`Version`] so concurrent steps can't clobber each other
//! (Redis impl enforces this across nodes; [`MemStore`] gives the same contract
//! in-process so the hotseat path and tests are storage-agnostic).

mod mem;
mod redis;

pub use mem::MemStore;
pub(crate) use redis::SERVICE_EPOCH_KEY;
pub use redis::{RecordingStatus, RedisStore};

use crate::record::MatchRecord;

/// An active operation's publication fence, checked atomically with a match write.
#[derive(Clone, Debug)]
pub struct WriteFence {
    pub key: String,
    pub token: String,
    pub match_id: String,
}

/// Optimistic-lock version of a stored match (bumped on every successful write).
pub type Version = u64;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("durable replay recording unavailable")]
    RecordingUnavailable,
    #[error("recording commit outcome is uncertain")]
    PublicationUncertain,
    /// A compare-and-set write lost the race: the stored version moved since it was read.
    #[error("optimistic-lock conflict: expected version {expected}, found {found}")]
    Conflict { expected: Version, found: Version },
    /// A storage-backend failure (Redis I/O, (de)serialization). `MemStore` never returns this.
    #[error("match store backend error: {0}")]
    Backend(String),
    /// A locked room refused the join — password missing or wrong.
    #[error("room password missing or wrong")]
    PasswordMismatch,
}

/// Persist + load matches with compare-and-set semantics. Object-safe (via `async_trait`)
/// so `AppState` can hold an `Arc<dyn MatchStore>` and swap `MemStore`/`RedisStore` at
/// startup without touching callers (OCP/DIP).
#[async_trait::async_trait]
pub trait MatchStore: Send + Sync {
    async fn discard_interrupted(&self, _id: &str) -> Result<(), StoreError> {
        Err(StoreError::RecordingUnavailable)
    }

    async fn recording_mode(&self) -> Result<crate::RecordingMode, StoreError> {
        Ok(crate::RecordingMode::Legacy)
    }

    async fn complete_recording_delivery(
        &self,
        _id: &str,
        _recording_id: uuid::Uuid,
        _version: Version,
    ) -> Result<(), StoreError> {
        Ok(())
    }

    async fn recording_receipts(
        &self,
        _cursor: u64,
    ) -> Result<(u64, Vec<crate::RecordingReceipt>), StoreError> {
        Ok((0, Vec::new()))
    }

    async fn cancel_recording_attempt(
        &self,
        _match_id: &str,
        _commit_id: uuid::Uuid,
        _ticket: i64,
    ) -> Result<crate::RecordingCancellation, StoreError> {
        Err(StoreError::RecordingUnavailable)
    }

    async fn retire_recording(
        &self,
        _request: &crate::RecordingRetirement,
    ) -> Result<Option<crate::RecordingRetirementProof>, StoreError> {
        Err(StoreError::RecordingUnavailable)
    }

    async fn complete_legacy_finalization(
        &self,
        _id: &str,
        _version: Version,
    ) -> Result<(), StoreError> {
        Ok(())
    }

    async fn new_match_guarded(
        &self,
        _rec: MatchRecord,
        _fence: &WriteFence,
    ) -> Result<(String, Version), StoreError> {
        Err(StoreError::Backend(
            "guarded publication unavailable".into(),
        ))
    }

    async fn store_match_guarded(
        &self,
        _id: &str,
        _rec: MatchRecord,
        _expected: Version,
        _fence: &WriteFence,
    ) -> Result<Version, StoreError> {
        Err(StoreError::Backend(
            "guarded publication unavailable".into(),
        ))
    }

    async fn erase_owner(&self, _owner: &str) -> Result<(), StoreError> {
        Err(StoreError::Backend("account erasure unavailable".into()))
    }

    /// Store a brand-new match; returns its fresh id and initial version.
    async fn new_match(&self, rec: MatchRecord) -> Result<(String, Version), StoreError>;
    /// Load a match by id (and its current version), or `None` if absent.
    async fn load_match(&self, id: &str) -> Result<Option<(MatchRecord, Version)>, StoreError>;

    /// Observe an already confirmed match without recovering or acknowledging any receipt.
    async fn peek_match(&self, _id: &str) -> Result<Option<(MatchRecord, Version)>, StoreError> {
        Err(StoreError::RecordingUnavailable)
    }
    /// Compare-and-set: write `rec` only if the stored version equals `expected`; returns the
    /// new version, or [`StoreError::Conflict`] on a lost update.
    async fn store_match(
        &self,
        id: &str,
        rec: MatchRecord,
        expected: Version,
    ) -> Result<Version, StoreError>;
}
