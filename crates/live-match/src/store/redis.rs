//! Redis match snapshots and optimistic versions.
//!
//! Recorded writes prepare private PostgreSQL batches before atomically publishing
//! a match, version and receipt. Replay history stays outside the gameplay blob.

mod control;
mod recording;
pub use control::RecordingStatus;

pub struct RecoveryEvidence {
    pub record: MatchRecord,
    pub version: Version,
    pub receipt: Option<crate::RecordingReceipt>,
    pub blob_sha256: String,
    pub legacy_version: Option<u64>,
}
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use redis::IntoConnectionInfo;
use redis::aio::{ConnectionManager, ConnectionManagerConfig};
use uuid::Uuid;

use super::{MatchStore, StoreError, Version, WriteFence};
use crate::record::MatchRecord;

/// Seconds a match key lives before expiring (bumped on every write). An abandoned match
/// self-cleans; a finished-match 24h retention + status is.
const TTL_SECS: i64 = 12 * 60 * 60;
pub(crate) const SERVICE_EPOCH_KEY: &str = "dm:service-recovery:epoch";

/// Atomically initialise a fresh match: write the blob AND set version 1 together, so a crash
/// can never leave the blob without its version key (which would wedge the match — every CAS
/// would then read a missing version and reject forever).
const INIT_LUA: &str = r"
if (redis.call('GET',KEYS[5]) or '')~=ARGV[8] then return -3 end
local mode=redis.call('GET','dm:recording:mode')
if mode=='paused' or (mode=='recorded' and ARGV[7]~='1') or (not mode and ARGV[5]=='1') then return -3 end
if ARGV[4] ~= '' and redis.call('GET', KEYS[3]) ~= ARGV[4] then return 0 end
if redis.call('EXISTS', KEYS[1]) == 1 then return 0 end
if ARGV[3] ~= '' and redis.call('EXISTS', 'dm:account-erasure:' .. ARGV[3]) == 1 then return 0 end
if ARGV[6]=='1' then
 redis.call('MSET',KEYS[1],ARGV[1],KEYS[2],'1',KEYS[4],'1')
else
 redis.call('MSET',KEYS[1],ARGV[1],KEYS[2],'1')
 redis.call('EXPIRE',KEYS[1],ARGV[2])
 redis.call('EXPIRE',KEYS[2],ARGV[2])
end
return 1
";

/// Compare-and-set: write only if the stored version equals `expected`. Returns `{1, newver}`
/// on success, `{0, current}` on conflict — a 2-element reply so the caller can never confuse a
/// conflict whose `current` happens to equal `expected+1` with a real success.
const CAS_LUA: &str = r"
if (redis.call('GET',KEYS[5]) or '')~=ARGV[6] then return {0,-3} end
if ARGV[4] ~= '' and redis.call('GET', KEYS[3]) ~= ARGV[4] then return {0, -2} end
local data = cjson.decode(ARGV[2])
if redis.call('GET','dm:recording:mode')=='recorded' and not (data.origin and data.origin.playground==true) then return {0,-3} end
local owner = data.origin and data.origin.owner
if owner and owner ~= cjson.null and redis.call('EXISTS', 'dm:account-erasure:' .. owner) == 1 then return {0, -1} end
local cur = tonumber(redis.call('GET', KEYS[1]) or '-1')
if cur ~= tonumber(ARGV[1]) then return {0, cur} end
local prior=redis.call('GET',KEYS[2])
local terminal=false
if prior then
 local before=cjson.decode(prior)
 local game=before.cont and before.cont.committed
 local result=game and game.result
 terminal=(result and result~=cjson.null) or (game and result==nil and (game.winner==0 or game.winner==1))
end
local nv=cur+1
local value=string.format('%.0f',nv)
local pending=redis.call('EXISTS',KEYS[4])==1
if ARGV[5]=='1' and not terminal then
 redis.call('MSET',KEYS[2],ARGV[2],KEYS[1],value,KEYS[4],value)
else
 redis.call('MSET',KEYS[2],ARGV[2],KEYS[1],value)
 if not pending then
  redis.call('EXPIRE',KEYS[2],ARGV[3])
  redis.call('EXPIRE',KEYS[1],ARGV[3])
 end
end
return {1, nv}
";

pub struct RedisStore {
    conn: ConnectionManager,
    recordings: Option<Arc<dyn crate::RecordingArchive>>,
    service_epoch: String,
}

impl RedisStore {
    /// Connect to Redis. The `ConnectionManager` multiplexes + auto-reconnects and is cheaply
    /// cloned per call. Each connection attempt is bounded; total outage time also includes
    /// the retry backoff retained from the previous client.
    pub async fn connect(url: &str) -> Result<Self, StoreError> {
        let info = url.into_connection_info().map_err(be)?.set_tcp_settings(
            redis::io::tcp::TcpSettings::default()
                .set_keepalive(redis::io::tcp::socket2::TcpKeepalive::new()),
        );
        let client = redis::Client::open(info).map_err(be)?;
        let config = ConnectionManagerConfig::new()
            // Preserve the old client's effective backoff and unbounded command responses.
            .set_exponent_base(100.0)
            .set_min_delay(Duration::from_secs(1))
            .set_max_delay(Duration::from_secs(60))
            .set_response_timeout(None)
            .set_connection_timeout(Some(Duration::from_secs(5)))
            .set_number_of_retries(3);
        let conn = ConnectionManager::new_with_config(client, config)
            .await
            .map_err(be)?;
        Ok(Self {
            conn,
            recordings: None,
            service_epoch: String::new(),
        })
    }

    pub fn with_recordings(mut self, recordings: Arc<dyn crate::RecordingArchive>) -> Self {
        self.recordings = Some(recordings);
        self
    }

    pub async fn match_ids_for_recovery(&self) -> Result<Vec<String>, StoreError> {
        let mut ids = std::collections::HashSet::new();
        let mut conn = self.conn.clone();
        for prefix in ["dm:match:", "dm:replay:receipt:", "dm:replay:legacy:"] {
            let mut cursor = 0u64;
            loop {
                let (next, keys): (u64, Vec<String>) = redis::cmd("SCAN")
                    .arg(cursor)
                    .arg("MATCH")
                    .arg(format!("{prefix}*"))
                    .arg("COUNT")
                    .arg(128)
                    .query_async(&mut conn)
                    .await
                    .map_err(be)?;
                for key in keys {
                    if let Some(suffix) = key.strip_prefix(prefix) {
                        let id = suffix.strip_suffix(":ver").unwrap_or(suffix);
                        if id.len() == 32 && Uuid::parse_str(id).is_ok() {
                            ids.insert(id.to_owned());
                        }
                    }
                }
                if next == 0 {
                    break;
                }
                cursor = next;
            }
        }
        Ok(ids.into_iter().collect())
    }

    pub async fn recovery_receipt(
        &self,
        id: &str,
    ) -> Result<Option<crate::RecordingReceipt>, StoreError> {
        let [raw]: [Option<Vec<u8>>; 1] = redis::cmd("MGET")
            .arg(recording::receipt_key(id))
            .query_async(&mut self.conn.clone())
            .await
            .map_err(be)?;
        Ok(raw.and_then(|raw| serde_json::from_slice(&raw).ok()))
    }

    pub async fn recovery_evidence(
        &self,
        id: &str,
    ) -> Result<Option<RecoveryEvidence>, StoreError> {
        let read = r"
for _,key in ipairs(KEYS) do
 local kind=redis.call('TYPE',key).ok
 if kind~='none' and kind~='string' then return nil end
end
return redis.call('MGET',unpack(KEYS))
";
        let values: Option<[Option<Vec<u8>>; 4]> = redis::Script::new(read)
            .key(blob_key(id))
            .key(ver_key(id))
            .key(recording::receipt_key(id))
            .key(format!("dm:replay:legacy:{id}"))
            .invoke_async(&mut self.conn.clone())
            .await
            .map_err(be)?;
        let Some([blob, version, receipt, legacy]) = values else {
            return Ok(None);
        };
        let parsed_version = version
            .as_deref()
            .and_then(|raw| std::str::from_utf8(raw).ok())
            .and_then(|raw| raw.parse::<u64>().ok());
        let legacy_version = legacy
            .as_deref()
            .and_then(|raw| std::str::from_utf8(raw).ok())
            .and_then(|raw| raw.parse::<u64>().ok());
        let Some((blob, version)) = blob.zip(parsed_version) else {
            return Ok(None);
        };
        let Ok(record) = serde_json::from_slice(&blob) else {
            return Ok(None);
        };
        let receipt = match receipt {
            Some(raw) => match serde_json::from_slice(&raw) {
                Ok(value) => Some(value),
                Err(_) => return Ok(None),
            },
            None => None,
        };
        use sha2::Digest;
        Ok((version > 0).then(|| RecoveryEvidence {
            record,
            version,
            receipt,
            blob_sha256: format!("{:x}", sha2::Sha256::digest(blob)),
            legacy_version,
        }))
    }

    pub async fn retain_recovered_match(&self, id: &str) -> Result<(), StoreError> {
        let retain = r"
if redis.call('EXISTS',KEYS[3])==0 then
 redis.call('EXPIRE',KEYS[1],ARGV[1])
 redis.call('EXPIRE',KEYS[2],ARGV[1])
end
return 1
";
        let _: i64 = redis::Script::new(retain)
            .key(blob_key(id))
            .key(ver_key(id))
            .key(recording::receipt_key(id))
            .arg(TTL_SECS)
            .invoke_async(&mut self.conn.clone())
            .await
            .map_err(be)?;
        Ok(())
    }
}

fn blob_key(id: &str) -> String {
    format!("dm:match:{id}")
}
fn ver_key(id: &str) -> String {
    format!("dm:match:{id}:ver")
}

/// Map any backend (redis / serde) error into [`StoreError::Backend`].
fn be(e: impl std::fmt::Display) -> StoreError {
    StoreError::Backend(e.to_string())
}

#[async_trait]
impl MatchStore for RedisStore {
    async fn discard_interrupted(&self, id: &str) -> Result<(), StoreError> {
        let _: i64 = redis::cmd("DEL")
            .arg(&[
                blob_key(id),
                ver_key(id),
                recording::receipt_key(id),
                format!("dm:replay:legacy:{id}"),
            ])
            .query_async(&mut self.conn.clone())
            .await
            .map_err(be)?;
        Ok(())
    }

    async fn retire_recording(
        &self,
        request: &crate::RecordingRetirement,
    ) -> Result<Option<crate::RecordingRetirementProof>, StoreError> {
        self.fence_recording(request).await
    }
    async fn recording_receipts(
        &self,
        cursor: u64,
    ) -> Result<(u64, Vec<crate::RecordingReceipt>), StoreError> {
        self.scan_recording_receipts(cursor).await
    }

    async fn cancel_recording_attempt(
        &self,
        match_id: &str,
        commit_id: Uuid,
        ticket: i64,
    ) -> Result<crate::RecordingCancellation, StoreError> {
        self.revoke_recording_attempt(match_id, commit_id, ticket)
            .await
    }

    async fn complete_legacy_finalization(
        &self,
        id: &str,
        version: Version,
    ) -> Result<(), StoreError> {
        self.finish_legacy(id, version).await
    }

    async fn complete_recording_delivery(
        &self,
        id: &str,
        recording_id: Uuid,
        version: Version,
    ) -> Result<(), StoreError> {
        self.complete_recorded_delivery(id, recording_id, version)
            .await
    }

    async fn recording_mode(&self) -> Result<crate::RecordingMode, StoreError> {
        let mut conn = self.conn.clone();
        let mode: Option<String> = redis::cmd("GET")
            .arg("dm:recording:mode")
            .query_async(&mut conn)
            .await
            .map_err(be)?;
        match mode.as_deref() {
            None if self.recordings.is_none() => Ok(crate::RecordingMode::Legacy),
            None | Some("paused") => Ok(crate::RecordingMode::Paused),
            Some("legacy") => Ok(crate::RecordingMode::Legacy),
            Some("recorded") if self.recordings.is_some() => Ok(crate::RecordingMode::Recorded),
            _ => Err(StoreError::RecordingUnavailable),
        }
    }

    async fn erase_owner(&self, owner: &str) -> Result<(), StoreError> {
        let mut conn = self.conn.clone();
        let _: () = redis::cmd("SET")
            .arg(format!("dm:account-erasure:{owner}"))
            .arg("1")
            .query_async(&mut conn)
            .await
            .map_err(be)?;
        let mut cursor = 0u64;
        loop {
            let (next, keys): (u64, Vec<String>) = redis::cmd("SCAN")
                .arg(cursor)
                .arg("MATCH")
                .arg("dm:match:*")
                .arg("COUNT")
                .arg(100)
                .query_async(&mut conn)
                .await
                .map_err(be)?;
            for key in keys {
                if key.ends_with(":ver") {
                    continue;
                }
                let _: i64 = redis::Script::new(
                    r"
local raw = redis.call('GET', KEYS[1])
if not raw then return 0 end
local data = cjson.decode(raw)
if data.origin and data.origin.owner == ARGV[1] then
return redis.call('DEL', KEYS[1], KEYS[2], KEYS[3], KEYS[4])
end
return 0
",
                )
                .key(&key)
                .key(format!("{key}:ver"))
                .key(recording::receipt_key(key.trim_start_matches("dm:match:")))
                .key(format!(
                    "dm:replay:legacy:{}",
                    key.trim_start_matches("dm:match:")
                ))
                .arg(owner)
                .invoke_async(&mut conn)
                .await
                .map_err(be)?;
            }
            cursor = next;
            if cursor == 0 {
                break;
            }
        }
        Ok(())
    }

    async fn new_match(&self, rec: MatchRecord) -> Result<(String, Version), StoreError> {
        self.create_at(rec, Uuid::new_v4().simple().to_string(), None)
            .await
    }

    async fn new_match_guarded(
        &self,
        rec: MatchRecord,
        fence: &WriteFence,
    ) -> Result<(String, Version), StoreError> {
        self.create_at(rec, fence.match_id.clone(), Some(fence))
            .await
    }

    async fn store_match_guarded(
        &self,
        id: &str,
        rec: MatchRecord,
        expected: Version,
        fence: &WriteFence,
    ) -> Result<Version, StoreError> {
        self.save(id, rec, expected, Some(fence)).await
    }

    async fn load_match(&self, id: &str) -> Result<Option<(MatchRecord, Version)>, StoreError> {
        self.read_match(id, true).await
    }

    async fn peek_match(&self, id: &str) -> Result<Option<(MatchRecord, Version)>, StoreError> {
        self.read_match(id, false).await
    }

    async fn store_match(
        &self,
        id: &str,
        rec: MatchRecord,
        expected: Version,
    ) -> Result<Version, StoreError> {
        self.save(id, rec, expected, None).await
    }
}

impl RedisStore {
    async fn read_match(
        &self,
        id: &str,
        confirm_receipt: bool,
    ) -> Result<Option<(MatchRecord, Version)>, StoreError> {
        let mut conn = self.conn.clone();
        // Read both keys atomically (a consistent snapshot even under a concurrent store).
        let (blob, ver): (Option<String>, Option<i64>) = redis::pipe()
            .atomic()
            .cmd("GET")
            .arg(blob_key(id))
            .cmd("GET")
            .arg(ver_key(id))
            .query_async(&mut conn)
            .await
            .map_err(be)?;
        // Require BOTH keys: a half-present match (one key externally evicted) reads as absent
        // rather than reporting a misleading version.
        match (blob, ver) {
            (Some(json), Some(v)) => {
                let rec: MatchRecord = serde_json::from_str(&json).map_err(be)?;
                if rec.recording.is_some() {
                    return self.load_recorded(id, confirm_receipt).await;
                }
                Ok(Some((rec, v.max(0) as Version)))
            }
            _ => Ok(None),
        }
    }

    pub fn with_service_epoch(mut self, epoch: Option<Uuid>) -> Self {
        self.service_epoch = epoch.map_or_else(String::new, |value| value.to_string());
        self
    }

    pub async fn start_service_epoch(&self, epoch: Uuid) -> Result<(), StoreError> {
        redis::cmd("SET")
            .arg(SERVICE_EPOCH_KEY)
            .arg(epoch.to_string())
            .query_async(&mut self.conn.clone())
            .await
            .map_err(be)
    }

    async fn create_at(
        &self,
        rec: MatchRecord,
        id: String,
        fence: Option<&WriteFence>,
    ) -> Result<(String, Version), StoreError> {
        if rec.recording.is_some() {
            return self.create_recorded(rec, id, fence).await;
        }
        let blob = serde_json::to_string(&rec).map_err(be)?;
        let mut conn = self.conn.clone();
        let allowed: i64 = redis::Script::new(INIT_LUA)
            .key(blob_key(&id))
            .key(ver_key(&id))
            .key(fence.map_or_else(|| ver_key(&id), |f| f.key.clone()))
            .key(format!("dm:replay:legacy:{id}"))
            .key(SERVICE_EPOCH_KEY)
            .arg(blob)
            .arg(TTL_SECS)
            .arg(rec.origin.owner.as_deref().unwrap_or(""))
            .arg(fence.map_or("", |f| f.token.as_str()))
            .arg(if self.recordings.is_some() { 1 } else { 0 })
            .arg(
                if self.recordings.is_some()
                    && rec.cont.committed.result.is_some()
                    && !rec.origin.playground
                    && !rec.log.is_empty()
                {
                    1
                } else {
                    0
                },
            )
            .arg(if rec.origin.playground { 1 } else { 0 })
            .arg(&self.service_epoch)
            .invoke_async(&mut conn)
            .await
            .map_err(be)?;
        if allowed == -3 {
            return Err(StoreError::RecordingUnavailable);
        }
        if allowed != 1 {
            return Err(be("account erased"));
        }
        Ok((id, 1))
    }

    async fn save(
        &self,
        id: &str,
        rec: MatchRecord,
        expected: Version,
        fence: Option<&WriteFence>,
    ) -> Result<Version, StoreError> {
        if rec.recording.is_some() {
            return self.save_recorded(id, rec, expected, fence).await;
        }
        if fence.is_some_and(|f| f.match_id != id) {
            return Err(be("publication fence targets another match"));
        }
        let blob = serde_json::to_string(&rec).map_err(be)?;
        let mut conn = self.conn.clone();
        let reply: Vec<i64> = redis::Script::new(CAS_LUA)
            .key(ver_key(id))
            .key(blob_key(id))
            .key(fence.map_or_else(|| ver_key(id), |f| f.key.clone()))
            .key(format!("dm:replay:legacy:{id}"))
            .key(SERVICE_EPOCH_KEY)
            .arg(expected)
            .arg(blob)
            .arg(TTL_SECS)
            .arg(fence.map_or("", |f| f.token.as_str()))
            .arg(
                if self.recordings.is_some()
                    && rec.cont.committed.result.is_some()
                    && !rec.origin.playground
                    && !rec.log.is_empty()
                {
                    1
                } else {
                    0
                },
            )
            .arg(&self.service_epoch)
            .invoke_async(&mut conn)
            .await
            .map_err(be)?;
        match reply.as_slice() {
            [1, nv] => Ok((*nv).max(0) as Version),
            [0, -3] => Err(StoreError::RecordingUnavailable),
            [0, found] => Err(StoreError::Conflict {
                expected,
                found: (*found).max(0) as Version,
            }),
            _ => Err(StoreError::Backend("unexpected CAS reply shape".into())),
        }
    }
}
