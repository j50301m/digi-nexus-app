use super::recording::{FLOOR_KEY, MODE_KEY, bounded};
use super::{RedisStore, StoreError, be};
use crate::{MatchRecord, MatchStore, RecordingMode};
use std::collections::HashMap;
use std::time::Duration;

const GATE_KEY: &str = "dm:recording:gate-token";
const ENABLE: &str = r"
if redis.call('GET',KEYS[1])~='paused' or redis.call('GET',KEYS[2])~=ARGV[1] then return 0 end
if redis.call('ZCARD','diginexus:{ai}:active')~=0 then return 0 end
if #redis.call('KEYS','diginexus:{ai}:match:*')~=0 then return 0 end
if #redis.call('KEYS','dm:replay:legacy:*')~=0 then return 0 end
for _,key in ipairs(redis.call('KEYS','dm:room:*')) do
 if redis.call('TYPE',key).ok=='hash' then
  local status=redis.call('HGET',key,'status')
  if status=='starting' or status=='in_game' or redis.call('HGET',key,'pending_winner') then return 0 end
 end
end
local prior=redis.call('GET',KEYS[3])
if prior and not string.match(prior,'^%d+$') then return redis.error_reply('invalid recording fence') end
local floor=math.max(tonumber(prior or '0'),tonumber(ARGV[2]))
local value=string.format('%.0f',floor)
redis.call('MSET',KEYS[1],'recorded',KEYS[3],value)
return 1
";

pub struct RecordingStatus {
    pub mode: RecordingMode,
    pub legacy_running: usize,
    pub pending_receipts: usize,
    pub legacy_finalizing: usize,
    pub active_ai: usize,
}

impl RedisStore {
    pub async fn pause_recording_admission(&self) -> Result<String, StoreError> {
        let token = uuid::Uuid::new_v4().to_string();
        let mut conn = self.conn.clone();
        let _: () = bounded(async {
            redis::cmd("MSET")
                .arg(MODE_KEY)
                .arg("paused")
                .arg(GATE_KEY)
                .arg(&token)
                .query_async(&mut conn)
                .await
                .map_err(be)
        })
        .await?;
        Ok(token)
    }

    pub async fn validate_recording_durability(&self) -> Result<(), StoreError> {
        let mut conn = self.conn.clone();
        let config: HashMap<String, String> = bounded(async {
            redis::cmd("CONFIG")
                .arg("GET")
                .arg(&[
                    "appendonly",
                    "appendfsync",
                    "no-appendfsync-on-rewrite",
                    "maxmemory-policy",
                ])
                .query_async(&mut conn)
                .await
                .map_err(be)
        })
        .await?;
        for (name, expected) in [
            ("appendonly", "yes"),
            ("appendfsync", "always"),
            ("no-appendfsync-on-rewrite", "no"),
            ("maxmemory-policy", "noeviction"),
        ] {
            if config.get(name).map(String::as_str) != Some(expected) {
                return Err(StoreError::Backend(format!(
                    "recording requires Redis {name}={expected}"
                )));
            }
        }
        let info: String = bounded(async {
            redis::cmd("INFO")
                .arg("persistence")
                .query_async(&mut conn)
                .await
                .map_err(be)
        })
        .await?;
        let fields: HashMap<_, _> = info
            .lines()
            .filter_map(|line| line.split_once(':'))
            .collect();
        if fields.get("loading") != Some(&"0") || fields.get("aof_last_write_status") != Some(&"ok")
        {
            return Err(StoreError::RecordingUnavailable);
        }
        Ok(())
    }

    async fn count_legacy_running(&self) -> Result<usize, StoreError> {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
        let mut cursor = 0u64;
        let mut count = 0usize;
        let mut conn = self.conn.clone();
        loop {
            if tokio::time::Instant::now() >= deadline {
                return Err(StoreError::RecordingUnavailable);
            }
            let (next, keys): (u64, Vec<String>) = bounded(async {
                redis::cmd("SCAN")
                    .arg(cursor)
                    .arg("MATCH")
                    .arg("dm:match:*")
                    .arg("COUNT")
                    .arg(128)
                    .query_async(&mut conn)
                    .await
                    .map_err(be)
            })
            .await?;
            for key in keys {
                let counterpart = if let Some(blob) = key.strip_suffix(":ver") {
                    blob.to_owned()
                } else {
                    format!("{key}:ver")
                };
                let exists: bool = bounded(async {
                    redis::cmd("EXISTS")
                        .arg(counterpart)
                        .query_async(&mut conn)
                        .await
                        .map_err(be)
                })
                .await?;
                if !exists {
                    return Err(StoreError::Backend(
                        "incomplete match storage blocks cutover".into(),
                    ));
                }
                if key.ends_with(":ver") {
                    continue;
                }
                let raw: Option<String> = bounded(async {
                    redis::cmd("GET")
                        .arg(key)
                        .query_async(&mut conn)
                        .await
                        .map_err(be)
                })
                .await?;
                if let Some(raw) = raw {
                    let record: MatchRecord = serde_json::from_str(&raw).map_err(be)?;
                    if record.recording.is_none()
                        && !record.origin.playground
                        && record.cont.committed.result.is_none()
                    {
                        count += 1;
                    }
                }
            }
            cursor = next;
            if cursor == 0 {
                break;
            }
        }
        Ok(count)
    }

    pub async fn enable_recording(
        &self,
        gate: &str,
        retired_through: i64,
    ) -> Result<(), StoreError> {
        if self.recordings.is_none() || !(0..=9_007_199_254_740_991).contains(&retired_through) {
            return Err(StoreError::RecordingUnavailable);
        }
        self.validate_recording_durability().await?;
        if self.count_legacy_running().await? != 0 {
            return Err(StoreError::Backend("legacy matches remain".into()));
        }
        let mut conn = self.conn.clone();
        let enabled: i64 = bounded(async {
            redis::Script::new(ENABLE)
                .key(MODE_KEY)
                .key(GATE_KEY)
                .key(FLOOR_KEY)
                .arg(gate)
                .arg(retired_through)
                .invoke_async(&mut conn)
                .await
                .map_err(be)
        })
        .await?;
        if enabled != 1 {
            return Err(StoreError::Backend(
                "recorder cutover is not quiescent".into(),
            ));
        }
        Ok(())
    }

    pub async fn recording_status(&self) -> Result<RecordingStatus, StoreError> {
        let mode = self.recording_mode().await?;
        let legacy_running = self.count_legacy_running().await?;
        let mut conn = self.conn.clone();
        let receipts: Vec<String> = bounded(async {
            redis::cmd("KEYS")
                .arg("dm:replay:receipt:*")
                .query_async(&mut conn)
                .await
                .map_err(be)
        })
        .await?;
        let finalizing: Vec<String> = bounded(async {
            redis::cmd("KEYS")
                .arg("dm:replay:legacy:*")
                .query_async(&mut conn)
                .await
                .map_err(be)
        })
        .await?;
        let active_ai: usize = bounded(async {
            redis::cmd("ZCARD")
                .arg("diginexus:{ai}:active")
                .query_async(&mut conn)
                .await
                .map_err(be)
        })
        .await?;
        Ok(RecordingStatus {
            mode,
            legacy_running,
            pending_receipts: receipts.len(),
            legacy_finalizing: finalizing.len(),
            active_ai,
        })
    }
}
