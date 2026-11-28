use super::{
    RedisStore, SERVICE_EPOCH_KEY, StoreError, TTL_SECS, Version, WriteFence, be, blob_key, ver_key,
};
use crate::{MatchRecord, RecordingBatch, RecordingPhase, RecordingReceipt};
use std::time::Duration;
use uuid::Uuid;

pub(super) const MODE_KEY: &str = "dm:recording:mode";
pub(super) const FLOOR_KEY: &str = "dm:recording:retired-through";
const MAX_EXACT_INTEGER: u64 = 9_007_199_254_740_991;
const IO_TIMEOUT: Duration = Duration::from_secs(5);
const READ_RECEIPT: &str = r"
local kind=redis.call('TYPE',KEYS[1]).ok
if kind=='none' then return {0,''} end
if kind~='string' then return {-1,kind} end
return {1,redis.call('GET',KEYS[1])}
";

pub(super) async fn bounded<T>(
    future: impl std::future::Future<Output = Result<T, StoreError>>,
) -> Result<T, StoreError> {
    tokio::time::timeout(IO_TIMEOUT, future)
        .await
        .map_err(|_| StoreError::RecordingUnavailable)?
}

pub(super) fn receipt_key(id: &str) -> String {
    format!("dm:replay:receipt:{id}")
}

const PUBLISH: &str = r"
if (redis.call('GET',KEYS[8]) or '')~=ARGV[8] then return {0,-3} end
for i=1,5 do
 local t=redis.call('TYPE',KEYS[i]).ok
 if t~='none' and t~='string' then return redis.error_reply('recording key type mismatch') end
end
local mode=redis.call('GET',KEYS[4])
if mode~='recorded' and not (ARGV[7]=='0' and mode=='paused') then return {0,-3} end
local floor=redis.call('GET',KEYS[5])
if not floor or not string.match(floor,'^%d+$') then return redis.error_reply('recording fence missing') end
local ticket=tonumber(ARGV[6])
if not ticket or ticket<=tonumber(floor) then return {0,-3} end
local expected=tonumber(ARGV[1])
local current=redis.call('GET',KEYS[2])
if ARGV[7]=='1' then
 if redis.call('EXISTS',KEYS[1])==1 or current then return {0,tonumber(current) or 0} end
elseif not current or not string.match(current,'^%d+$') or tonumber(current)~=expected then
 return {0,tonumber(current) or 0}
end
if redis.call('EXISTS',KEYS[3])==1 then return {0,-4} end
if ARGV[4]~='' and redis.call('EXISTS',KEYS[7])==1 then return {0,-2} end
if ARGV[5]~='' and redis.call('GET',KEYS[6])~=ARGV[5] then return {0,-2} end
local receipt=cjson.decode(ARGV[3])
local next=expected+1
if receipt.version~=next or receipt.ticket~=ticket then return redis.error_reply('invalid recording receipt') end
local version=string.format('%.0f',next)
redis.call('MSET',KEYS[1],ARGV[2],KEYS[2],version,KEYS[3],ARGV[3])
return {1,next}
";

const ACK: &str = r"
local finishing=ARGV[5]~='' and redis.call('HGET',KEYS[4],'pending_winner')
local raw=redis.call('GET',KEYS[1])
local current=redis.call('GET',KEYS[2])
if not current or current~=ARGV[3] then return 0 end
local blob=redis.call('GET',KEYS[3])
if not blob then return redis.error_reply('missing recording match') end
local data=cjson.decode(blob)
if type(data)~='table' or type(data.recording)~='table' or data.recording.id~=ARGV[1] or data.recording.head~=ARGV[2] or type(data.cont)~='table' or type(data.cont.committed)~='table' then return redis.error_reply('invalid recording match') end
local verdict=data.cont.committed.result
if verdict==nil then return redis.error_reply('missing recording verdict') end
if verdict~=cjson.null and (type(verdict)~='table' or (verdict.kind~='draw' and not (verdict.kind=='win' and (verdict.player==0 or verdict.player==1)))) then return redis.error_reply('invalid recording verdict') end
if finishing and verdict~=cjson.null then return 0 end
if raw and not redis.acl_check_cmd('DEL',KEYS[1]) then return redis.error_reply('recording cleanup unavailable') end
if not finishing then
 for _,key in ipairs({KEYS[2],KEYS[3]}) do
  if not redis.acl_check_cmd('EXPIRE',key,ARGV[4]) then return redis.error_reply('recording retention unavailable') end
 end
end
if raw then
 local receipt=cjson.decode(raw)
 if receipt.recording_id~=ARGV[1] or receipt.commit_id~=ARGV[2] or receipt.version~=tonumber(ARGV[3]) then return 0 end
 redis.call('DEL',KEYS[1])
end
if not finishing then
 redis.call('EXPIRE',KEYS[2],ARGV[4])
 redis.call('EXPIRE',KEYS[3],ARGV[4])
end
return 1
";

const RECOVERY: &str = r"
local raw=redis.call('GET',KEYS[1])
if not raw then return 0 end
local receipt=cjson.decode(raw)
if receipt.recording_id~=ARGV[1] or receipt.commit_id~=ARGV[2] or receipt.version~=tonumber(ARGV[3]) then return 0 end
local updated=cjson.decode(ARGV[4])
if updated.recording_id~=receipt.recording_id or updated.commit_id~=receipt.commit_id or updated.version~=receipt.version or updated.ticket~=receipt.ticket or updated.payload_hash~=receipt.payload_hash then return 0 end
redis.call('SET',KEYS[1],ARGV[4])
return 1
";

const CANCEL: &str = r"
local floor=redis.call('GET',KEYS[1])
if not floor or not string.match(floor,'^%d+$') then return redis.error_reply('recording fence missing') end
local current=redis.call('GET',KEYS[2])
if current then
 local receipt=cjson.decode(current)
 if receipt.commit_id==ARGV[1] and receipt.ticket==tonumber(ARGV[2]) then return {1,current} end
end
local through=math.max(tonumber(floor),tonumber(ARGV[2]))
local value=string.format('%.0f',through)
redis.call('SET',KEYS[1],value)
return {0,value}
";

const LEGACY_DONE: &str = r"
if redis.call('GET',KEYS[1])~=ARGV[1] then return 0 end
redis.call('DEL',KEYS[1])
if redis.call('EXISTS',KEYS[4])==0 then
 redis.call('EXPIRE',KEYS[2],ARGV[2])
 redis.call('EXPIRE',KEYS[3],ARGV[2])
end
return 1
";

const RETIRE: &str = r"
for i=1,4 do
 local kind=redis.call('TYPE',KEYS[i]).ok
 if kind~='none' and kind~='string' then return redis.error_reply('invalid recording retirement key') end
end
if ARGV[5]=='1' and ARGV[10]~='' then
 local kind=redis.call('TYPE',KEYS[5]).ok
 if kind~='none' and kind~='hash' then return redis.error_reply('invalid retirement room') end
 if kind=='hash' then
  local status=redis.call('HGET',KEYS[5],'status')
  local match=redis.call('HGET',KEYS[5],'match_id')
  if status=='starting' or match==ARGV[11] then return nil end
 end
end
local blob=redis.call('GET',KEYS[1])
local version=redis.call('GET',KEYS[2])
local receipt=redis.call('GET',KEYS[3])
if ARGV[5]=='1' then
 if blob or version or receipt then return nil end
elseif blob or version or receipt then
 if not blob or version~=ARGV[3] then return nil end
 local data=cjson.decode(blob)
 if type(data)~='table' or type(data.recording)~='table' or data.recording.id~=ARGV[1] or data.recording.head~=ARGV[2] or data.next_seq~=tonumber(ARGV[6]) then return nil end
 if type(data.cont)~='table' or type(data.cont.committed)~='table' then return nil end
 local actual=data.cont.committed.result
 local expected=cjson.decode(ARGV[7])
 if type(actual)~='table' or type(expected)~='table' or actual.kind~=expected.kind or actual.player~=expected.player then return nil end
 if receipt then
  local pending=cjson.decode(receipt)
  if type(pending)~='table' or pending.recording_id~=ARGV[1] or pending.commit_id~=ARGV[2] or pending.version~=tonumber(ARGV[3]) or pending.next_seq~=tonumber(ARGV[6]) or pending.ticket~=tonumber(ARGV[8]) or pending.payload_hash~=ARGV[9] then return nil end
 end
end
local floor=redis.call('GET',KEYS[4])
if not floor or not string.match(floor,'^%d+$') then return redis.error_reply('missing recording fence') end
local value=string.format('%.0f',math.max(tonumber(floor),tonumber(ARGV[4])))
redis.call('SET',KEYS[4],value)
return {value,receipt and 1 or 0}
";

impl RedisStore {
    pub(super) async fn fence_recording(
        &self,
        request: &crate::RecordingRetirement,
    ) -> Result<Option<crate::RecordingRetirementProof>, StoreError> {
        if request.through < 0
            || request.through as u64 > MAX_EXACT_INTEGER
            || request.version > MAX_EXACT_INTEGER
        {
            return Err(StoreError::RecordingUnavailable);
        }
        let value: Option<(String, i64)> = bounded(async {
            redis::Script::new(RETIRE)
                .key(blob_key(&request.match_id))
                .key(ver_key(&request.match_id))
                .key(receipt_key(&request.match_id))
                .key(FLOOR_KEY)
                .key(format!(
                    "dm:room:{}",
                    request.room_id.as_deref().unwrap_or_default()
                ))
                .arg(request.generation.to_string())
                .arg(request.head.map(|id| id.to_string()).unwrap_or_default())
                .arg(request.version)
                .arg(request.through)
                .arg(if request.result.is_none() { 1 } else { 0 })
                .arg(request.next_seq)
                .arg(serde_json::to_string(&request.result).map_err(be)?)
                .arg(
                    request
                        .head_ticket
                        .map(|value| value.to_string())
                        .unwrap_or_default(),
                )
                .arg(request.head_hash.as_deref().unwrap_or_default())
                .arg(request.room_id.as_deref().unwrap_or_default())
                .arg(&request.match_id)
                .invoke_async(&mut self.conn.clone())
                .await
                .map_err(be)
        })
        .await?;
        value
            .map(|(through, keep)| {
                Ok(crate::RecordingRetirementProof {
                    through: through.parse().map_err(be)?,
                    keep_head: keep == 1,
                })
            })
            .transpose()
    }

    pub(super) async fn scan_recording_receipts(
        &self,
        cursor: u64,
    ) -> Result<(u64, Vec<RecordingReceipt>), StoreError> {
        let mut conn = self.conn.clone();
        let (next, keys): (u64, Vec<String>) = bounded(async {
            redis::cmd("SCAN")
                .arg(cursor)
                .arg("MATCH")
                .arg("dm:replay:receipt:*")
                .arg("COUNT")
                .arg(64)
                .query_async(&mut conn)
                .await
                .map_err(be)
        })
        .await?;
        let mut receipts = Vec::new();
        for key in keys {
            let (kind, raw): (i64, String) = bounded(async {
                redis::Script::new(READ_RECEIPT)
                    .key(&key)
                    .invoke_async(&mut conn)
                    .await
                    .map_err(be)
            })
            .await?;
            if kind == 1 {
                match serde_json::from_str::<RecordingReceipt>(&raw) {
                    Ok(receipt) if receipt_key(&receipt.match_id) == key => receipts.push(receipt),
                    _ => tracing::warn!("invalid pending recording receipt"),
                }
            } else if kind != 0 {
                tracing::warn!("invalid pending recording receipt type");
            }
        }
        Ok((next, receipts))
    }

    pub(super) async fn revoke_recording_attempt(
        &self,
        match_id: &str,
        commit_id: Uuid,
        ticket: i64,
    ) -> Result<crate::RecordingCancellation, StoreError> {
        if ticket <= 0 || ticket as u64 > MAX_EXACT_INTEGER {
            return Err(StoreError::RecordingUnavailable);
        }
        let archive = self
            .recordings
            .as_ref()
            .ok_or(StoreError::RecordingUnavailable)?;
        if !bounded(archive.may_cancel(commit_id, ticket)).await? {
            return Err(StoreError::RecordingUnavailable);
        }
        let mut conn = self.conn.clone();
        let (kind, value): (i64, String) = bounded(async {
            redis::Script::new(CANCEL)
                .key(FLOOR_KEY)
                .key(receipt_key(match_id))
                .arg(commit_id.to_string())
                .arg(ticket)
                .invoke_async(&mut conn)
                .await
                .map_err(be)
        })
        .await?;
        match kind {
            0 => Ok(crate::RecordingCancellation::Retired {
                through: value.parse().map_err(be)?,
            }),
            1 => {
                let receipt: RecordingReceipt = serde_json::from_str(&value).map_err(be)?;
                if receipt.match_id != match_id
                    || receipt.commit_id != commit_id
                    || receipt.ticket != ticket
                {
                    return Err(StoreError::PublicationUncertain);
                }
                Ok(crate::RecordingCancellation::Published(receipt))
            }
            _ => Err(StoreError::PublicationUncertain),
        }
    }

    pub(super) async fn finish_legacy(&self, id: &str, version: Version) -> Result<(), StoreError> {
        let mut conn = self.conn.clone();
        let _: i64 = bounded(async {
            redis::Script::new(LEGACY_DONE)
                .key(format!("dm:replay:legacy:{id}"))
                .key(blob_key(id))
                .key(ver_key(id))
                .key(receipt_key(id))
                .arg(version)
                .arg(TTL_SECS)
                .invoke_async(&mut conn)
                .await
                .map_err(be)
        })
        .await?;
        Ok(())
    }

    pub(super) async fn complete_recorded_delivery(
        &self,
        id: &str,
        recording_id: Uuid,
        version: Version,
    ) -> Result<(), StoreError> {
        let mut conn = self.conn.clone();
        let raw: Option<String> = bounded(async {
            redis::cmd("GET")
                .arg(receipt_key(id))
                .query_async(&mut conn)
                .await
                .map_err(be)
        })
        .await?;
        if let Some(raw) = raw {
            let receipt: RecordingReceipt = serde_json::from_str(&raw).map_err(be)?;
            if receipt.match_id == id
                && receipt.recording_id == recording_id
                && receipt.version == version
            {
                let archive = self
                    .recordings
                    .as_ref()
                    .ok_or(StoreError::RecordingUnavailable)?;
                bounded(archive.confirm(&receipt)).await?;
                self.ack_receipt(&receipt).await?;
            }
        }
        Ok(())
    }

    pub(super) async fn load_recorded(
        &self,
        id: &str,
        confirm_receipt: bool,
    ) -> Result<Option<(MatchRecord, Version)>, StoreError> {
        let archive = self
            .recordings
            .as_ref()
            .ok_or(StoreError::RecordingUnavailable)?;
        for _ in 0..3 {
            let mut conn = self.conn.clone();
            let (blob, version, raw): (Option<String>, Option<u64>, Option<String>) =
                bounded(async {
                    redis::cmd("MGET")
                        .arg(&[blob_key(id), ver_key(id), receipt_key(id)])
                        .query_async(&mut conn)
                        .await
                        .map_err(be)
                })
                .await?;
            let (Some(blob), Some(version)) = (blob, version) else {
                return Ok(None);
            };
            let record: MatchRecord = serde_json::from_str(&blob).map_err(be)?;
            let cursor = record
                .recording
                .as_ref()
                .ok_or(StoreError::PublicationUncertain)?;
            let confirmed = if let Some(raw) = raw.filter(|_| confirm_receipt) {
                let receipt: RecordingReceipt = serde_json::from_str(&raw).map_err(be)?;
                if receipt.match_id != id
                    || receipt.recording_id != cursor.id
                    || Some(receipt.commit_id) != cursor.head
                    || receipt.version != version
                    || receipt.next_seq != record.next_seq
                {
                    return Err(StoreError::PublicationUncertain);
                }
                bounded(archive.confirm(&receipt)).await?
            } else {
                bounded(archive.current(cursor.id))
                    .await?
                    .ok_or(StoreError::PublicationUncertain)?
            };
            if matches!(
                confirmed.phase,
                RecordingPhase::Erased | RecordingPhase::Interrupted
            ) {
                return Ok(None);
            }
            if confirmed.id == cursor.id
                && confirmed.match_id == id
                && confirmed.version == version
                && confirmed.head == cursor.head
                && confirmed.next_seq == record.next_seq
            {
                return Ok(Some((record, version)));
            }
            if confirmed.version < version {
                return Err(StoreError::PublicationUncertain);
            }
        }
        Err(StoreError::RecordingUnavailable)
    }

    async fn wait_for_delivery(&self, id: &str) -> Result<(), StoreError> {
        let end = tokio::time::Instant::now() + Duration::from_secs(5);
        loop {
            let mut conn = self.conn.clone();
            let raw: Option<String> = bounded(async {
                redis::cmd("GET")
                    .arg(receipt_key(id))
                    .query_async(&mut conn)
                    .await
                    .map_err(be)
            })
            .await?;
            let Some(raw) = raw else {
                return Ok(());
            };
            let receipt: RecordingReceipt = serde_json::from_str(&raw).map_err(be)?;
            if receipt.room_id.is_none() {
                let archive = self
                    .recordings
                    .as_ref()
                    .ok_or(StoreError::RecordingUnavailable)?;
                bounded(archive.confirm(&receipt)).await?;
                self.ack_receipt(&receipt).await?;
            } else if tokio::time::Instant::now() >= end {
                return Err(StoreError::RecordingUnavailable);
            } else {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }
    }

    pub(super) async fn create_recorded(
        &self,
        record: MatchRecord,
        id: String,
        fence: Option<&WriteFence>,
    ) -> Result<(String, Version), StoreError> {
        let version = self.publish_recorded(&id, record, 0, fence, true).await?;
        Ok((id, version))
    }

    pub(super) async fn save_recorded(
        &self,
        id: &str,
        record: MatchRecord,
        expected: Version,
        fence: Option<&WriteFence>,
    ) -> Result<Version, StoreError> {
        let (current, found) = self
            .load_recorded(id, true)
            .await?
            .ok_or(StoreError::Conflict { expected, found: 0 })?;
        if found != expected {
            return Err(StoreError::Conflict { expected, found });
        }
        if current
            .recording
            .as_ref()
            .map(|cursor| (cursor.id, cursor.head))
            != record
                .recording
                .as_ref()
                .map(|cursor| (cursor.id, cursor.head))
        {
            return Err(StoreError::RecordingUnavailable);
        }
        self.wait_for_delivery(id).await?;
        self.publish_recorded(id, record, expected, fence, false)
            .await
    }

    async fn publish_recorded(
        &self,
        id: &str,
        mut record: MatchRecord,
        expected: Version,
        fence: Option<&WriteFence>,
        creating: bool,
    ) -> Result<Version, StoreError> {
        if fence.is_some_and(|f| f.match_id != id) || expected >= MAX_EXACT_INTEGER {
            return Err(StoreError::RecordingUnavailable);
        }
        let archive = self
            .recordings
            .as_ref()
            .ok_or(StoreError::RecordingUnavailable)?;
        let cursor = record
            .recording
            .as_mut()
            .ok_or(StoreError::RecordingUnavailable)?;
        let commit_id = Uuid::new_v4();
        let frames = cursor.take_pending();
        let room_id = cursor.room_id.clone();
        let from_seq = record
            .next_seq
            .checked_sub(u32::try_from(frames.len()).map_err(be)?)
            .ok_or(StoreError::RecordingUnavailable)?;
        let origin = record.origin.clone();
        if cursor.seats.is_some() {
            // Account metadata belongs to the private archive, not a retained shared game.
            for code in [&mut record.origin.deck_a, &mut record.origin.deck_b] {
                let mut deck = deck_codec::decode(code).map_err(be)?;
                deck.name.clear();
                deck.icon = None;
                *code = deck_codec::encode(&deck).map_err(be)?;
            }
        }
        let recording_id = cursor.id;
        let parent = cursor.head;
        let seats = cursor.seats.take();
        cursor.head = Some(commit_id);
        let blob = serde_json::to_string(&record).map_err(be)?;
        use sha2::Digest;
        let mut receipt = bounded(archive.prepare(RecordingBatch {
            blob_sha256: format!("{:x}", sha2::Sha256::digest(blob.as_bytes())),
            id: commit_id,
            recording_id,
            match_id: id.to_owned(),
            room_id: room_id.clone(),
            parent,
            expected_version: expected,
            from_seq,
            next_seq: record.next_seq,
            origin,
            seats,
            frames,
            result: record.cont.committed.result,
            turn_count: record.log.last().map_or(0, |entry| entry.turn_count),
        }))
        .await?;
        if receipt.recording_id != recording_id
            || receipt.commit_id != commit_id
            || receipt.match_id != id
            || receipt.version != expected + 1
            || receipt.next_seq != record.next_seq
            || receipt.ticket <= 0
            || receipt.ticket as u64 > MAX_EXACT_INTEGER
            || receipt.payload_hash.len() != 64
            || !receipt
                .payload_hash
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit())
        {
            return Err(StoreError::RecordingUnavailable);
        }
        receipt.room_id = room_id;
        receipt.recovery_needed = false;
        let payload = serde_json::to_string(&receipt).map_err(be)?;
        let owner = record.origin.owner.as_deref().unwrap_or("");
        let mut conn = self.conn.clone();
        let published = tokio::time::timeout(IO_TIMEOUT, async {
            redis::Script::new(PUBLISH)
                .key(blob_key(id))
                .key(ver_key(id))
                .key(receipt_key(id))
                .key(MODE_KEY)
                .key(FLOOR_KEY)
                .key(fence.map_or_else(|| ver_key(id), |f| f.key.clone()))
                .key(format!("dm:account-erasure:{owner}"))
                .key(SERVICE_EPOCH_KEY)
                .arg(expected)
                .arg(blob)
                .arg(payload)
                .arg(owner)
                .arg(fence.map_or("", |f| f.token.as_str()))
                .arg(receipt.ticket)
                .arg(if creating { 1 } else { 0 })
                .arg(&self.service_epoch)
                .invoke_async::<Vec<i64>>(&mut conn)
                .await
        })
        .await;
        match published {
            Ok(Ok(reply)) if reply.as_slice() == [1, receipt.version as i64] => {}
            Ok(Ok(reply)) if matches!(reply.as_slice(), [0, -4..=-2]) => {
                return Err(StoreError::RecordingUnavailable);
            }
            Ok(Ok(reply)) if matches!(reply.as_slice(), [0, found] if *found >= 0) => {
                return Err(StoreError::Conflict {
                    expected,
                    found: reply[1] as u64,
                });
            }
            _ => {
                let _ = self.require_recording_recovery(&receipt).await;
                return Err(StoreError::PublicationUncertain);
            }
        }
        if bounded(archive.confirm(&receipt)).await.is_err() {
            let _ = self.require_recording_recovery(&receipt).await;
            return Err(StoreError::PublicationUncertain);
        }
        if receipt.room_id.is_none() && self.ack_receipt(&receipt).await.is_err() {
            tracing::warn!("recording acknowledgement cleanup pending");
        }
        Ok(receipt.version)
    }

    pub(super) async fn ack_receipt(&self, receipt: &RecordingReceipt) -> Result<(), StoreError> {
        let mut conn = self.conn.clone();
        let _: i64 = bounded(async {
            redis::Script::new(ACK)
                .key(receipt_key(&receipt.match_id))
                .key(ver_key(&receipt.match_id))
                .key(blob_key(&receipt.match_id))
                .key(format!(
                    "dm:room:{}",
                    receipt.room_id.as_deref().unwrap_or_default()
                ))
                .arg(receipt.recording_id.to_string())
                .arg(receipt.commit_id.to_string())
                .arg(receipt.version)
                .arg(TTL_SECS)
                .arg(receipt.room_id.as_deref().unwrap_or_default())
                .invoke_async(&mut conn)
                .await
                .map_err(be)
        })
        .await?;
        Ok(())
    }

    async fn require_recording_recovery(
        &self,
        receipt: &RecordingReceipt,
    ) -> Result<(), StoreError> {
        let mut updated = receipt.clone();
        updated.recovery_needed = true;
        let payload = serde_json::to_string(&updated).map_err(be)?;
        let mut conn = self.conn.clone();
        let _: i64 = bounded(async {
            redis::Script::new(RECOVERY)
                .key(receipt_key(&receipt.match_id))
                .arg(receipt.recording_id.to_string())
                .arg(receipt.commit_id.to_string())
                .arg(receipt.version)
                .arg(payload)
                .invoke_async(&mut conn)
                .await
                .map_err(be)
        })
        .await?;
        Ok(())
    }
}
