//! Server-private capture accumulated until its match write is durably adopted.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{ReplayError, ReplayFrame, SeatIdentity};

const MAX_PENDING_FRAMES: usize = 4096;
const MAX_PENDING_BYTES: usize = 8 * 1024 * 1024;

#[derive(Clone, Serialize, Deserialize)]
enum RecordingFormat {
    #[serde(rename = "v1")]
    V1,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Recording {
    format: RecordingFormat,
    pub id: Uuid,
    pub head: Option<Uuid>,
    pub room_id: Option<String>,
    /// Only creation carries identities; the private archive owns their durable copy.
    #[serde(skip)]
    pub seats: Option<[SeatIdentity; 2]>,
    #[serde(skip)]
    pub(crate) pending: Vec<ReplayFrame>,
    #[serde(skip)]
    pending_bytes: usize,
}

impl Recording {
    #[cfg(any(test, feature = "test-fixtures"))]
    pub fn exhaust_capture_budget_for_test(&mut self) {
        self.pending_bytes = MAX_PENDING_BYTES;
    }

    pub fn new(seats: [SeatIdentity; 2]) -> Self {
        Self {
            format: RecordingFormat::V1,
            id: Uuid::new_v4(),
            head: None,
            room_id: None,
            seats: Some(seats),
            pending: Vec::new(),
            pending_bytes: 0,
        }
    }

    pub(crate) fn append(&mut self, frames: Vec<ReplayFrame>) -> Result<(), ReplayError> {
        if frames.is_empty() {
            return Ok(());
        }
        let count = self
            .pending
            .len()
            .checked_add(frames.len())
            .ok_or(ReplayError::InvalidCapture("pending frame limit"))?;
        if count > MAX_PENDING_FRAMES {
            return Err(ReplayError::InvalidCapture("pending frame limit"));
        }
        let bytes = self
            .pending_bytes
            .checked_add(serde_json::to_vec(&frames)?.len())
            .ok_or(ReplayError::InvalidCapture("pending capture byte limit"))?;
        if bytes > MAX_PENDING_BYTES {
            return Err(ReplayError::InvalidCapture("pending capture limit"));
        }
        self.pending.extend(frames);
        self.pending_bytes = bytes;
        Ok(())
    }

    pub(crate) fn take_pending(&mut self) -> Vec<ReplayFrame> {
        self.pending_bytes = 0;
        std::mem::take(&mut self.pending)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordingMode {
    Legacy,
    Recorded,
    Paused,
}

pub struct RecordingBatch {
    pub blob_sha256: String,
    pub id: Uuid,
    pub recording_id: Uuid,
    pub match_id: String,
    pub room_id: Option<String>,
    pub parent: Option<Uuid>,
    pub expected_version: u64,
    pub from_seq: u32,
    pub next_seq: u32,
    pub origin: crate::MatchOrigin,
    pub seats: Option<[SeatIdentity; 2]>,
    pub frames: Vec<ReplayFrame>,
    pub result: Option<engine_core::GameResult>,
    pub turn_count: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordingReceipt {
    pub recording_id: Uuid,
    pub commit_id: Uuid,
    pub match_id: String,
    pub room_id: Option<String>,
    pub version: u64,
    pub ticket: i64,
    pub next_seq: u32,
    pub payload_hash: String,
    pub recovery_needed: bool,
    pub created_at_ms: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordingPhase {
    Active,
    Pending,
    Ready,
    Unavailable,
    Erased,
    Interrupted,
}

pub struct ConfirmedRecording {
    pub id: Uuid,
    pub match_id: String,
    pub head: Option<Uuid>,
    pub version: u64,
    pub next_seq: u32,
    pub phase: RecordingPhase,
}

pub enum RecordingCancellation {
    Published(RecordingReceipt),
    Retired { through: i64 },
}

pub struct RecordingRetirement {
    pub match_id: String,
    pub room_id: Option<String>,
    pub generation: Uuid,
    pub head: Option<Uuid>,
    pub version: u64,
    pub next_seq: u32,
    pub result: Option<engine_core::GameResult>,
    pub through: i64,
    pub head_ticket: Option<i64>,
    pub head_hash: Option<String>,
}

pub struct RecordingRetirementProof {
    pub through: i64,
    pub keep_head: bool,
}

#[async_trait::async_trait]
pub trait RecordingArchive: Send + Sync {
    async fn may_cancel(&self, _id: Uuid, _ticket: i64) -> Result<bool, crate::StoreError> {
        Err(crate::StoreError::RecordingUnavailable)
    }
    async fn prepare(&self, batch: RecordingBatch) -> Result<RecordingReceipt, crate::StoreError>;
    async fn confirm(
        &self,
        receipt: &RecordingReceipt,
    ) -> Result<ConfirmedRecording, crate::StoreError>;
    async fn current(&self, id: Uuid) -> Result<Option<ConfirmedRecording>, crate::StoreError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recording() -> Recording {
        Recording::new(std::array::from_fn(|_| SeatIdentity {
            token: String::new(),
            display_name: String::new(),
        }))
    }

    fn frame() -> ReplayFrame {
        ReplayFrame {
            seq: 0,
            turn_count: 0,
            actor: 0,
            action: None,
            board: engine_core::omniscient_view(
                &engine_core::Game::new(),
                0,
                &engine_core::Registry::new(Vec::new()),
            )
            .unwrap(),
            events: Vec::new(),
            boards: Vec::new(),
        }
    }

    #[test]
    fn pending_capture_limits_reject_without_discarding_earlier_frames() {
        let mut recording = recording();
        recording.append(vec![frame()]).unwrap();
        let bytes = recording.pending_bytes;
        assert!(recording.append(vec![frame(); MAX_PENDING_FRAMES]).is_err());
        assert_eq!(recording.pending.len(), 1);
        assert_eq!(recording.pending_bytes, bytes);
        let mut large = frame();
        large.board.players[0].hand = engine_core::HandView::Owned(vec!["ST1-03".into(); 2048]);
        let encoded = serde_json::to_vec(&vec![large.clone()]).unwrap().len();
        let count = MAX_PENDING_BYTES / encoded + 1;
        assert!(count < MAX_PENDING_FRAMES);
        assert!(recording.append(vec![large; count]).is_err());
        assert_eq!(recording.pending.len(), 1);
        assert_eq!(recording.pending_bytes, bytes);
    }
}
