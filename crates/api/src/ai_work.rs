//! Own admitted AI operations independently of a browser request.

use crate::{
    error::{ApiError, bad_request, internal},
    handlers::{auth::AuthUser, matches},
    rate_limit::{busy, unavailable},
    state::AppState,
};
use axum::{
    Json, RequestExt,
    body::{Body, to_bytes},
    extract::{FromRequestParts, MatchedPath, RawPathParams, Request, State},
    http::{Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use futures_util::FutureExt;
use live_match::{MatchRecord, MatchStore, StoreError, Version, WriteFence};
use redis::aio::{ConnectionManager, ConnectionManagerConfig};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{sync::Arc, time::Duration};
use tokio::sync::{Semaphore, oneshot};

const RETENTION: u64 = 900;
const LEASE_MS: u64 = 120_000;
const MAX_RECORDS: usize = 4096;
const PREFIX: &str = "diginexus:{ai}:";

const ACQUIRE: &str = r#"
local existing = redis.call('GET', KEYS[1])
if existing then
 local prior = cjson.decode(existing)
 if prior.fingerprint ~= ARGV[2] then return {-2, existing} end
 return {2, existing}
end
if redis.call('GET', KEYS[6]) ~= ARGV[5] then return {-4, ''} end
local t = redis.call('TIME')
local now = t[1] * 1000 + math.floor(t[2] / 1000)
local issued = tonumber(ARGV[3])
if issued < now - 60000 or issued > now + 30000 then return {-3, ''} end
redis.call('ZREMRANGEBYSCORE', KEYS[5], '-inf', now)
if redis.call('ZSCORE', KEYS[5], KEYS[1]) then return {-5, ''} end
redis.call('ZREMRANGEBYSCORE', KEYS[8], '-inf', now)
local account = redis.call('GET', KEYS[3])
local match = redis.call('GET', KEYS[4])
if match then return {3, match} end
local cpu = ARGV[9] == '1'
if redis.call('ZCARD', KEYS[8]) >= 512 then return {0, ''} end
if (cpu and (account or redis.call('ZCARD', KEYS[2]) >= tonumber(ARGV[4]))) or redis.call('ZCARD', KEYS[5]) >= tonumber(ARGV[7]) then return {0, ''} end
redis.call('SET', KEYS[1], ARGV[1], 'EX', ARGV[6])
redis.call('SET', KEYS[6], ARGV[5], 'PX', ARGV[8])
if cpu then redis.call('SET', KEYS[3], KEYS[1] .. '|' .. ARGV[5]) end
redis.call('SET', KEYS[4], KEYS[1] .. '|' .. ARGV[5])
if cpu or ARGV[10] == '1' then redis.call('SET', KEYS[7], KEYS[1], 'EX', ARGV[6]) end
if cpu then
 redis.call('SET', KEYS[7], KEYS[1], 'EX', ARGV[6])
 redis.call('ZADD', KEYS[2], now + tonumber(ARGV[8]), ARGV[5])
end
redis.call('ZADD', KEYS[5], now + tonumber(ARGV[6]) * 1000, KEYS[1])
redis.call('ZADD', KEYS[8], now + tonumber(ARGV[6]) * 1000, KEYS[1])
redis.call('EXPIRE', KEYS[8], ARGV[6])
redis.call('EXPIRE', KEYS[5], ARGV[6])
return {1, ARGV[1]}
"#;
const ABORT: &str = r#"
if redis.call('GET', KEYS[2]) == ARGV[1] then redis.call('DEL', KEYS[2]) end
local raw = redis.call('GET', KEYS[1])
local owned = false
if raw and cjson.decode(raw).token == ARGV[1] then
 owned = true
 redis.call('DEL', KEYS[1])
end
local claim = KEYS[1] .. '|' .. ARGV[1]
for i = 3, 4 do
 if redis.call('GET', KEYS[i]) == claim then owned = true; redis.call('DEL', KEYS[i]) end
end
if owned then
 if redis.call('GET', KEYS[8]) == KEYS[1] then redis.call('DEL', KEYS[8]) end
 redis.call('ZREM', KEYS[6], KEYS[1])
 redis.call('ZREM', KEYS[7], KEYS[1])
end
redis.call('ZREM', KEYS[5], ARGV[1])
return 1
"#;
const RESOLVE: &str = r#"
local raw = redis.call('GET', KEYS[1])
if raw then return raw end
local t = redis.call('TIME')
local now = t[1] * 1000 + math.floor(t[2] / 1000)
redis.call('ZREMRANGEBYSCORE', KEYS[2], '-inf', now)
redis.call('ZREMRANGEBYSCORE', KEYS[3], '-inf', now)
if redis.call('ZSCORE', KEYS[2], KEYS[1]) then return ARGV[4] end
if redis.call('ZCARD', KEYS[3]) >= 512 or redis.call('ZCARD', KEYS[2]) >= tonumber(ARGV[3]) then return '' end
redis.call('SET', KEYS[1], ARGV[1], 'EX', ARGV[2])
redis.call('ZADD', KEYS[2], now + tonumber(ARGV[2]) * 1000, KEYS[1])
redis.call('ZADD', KEYS[3], now + tonumber(ARGV[2]) * 1000, KEYS[1])
redis.call('EXPIRE', KEYS[3], ARGV[2])
return ARGV[1]
"#;
const RENEW: &str = r#"
if redis.call('GET', KEYS[1]) ~= ARGV[1] then return 0 end
local t = redis.call('TIME')
local now = t[1] * 1000 + math.floor(t[2] / 1000)
redis.call('PEXPIRE', KEYS[1], ARGV[2])
redis.call('EXPIRE', KEYS[5], ARGV[3])
if redis.call('GET', KEYS[6]) == KEYS[5] then redis.call('EXPIRE', KEYS[6], ARGV[3]) end
redis.call('ZADD', KEYS[7], now + tonumber(ARGV[3]) * 1000, KEYS[5])
if ARGV[4] == '1' then redis.call('ZADD', KEYS[4], now + tonumber(ARGV[2]), ARGV[1]) end
return 1
"#;
const FINISH: &str = r#"
local raw = redis.call('GET', KEYS[1])
local job = nil
if not raw then
 job = cjson.decode(ARGV[5])
 job.phase = 'uncertain'
 job.status = tonumber(ARGV[2])
 job.error = 'ai_operation_uncertain'
elseif cjson.decode(raw).token == ARGV[1] then
 job = cjson.decode(raw)
 if job.phase == 'running' then
  local valid = redis.call('GET', KEYS[2]) == ARGV[1]
  job.phase = valid and ARGV[6] ~= '1' and 'completed' or 'uncertain'
  job.status = tonumber(ARGV[2])
  job.error = ARGV[3] ~= '' and ARGV[3] or cjson.null
 end
end
if job then redis.call('SET', KEYS[1], cjson.encode(job), 'EX', ARGV[4]) end
if redis.call('GET', KEYS[2]) == ARGV[1] then redis.call('DEL', KEYS[2]) end
for i = 3, 4 do
 if redis.call('GET', KEYS[i]) == KEYS[1] .. '|' .. ARGV[1] then redis.call('DEL', KEYS[i]) end
end
redis.call('ZREM', KEYS[5], ARGV[1])
if job and redis.call('GET', KEYS[6]) == KEYS[1] then redis.call('SET', KEYS[6], cjson.encode(job), 'EX', 43200) end
return 1
"#;

#[derive(Serialize, Deserialize, Clone)]
struct Job {
    operation_id: String,
    match_id: String,
    phase: String,
    status: Option<u16>,
    error: Option<String>,
    fingerprint: String,
    token: String,
    account: String,
    resource: String,
    cpu: bool,
}

#[derive(Serialize)]
pub(crate) struct JobView {
    operation_id: String,
    match_id: String,
    phase: String,
    status: Option<u16>,
    error: Option<String>,
    creation: bool,
    active: bool,
}
impl From<Job> for JobView {
    fn from(j: Job) -> Self {
        Self {
            active: false,
            creation: j.resource.starts_with("create:"),
            operation_id: j.operation_id,
            match_id: j.match_id,
            phase: j.phase,
            status: j.status,
            error: j.error,
        }
    }
}

pub(crate) struct AiWork {
    service_owner: std::sync::OnceLock<uuid::Uuid>,
    connection: ConnectionManager,
    observation_client: redis::Client,
    slots: Arc<Semaphore>,
    commands: Arc<Semaphore>,
    global_limit: usize,
    engine_slots: Arc<Semaphore>,
    delivery_slots: Arc<Semaphore>,
}

impl AiWork {
    pub(crate) async fn recover_stopped(
        &self,
        owner: &crate::service_recovery::OwnerLock,
    ) -> Result<(), ApiError> {
        let mut conn = self.connection.clone();
        let mut cursor = 0u64;
        loop {
            let (next, keys): (u64, Vec<String>) = redis::cmd("SCAN")
                .arg(cursor)
                .arg("MATCH")
                .arg(format!("{PREFIX}job:*"))
                .arg("COUNT")
                .arg(128)
                .query_async(&mut conn)
                .await
                .map_err(|_| unavailable())?;
            for key in keys {
                let Some(raw) = self.raw(&key).await? else {
                    continue;
                };
                let job: Job = serde_json::from_str(&raw).map_err(|_| unavailable())?;
                if key != job_key(&job.account, &job.operation_id) {
                    return Err(unavailable());
                }
                if job.phase == "running" && owner.owns(&job.token) {
                    let _: i32 = self
                        .script(
                            FINISH,
                            &[
                                key,
                                lease_key(&job.token),
                                account_key(&job.account),
                                resource_key(&job.resource),
                                format!("{PREFIX}active"),
                                current_key(&job.account),
                            ],
                            &[
                                job.token.clone(),
                                "503".into(),
                                "ai_operation_uncertain".into(),
                                RETENTION.to_string(),
                                raw,
                                "1".into(),
                            ],
                        )
                        .await?;
                }
            }
            if next == 0 {
                break;
            }
            cursor = next;
        }
        self.recover_expired_claims(owner).await?;
        self.service_owner
            .set(owner.id())
            .map_err(|_| unavailable())
    }

    async fn recover_expired_claims(
        &self,
        owner: &crate::service_recovery::OwnerLock,
    ) -> Result<(), ApiError> {
        use redis::AsyncCommands;

        for kind in ["account", "match"] {
            let mut conn = self.connection.clone();
            let mut claims: redis::AsyncIter<'_, String> = conn
                .scan_match(format!("{PREFIX}{kind}:*"))
                .await
                .map_err(|_| unavailable())?;
            while let Some(key) = claims.next_item().await {
                let key = key.map_err(|_| unavailable())?;
                let Some(raw) = self.raw(&key).await? else {
                    continue;
                };
                let Some((job, token)) = raw.rsplit_once('|') else {
                    continue;
                };
                if !job.starts_with(&format!("{PREFIX}job:")) || !owner.owns(token) {
                    continue;
                }
                let _: i64 = self.script(
                    "if redis.call('GET',KEYS[1])~=ARGV[1] or redis.call('EXISTS',KEYS[2])==1 then return 0 end
                     redis.call('DEL',KEYS[1])
                     if redis.call('GET',KEYS[3])==ARGV[2] then redis.call('DEL',KEYS[3]) end
                     redis.call('ZREM',KEYS[4],ARGV[2])
                     return 1",
                    &[key, job.to_owned(), lease_key(token), format!("{PREFIX}active")],
                    &[raw.clone(), token.to_owned()],
                ).await?;
            }
        }
        Ok(())
    }

    pub async fn connect(url: &str, global: usize, local: usize) -> anyhow::Result<Self> {
        anyhow::ensure!(
            (1..=64).contains(&global) && (1..=global).contains(&local),
            "AI limits require 1 <= AI_MAX_PER_INSTANCE <= AI_MAX_IN_FLIGHT <= 64"
        );
        let config = ConnectionManagerConfig::new()
            .set_response_timeout(Some(Duration::from_millis(500)))
            .set_connection_timeout(Some(Duration::from_secs(2)))
            .set_number_of_retries(0);
        let observation_client = redis::Client::open(url)?;
        let connection =
            ConnectionManager::new_with_config(observation_client.clone(), config).await?;
        Ok(Self {
            service_owner: std::sync::OnceLock::new(),
            connection,
            observation_client,
            slots: Arc::new(Semaphore::new(local)),
            commands: Arc::new(Semaphore::new(32)),
            global_limit: global,
            engine_slots: Arc::new(Semaphore::new(4)),
            delivery_slots: Arc::new(Semaphore::new(32)),
        })
    }

    async fn script<T: redis::FromRedisValue>(
        &self,
        source: &str,
        keys: &[String],
        args: &[String],
    ) -> Result<T, ApiError> {
        let _permit = self
            .commands
            .clone()
            .try_acquire_owned()
            .map_err(|_| unavailable())?;
        let mut connection = self.connection.clone();
        let script = redis::Script::new(source);
        let mut invocation = script.prepare_invoke();
        for key in keys {
            invocation.key(key);
        }
        for arg in args {
            invocation.arg(arg);
        }
        tokio::time::timeout(
            Duration::from_millis(750),
            invocation.invoke_async(&mut connection),
        )
        .await
        .map_err(|_| unavailable())?
        .map_err(|_| unavailable())
    }

    pub(crate) async fn observe(&self, metrics: &crate::telemetry::Metrics) {
        let active = tokio::time::timeout(Duration::from_millis(750), async {
            let mut connection = self
                .observation_client
                .get_multiplexed_async_connection()
                .await?;
            redis::cmd("ZCARD")
                .arg(format!("{PREFIX}active"))
                .query_async::<i64>(&mut connection)
                .await
        })
        .await;
        if let Ok(Ok(active)) = active {
            metrics.ai_active.record(active, &[]);
            metrics.ai_limit.record(self.global_limit as i64, &[]);
            metrics
                .ai_sample_time
                .record(crate::telemetry::unix_time(), &[]);
        }
    }

    async fn raw(&self, key: &str) -> Result<Option<String>, ApiError> {
        self.script("return redis.call('GET', KEYS[1])", &[key.into()], &[])
            .await
    }

    async fn view(&self, raw: &str) -> Result<JobView, ApiError> {
        let mut job: Job = serde_json::from_str(raw).map_err(internal)?;
        if job.phase == "running"
            && self.raw(&lease_key(&job.token)).await?.as_deref() != Some(&job.token)
        {
            job.phase = "uncertain".into();
        }
        let key = job_key(&job.account, &job.operation_id);
        let active = !job.token.is_empty()
            && self.raw(&resource_key(&job.resource)).await?.as_deref()
                == Some(format!("{key}|{}", job.token).as_str());
        let mut view: JobView = job.into();
        view.active = active;
        Ok(view)
    }

    async fn current(&self, account: &str) -> Result<Option<String>, ApiError> {
        let Some(value) = self.raw(&current_key(account)).await? else {
            return Ok(None);
        };
        if value.starts_with('{') {
            return Ok(Some(value));
        }
        self.raw(&value).await
    }

    async fn active(&self, resource: &str) -> Result<Option<JobView>, ApiError> {
        let Some(key) = self.raw(&resource_key(resource)).await? else {
            return Ok(None);
        };
        let key = key.split('|').next().ok_or_else(unavailable)?;
        let Some(raw) = self.raw(key).await? else {
            return Err(unavailable());
        };
        Ok(Some(self.view(&raw).await?))
    }

    async fn run(
        self: &Arc<Self>,
        s: AppState,
        req: Request,
        next: Next,
        scope: Scope,
        id: String,
        fingerprint: String,
    ) -> Result<Response, ApiError> {
        let issued = validate_id(&id)?;
        let key = job_key(&scope.account, &id);
        if let Some(raw) = self.raw(&key).await? {
            let job: Job = serde_json::from_str(&raw).map_err(internal)?;
            if job.fingerprint != fingerprint {
                return Err(conflict("ai_operation_conflict"));
            }
            return Ok(pending(self.view(&raw).await?));
        }
        if scope.version.is_some() && scope.requested_version != scope.version {
            return Err(conflict("ai_operation_stale"));
        }
        let permit = if scope.cpu {
            &self.slots
        } else {
            &self.delivery_slots
        }
        .clone()
        .try_acquire_owned()
        .map_err(|_| {
            if scope.cpu {
                s.metrics.record_ai_admission("local_limit");
            }
            busy()
        })?;
        let job = Job {
            operation_id: id,
            match_id: scope.match_id.clone(),
            phase: "running".into(),
            status: None,
            error: None,
            fingerprint,
            token: match self.service_owner.get() {
                Some(owner) => format!("{owner}/{}", uuid::Uuid::new_v4()),
                None => uuid::Uuid::new_v4().to_string(),
            },
            account: scope.account.clone(),
            resource: scope.resource.clone(),
            cpu: scope.cpu,
        };
        let (reply, receive) = oneshot::channel();
        let owner = self.clone();
        // Ownership starts before the first Redis write, including admission acknowledgements.
        tokio::spawn(async move {
            let _permit = permit;
            let result = owner.execute(s, req, next, scope, job, issued).await;
            let _ = reply.send(result.unwrap_or_else(IntoResponse::into_response));
        });
        receive.await.map_err(internal)
    }

    async fn abort(&self, job: &Job) {
        loop {
            let result: Result<i32, _> = self
                .script(
                    ABORT,
                    &[
                        job_key(&job.account, &job.operation_id),
                        lease_key(&job.token),
                        account_key(&job.account),
                        resource_key(&job.resource),
                        format!("{PREFIX}active"),
                        format!("{PREFIX}records"),
                        format!("{PREFIX}records-account:{}", hashed(&job.account)),
                        current_key(&job.account),
                    ],
                    &[job.token.clone(), RETENTION.to_string()],
                )
                .await;
            if result.is_ok() {
                return;
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    }

    async fn execute(
        &self,
        s: AppState,
        mut req: Request,
        next: Next,
        scope: Scope,
        job: Job,
        issued: u64,
    ) -> Result<Response, ApiError> {
        let token = &job.token;
        let key = job_key(&job.account, &job.operation_id);
        let keys = vec![
            key.clone(),
            format!("{PREFIX}active"),
            account_key(&job.account),
            resource_key(&job.resource),
            format!("{PREFIX}records"),
            lease_key(token),
            current_key(&job.account),
            format!("{PREFIX}records-account:{}", hashed(&job.account)),
        ];
        let args = vec![
            serde_json::to_string(&job).map_err(internal)?,
            job.fingerprint.clone(),
            issued.to_string(),
            self.global_limit.to_string(),
            token.clone(),
            RETENTION.to_string(),
            MAX_RECORDS.to_string(),
            LEASE_MS.to_string(),
            if job.cpu { "1" } else { "0" }.into(),
            if job.resource.starts_with("create:") {
                "1"
            } else {
                "0"
            }
            .into(),
        ];
        let seeded: Result<i32, _> = self
            .script(
                "return redis.call('SET', KEYS[1], ARGV[1], 'NX', 'PX', ARGV[2]) and 1 or 0",
                &[lease_key(token)],
                &[token.clone(), LEASE_MS.to_string()],
            )
            .await;
        if !matches!(seeded, Ok(1)) {
            self.abort(&job).await;
            return Err(unavailable());
        }
        let acquired: Result<(i32, String), _> = self.script(ACQUIRE, &keys, &args).await;
        let (code, raw) = match acquired {
            Ok(value) => value,
            Err(error) => {
                self.abort(&job).await;
                return Err(error);
            }
        };
        if job.cpu {
            let outcome = match code {
                1 => Some("admitted"),
                0 => Some("shared_limit"),
                _ => None,
            };
            if let Some(outcome) = outcome {
                s.metrics.record_ai_admission(outcome);
            }
        }
        if code != 1 {
            self.abort(&job).await;
            return match code {
                0 => Err(busy()),
                2 => Ok(pending(self.view(&raw).await?)),
                3 => Err(conflict("ai_operation_running")),
                -2 => Err(conflict("ai_operation_conflict")),
                -3 => Err(conflict("ai_operation_expired")),
                -5 => Err(conflict("ai_operation_uncertain")),
                _ => Err(unavailable()),
            };
        }
        req.extensions_mut().insert(WriteFence {
            key: lease_key(token),
            token: token.clone(),
            match_id: job.match_id.clone(),
        });
        let work = async {
            if let Some(version) = scope.version {
                let found = s.match_store.load_match(&job.match_id).await?;
                if found.as_ref().map(|(_, v)| *v) != Some(version) {
                    return Err(conflict("ai_operation_stale"));
                }
            }
            Ok(next.run(req).await)
        };
        let work = std::panic::AssertUnwindSafe(work).catch_unwind();
        tokio::pin!(work);
        let response = loop {
            tokio::select! {
                result = &mut work => break match result { Ok(Ok(r)) => r, Ok(Err(e)) => e.into_response(), Err(_) => internal("AI operation panicked").into_response() },
                _ = tokio::time::sleep(Duration::from_secs(10)) => {
                    let _: Result<i32, _> = self.script(RENEW, &[lease_key(token), account_key(&job.account), resource_key(&job.resource), format!("{PREFIX}active"), key.clone(), current_key(&job.account), format!("{PREFIX}records")], &[token.clone(), LEASE_MS.to_string(), RETENTION.to_string(), if job.cpu { "1" } else { "0" }.into()]).await;
                }
            }
        };
        let status = response.status();
        let (parts, body) = response.into_parts();
        let bytes = to_bytes(body, 16 * 1024 * 1024).await;
        let error = bytes
            .as_ref()
            .ok()
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(b).ok())
            .and_then(|v| {
                v.get("error")
                    .and_then(|e| e.as_str())
                    .map(|e| e.chars().take(512).collect::<String>())
            })
            .unwrap_or_default();
        let uncertain = bytes.is_err()
            || (status.is_server_error()
                && error != crate::error::ENGINE_STEP_FAILED
                && !matches!(error.as_str(), "resource_busy" | "protection_unavailable"));
        let response = match bytes {
            Ok(bytes) => Response::from_parts(parts, Body::from(bytes)),
            Err(e) => internal(e).into_response(),
        };
        let status = response.status();
        loop {
            let result: Result<i32, _> = self
                .script(
                    FINISH,
                    &[
                        key.clone(),
                        lease_key(token),
                        account_key(&job.account),
                        resource_key(&job.resource),
                        format!("{PREFIX}active"),
                        current_key(&job.account),
                    ],
                    &[
                        token.clone(),
                        status.as_u16().to_string(),
                        error.clone(),
                        RETENTION.to_string(),
                        serde_json::to_string(&job).map_err(internal)?,
                        if uncertain { "1" } else { "0" }.into(),
                    ],
                )
                .await;
            if result.is_ok() {
                break;
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        Ok(response)
    }
}

fn hashed(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
fn job_key(account: &str, id: &str) -> String {
    format!("{PREFIX}job:{}:{id}", hashed(account))
}
fn lease_key(token: &str) -> String {
    format!("{PREFIX}lease:{token}")
}
fn account_key(account: &str) -> String {
    format!("{PREFIX}account:{}", hashed(account))
}
fn resource_key(resource: &str) -> String {
    format!("{PREFIX}match:{}", hashed(resource))
}
fn current_key(account: &str) -> String {
    format!("{PREFIX}current:{}", hashed(account))
}
fn conflict(marker: &str) -> ApiError {
    ApiError(StatusCode::CONFLICT, marker.into())
}
fn pending(view: JobView) -> Response {
    (StatusCode::ACCEPTED, Json(view)).into_response()
}
fn validate_id(id: &str) -> Result<u64, ApiError> {
    let (time, uuid) = id
        .split_once('-')
        .ok_or_else(|| bad_request("ai_operation_id_required"))?;
    let time: u64 = time
        .parse()
        .map_err(|_| bad_request("ai_operation_id_required"))?;
    if id.len() > 64
        || time.to_string() != id[..id.find('-').unwrap()]
        || uuid::Uuid::parse_str(uuid).is_err()
    {
        return Err(bad_request("ai_operation_id_required"));
    }
    Ok(time)
}

struct Scope {
    account: String,
    resource: String,
    match_id: String,
    version: Option<Version>,
    requested_version: Option<Version>,
    cpu: bool,
}

pub(crate) async fn boundary(State(s): State<AppState>, req: Request, next: Next) -> Response {
    match inspect(&s, req, next).await {
        Ok(r) => r,
        Err(e) => e.into_response(),
    }
}
async fn inspect(s: &AppState, mut req: Request, next: Next) -> Result<Response, ApiError> {
    let route = req
        .extensions()
        .get::<MatchedPath>()
        .map(|p| p.as_str())
        .unwrap_or("")
        .to_string();
    let create = req.method() == Method::POST
        && matches!(
            route.as_str(),
            "/v1/matches" | "/internal/playground/matches"
        );
    let existing = matches!(
        route.as_str(),
        "/v1/matches/{id}"
            | "/v1/matches/{id}/action"
            | "/v1/matches/{id}/answer"
            | "/v1/matches/{id}/concede"
    );
    if !create && !existing {
        return Ok(next.run(req).await);
    }
    let bytes = if create || req.method() == Method::POST {
        let body = std::mem::replace(req.body_mut(), Body::empty());
        let bytes = to_bytes(body, 64 * 1024)
            .await
            .map_err(|_| bad_request("request too large"))?;
        *req.body_mut() = Body::from(bytes.clone());
        bytes
    } else {
        axum::body::Bytes::new()
    };
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap_or_default();
    let creation_is_ai = create && body.get("bot").is_some_and(|v| !v.is_null());
    let tracked = req.headers().contains_key("Idempotency-Key");
    if create && !creation_is_ai && !tracked {
        return Ok(next.run(req).await);
    }
    let mut is_ai = creation_is_ai;
    let (mut parts, request_body) = req.into_parts();
    let user = if parts
        .headers
        .contains_key(axum::http::header::AUTHORIZATION)
    {
        Some(AuthUser::from_request_parts(&mut parts, s).await?)
    } else {
        None
    };
    let mut req = Request::from_parts(parts, request_body);
    let account = user
        .as_ref()
        .map(|u| u.id.to_string())
        .unwrap_or_else(|| "playground".into());
    let (match_id, version, resource) = if create {
        if route == "/v1/matches" && user.is_none() {
            return Err(ApiError(StatusCode::UNAUTHORIZED, "unauthorized".into()));
        }
        (
            uuid::Uuid::new_v4().simple().to_string(),
            None,
            format!("create:{account}"),
        )
    } else {
        let params = req
            .extract_parts::<RawPathParams>()
            .await
            .map_err(|_| bad_request("invalid match path"))?;
        let id = params
            .iter()
            .find(|(key, _)| *key == "id")
            .ok_or_else(|| bad_request("invalid match path"))?
            .1
            .to_string();
        let (record, version) = match matches::load_for(s, &id, user.as_ref()).await {
            Ok(pair) => pair,
            Err(error) if error.0 == StatusCode::NOT_FOUND && req.method() == Method::GET => {
                if let Some(raw) = s.ai_work.current(&account).await? {
                    let view = s.ai_work.view(&raw).await?;
                    if view.match_id == id && view.phase == "running" {
                        return Ok(pending(view));
                    }
                }
                return Err(error);
            }
            Err(error) => return Err(error),
        };
        is_ai = record.origin.bot.is_some();
        if !is_ai && (req.method() != Method::POST || !tracked) {
            if req.method() == Method::GET
                && let Some(job) = s.ai_work.active(&id).await?
            {
                return Ok(pending(job));
            }
            return Ok(next.run(req).await);
        }
        if (req.method() == Method::GET || route.ends_with("/concede"))
            && let Some(job) = s.ai_work.active(&id).await?
        {
            if route.ends_with("/concede") {
                return Err(conflict("ai_operation_running"));
            }
            return Ok(pending(job));
        }
        if req.method() == Method::GET {
            let registry = s.registry.clone();
            let needs_heal = cpu(s, move || {
                let (_, projection) = live_match::run_step(
                    &registry,
                    live_match::EngineInput::step(record.cont.clone(), live_match::StepOp::Read),
                )?;
                Ok::<_, live_match::StepError>(crate::handlers::bot_drive::stranded_on_bot(
                    record.origin.bot,
                    &projection.output,
                ))
            })
            .await??;
            if !needs_heal {
                return Ok(next.run(req).await);
            }
        }
        (id.clone(), Some(version), id)
    };
    let id = if req.method() == Method::GET {
        format!(
            "{}-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(internal)?
                .as_millis(),
            uuid::Uuid::new_v4()
        )
    } else {
        req.headers()
            .get("Idempotency-Key")
            .and_then(|h| h.to_str().ok())
            .ok_or_else(|| bad_request("ai_operation_id_required"))?
            .to_string()
    };
    let cpu = is_ai && !route.ends_with("/concede");
    let fingerprint = hashed(&format!(
        "{}:{route}:{resource}:{}:{:?}",
        req.method(),
        body,
        req.headers().get("X-Match-Revision")
    ));
    let requested_version = if req.method() == Method::GET {
        version
    } else {
        req.headers()
            .get("X-Match-Revision")
            .and_then(|h| h.to_str().ok())
            .and_then(|h| h.parse().ok())
    };
    s.ai_work
        .run(
            s.clone(),
            req,
            next,
            Scope {
                account,
                resource,
                match_id,
                version,
                requested_version,
                cpu,
            },
            id,
            fingerprint,
        )
        .await
}

pub(crate) async fn status(
    State(s): State<AppState>,
    req: Request,
) -> Result<Json<Option<JobView>>, ApiError> {
    let (mut parts, _) = req.into_parts();
    let account = if !s.request_policy.production
        && !parts
            .headers
            .contains_key(axum::http::header::AUTHORIZATION)
    {
        "playground".to_string()
    } else {
        AuthUser::from_request_parts(&mut parts, &s)
            .await?
            .id
            .to_string()
    };
    let params = RawPathParams::from_request_parts(&mut parts, &s)
        .await
        .map_err(|_| bad_request("invalid operation path"))?;
    let id = params
        .iter()
        .find(|(key, _)| *key == "id")
        .ok_or_else(|| bad_request("invalid operation path"))?
        .1;
    if id == "current" {
        let Some(raw) = s.ai_work.current(&account).await? else {
            return Ok(Json(None));
        };
        return Ok(Json(Some(s.ai_work.view(&raw).await?)));
    }
    let issued = validate_id(id)?;
    let key = job_key(&account, id);
    if let Some(raw) = s.ai_work.raw(&key).await? {
        return Ok(Json(Some(s.ai_work.view(&raw).await?)));
    }
    if let Some(raw) = s.ai_work.current(&account).await? {
        let job: Job = serde_json::from_str(&raw).map_err(internal)?;
        if job.operation_id == id {
            return Ok(Json(Some(s.ai_work.view(&raw).await?)));
        }
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(internal)?
        .as_millis();
    if u128::from(issued) + 60_000 < now {
        return Ok(Json(Some(JobView {
            operation_id: id.into(),
            match_id: String::new(),
            phase: "expired".into(),
            status: None,
            error: None,
            creation: false,
            active: false,
        })));
    }
    crate::rate_limit::require(
        &s.rate_limiter,
        &[crate::rate_limit::Budget::new(
            "ai-unseen-receipt",
            &account,
            15,
            60,
        )],
    )
    .await?;
    let job = Job {
        operation_id: id.into(),
        match_id: String::new(),
        phase: "rejected".into(),
        status: Some(409),
        error: Some("ai_operation_not_accepted".into()),
        fingerprint: String::new(),
        token: String::new(),
        account: account.clone(),
        resource: String::new(),
        cpu: false,
    };
    let mut uncertain = job.clone();
    uncertain.phase = "uncertain".into();
    uncertain.status = None;
    uncertain.error = Some("ai_operation_uncertain".into());
    let raw: String = s
        .ai_work
        .script(
            RESOLVE,
            &[
                job_key(&account, id),
                format!("{PREFIX}records"),
                format!("{PREFIX}records-account:{}", hashed(&account)),
            ],
            &[
                serde_json::to_string(&job).map_err(internal)?,
                RETENTION.to_string(),
                MAX_RECORDS.to_string(),
                serde_json::to_string(&uncertain).map_err(internal)?,
            ],
        )
        .await?;
    if raw.is_empty() {
        return Err(unavailable());
    }
    Ok(Json(Some(s.ai_work.view(&raw).await?)))
}

pub(crate) fn guarded(mut s: AppState, fence: Option<axum::Extension<WriteFence>>) -> AppState {
    if let Some(axum::Extension(fence)) = fence {
        s.match_store = Arc::new(GuardedStore {
            inner: s.match_store.clone(),
            fence,
        });
    }
    s
}
struct GuardedStore {
    inner: Arc<dyn MatchStore>,
    fence: WriteFence,
}
#[async_trait::async_trait]
impl MatchStore for GuardedStore {
    async fn complete_legacy_finalization(
        &self,
        id: &str,
        version: Version,
    ) -> Result<(), StoreError> {
        self.inner.complete_legacy_finalization(id, version).await
    }

    async fn recording_mode(&self) -> Result<live_match::RecordingMode, StoreError> {
        self.inner.recording_mode().await
    }

    async fn complete_recording_delivery(
        &self,
        id: &str,
        recording_id: uuid::Uuid,
        version: Version,
    ) -> Result<(), StoreError> {
        self.inner
            .complete_recording_delivery(id, recording_id, version)
            .await
    }

    async fn new_match(&self, record: MatchRecord) -> Result<(String, Version), StoreError> {
        self.inner.new_match_guarded(record, &self.fence).await
    }
    async fn load_match(&self, id: &str) -> Result<Option<(MatchRecord, Version)>, StoreError> {
        self.inner.load_match(id).await
    }
    async fn store_match(
        &self,
        id: &str,
        record: MatchRecord,
        version: Version,
    ) -> Result<Version, StoreError> {
        self.inner
            .store_match_guarded(id, record, version, &self.fence)
            .await
    }
}

pub(crate) async fn cpu<T: Send + 'static>(
    s: &AppState,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, ApiError> {
    let permit = s
        .ai_work
        .engine_slots
        .clone()
        .try_acquire_owned()
        .map_err(|_| busy())?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        work()
    })
    .await
    .map_err(internal)
}

#[cfg(test)]
#[path = "ai_work_tests.rs"]
mod tests;
