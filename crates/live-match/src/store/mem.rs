//! In-memory [`MatchStore`] for the hotseat MVP and unit tests — no durability, no Redis.
//! Implements the full version/CAS contract so it is behaviourally interchangeable with the
//! Redis store.

use std::collections::HashMap;
use std::sync::RwLock;
use std::sync::atomic::{AtomicU64, Ordering};

use async_trait::async_trait;

use super::{MatchStore, StoreError, Version};
use crate::record::MatchRecord;

/// `match_id -> (version, record)`, with a monotonic source for ids (`"m{n}"`). A poisoned
/// lock is recovered (`into_inner`) rather than propagated: these critical sections never
/// panic, so a recovered guard is always consistent — and the server must not crash.
#[derive(Default)]
pub struct MemStore {
    matches: RwLock<HashMap<String, (Version, MatchRecord)>>,
    seq: AtomicU64,
}

impl MemStore {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl MatchStore for MemStore {
    async fn peek_match(&self, id: &str) -> Result<Option<(MatchRecord, Version)>, StoreError> {
        self.load_match(id).await
    }

    async fn new_match(&self, rec: MatchRecord) -> Result<(String, Version), StoreError> {
        if rec.recording.is_some() {
            return Err(StoreError::Backend("durable recording unavailable".into()));
        }
        let id = format!("m{}", self.seq.fetch_add(1, Ordering::Relaxed));
        self.matches
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .insert(id.clone(), (1, rec));
        Ok((id, 1))
    }

    async fn load_match(&self, id: &str) -> Result<Option<(MatchRecord, Version)>, StoreError> {
        Ok(self
            .matches
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .get(id)
            .map(|(ver, rec)| (rec.clone(), *ver)))
    }

    async fn store_match(
        &self,
        id: &str,
        rec: MatchRecord,
        expected: Version,
    ) -> Result<Version, StoreError> {
        if rec.recording.is_some() {
            return Err(StoreError::Backend("durable recording unavailable".into()));
        }
        let mut map = self.matches.write().unwrap_or_else(|e| e.into_inner());
        // A store must target an existing match (created via new_match); a missing id conflicts,
        // matching RedisStore (whose CAS rejects a write when the version key is absent) so the
        // two backends are behaviourally interchangeable (LSP).
        let found = match map.get(id) {
            Some((ver, _)) => *ver,
            None => return Err(StoreError::Conflict { expected, found: 0 }),
        };
        if found != expected {
            return Err(StoreError::Conflict { expected, found });
        }
        let next = expected + 1;
        map.insert(id.to_string(), (next, rec));
        Ok(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{MatchOrigin, MatchRecord};
    use engine_core::{Continuation, Game};

    /// A minimal record; `memory` distinguishes otherwise-identical records.
    fn rec(memory: i32) -> MatchRecord {
        let mut g = Game::new();
        g.memory = memory;
        MatchRecord {
            cont: Continuation {
                committed: g,
                in_flight: None,
                answers: vec![],
                pregame: None,
            },
            log: vec![],
            next_seq: 0,
            inputs: vec![],
            events_delivered: 0,
            board_seq: 0,
            origin: MatchOrigin {
                deck_a: String::new(),
                deck_b: String::new(),
                first: 0,
                seed: 0,
                bot: None,
                manual_breeding_skip: false,
                playground: false,
                owner: None,
            },
            replay_id: None,
            recording: None,
        }
    }

    #[tokio::test]
    async fn a_legacy_store_cannot_acknowledge_unarchived_recording_data() {
        let store = MemStore::new();
        let recording = || {
            crate::Recording::new(std::array::from_fn(|_| crate::SeatIdentity {
                token: String::new(),
                display_name: String::new(),
            }))
        };
        let mut fresh = rec(1);
        fresh.recording = Some(recording());
        assert!(store.new_match(fresh).await.is_err());
        let (id, version) = store.new_match(rec(1)).await.unwrap();
        let mut advanced = rec(2);
        advanced.recording = Some(recording());
        assert!(store.store_match(&id, advanced, version).await.is_err());
        let (retained, current) = store.load_match(&id).await.unwrap().unwrap();
        assert_eq!(current, version);
        assert_eq!(retained.cont.committed.memory, 1);
    }

    #[tokio::test]
    async fn new_then_load_roundtrips_at_version_1() {
        let s = MemStore::new();
        let (id, v) = s.new_match(rec(1)).await.unwrap();
        assert_eq!(v, 1, "a fresh match starts at version 1");
        let (loaded, lv) = s.load_match(&id).await.unwrap().unwrap();
        assert_eq!(lv, 1);
        assert_eq!(loaded.cont.committed.memory, 1);
        assert!(
            s.load_match("absent").await.unwrap().is_none(),
            "an absent id loads as None"
        );
    }

    #[tokio::test]
    async fn cas_rejects_stale_and_missing() {
        let s = MemStore::new();
        let (id, v1) = s.new_match(rec(1)).await.unwrap();
        let v2 = s.store_match(&id, rec(2), v1).await.unwrap();
        assert_eq!(v2, 2, "the first store at the loaded version wins");
        // A stale version is rejected.
        let stale = s.store_match(&id, rec(3), v1).await.unwrap_err();
        assert!(matches!(
            stale,
            StoreError::Conflict {
                expected: 1,
                found: 2
            }
        ));
        // Storing to a never-created id is rejected — parity with RedisStore (LSP).
        let ghost = s.store_match("ghost", rec(9), 0).await.unwrap_err();
        assert!(matches!(ghost, StoreError::Conflict { .. }));
        // Retrying at the current version succeeds.
        assert_eq!(s.store_match(&id, rec(3), v2).await.unwrap(), 3);
    }
}
