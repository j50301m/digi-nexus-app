//! Shared sliding windows and bounded admission before expensive work.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::http::StatusCode;
use redis::aio::{ConnectionManager, ConnectionManagerConfig};
use sha2::{Digest, Sha256};
use tokio::sync::Semaphore;

use crate::error::ApiError;

const WINDOW_SCRIPT: &str = r#"
local t = redis.call('TIME')
local now = t[1] * 1000 + math.floor(t[2] / 1000)
for i, key in ipairs(KEYS) do
    local window = tonumber(ARGV[i * 2])
    redis.call('ZREMRANGEBYSCORE', key, '-inf', now - window)
    if redis.call('ZCARD', key) >= tonumber(ARGV[i * 2 - 1]) then
        return 0
    end
end
for i, key in ipairs(KEYS) do
    redis.call('ZADD', key, now, ARGV[#KEYS * 2 + 1])
    redis.call('PEXPIRE', key, ARGV[i * 2])
end
return 1
"#;

#[derive(Clone)]
pub(crate) struct Budget {
    pub(crate) key: String,
    pub(crate) max: usize,
    pub(crate) window: Duration,
}

impl Budget {
    pub(crate) fn new(scope: &str, identity: &str, max: usize, seconds: u64) -> Self {
        Self {
            key: format!(
                "diginexus:{{abuse}}:{scope}:{:x}",
                Sha256::digest(identity.as_bytes())
            ),
            max,
            window: Duration::from_secs(seconds),
        }
    }
}

struct Entry {
    window: Duration,
    hits: VecDeque<Instant>,
}

#[derive(Default)]
struct LocalWindows(Mutex<HashMap<String, Entry>>);

impl LocalWindows {
    fn check(&self, budgets: &[Budget]) -> bool {
        let now = Instant::now();
        let mut map = self.0.lock().unwrap_or_else(|e| e.into_inner());
        map.retain(|_, e| {
            while e
                .hits
                .front()
                .is_some_and(|t| now.duration_since(*t) >= e.window)
            {
                e.hits.pop_front();
            }
            !e.hits.is_empty()
        });
        let new_keys = budgets.iter().filter(|b| !map.contains_key(&b.key)).count();
        if map.len() + new_keys > 2048
            || budgets
                .iter()
                .any(|b| map.get(&b.key).is_some_and(|e| e.hits.len() >= b.max))
        {
            return false;
        }
        for b in budgets {
            let e = map.entry(b.key.clone()).or_insert_with(|| Entry {
                window: b.window,
                hits: VecDeque::new(),
            });
            e.hits.push_back(now);
        }
        true
    }
}

pub(crate) struct RateLimiter {
    pub(crate) connection: Option<ConnectionManager>,
    local: LocalWindows,
    health_windows: LocalWindows,
    pub(crate) health: Arc<Semaphore>,
    pub(crate) commands: Arc<Semaphore>,
    pub(crate) requests: Arc<Semaphore>,
    pub(crate) passwords: Arc<Semaphore>,
    pub(crate) sockets: Arc<Semaphore>,
}

impl RateLimiter {
    pub(crate) async fn connect(url: &str) -> anyhow::Result<Self> {
        let client = redis::Client::open(url)?;
        let config = ConnectionManagerConfig::new()
            .set_number_of_retries(0)
            .set_connection_timeout(Some(Duration::from_millis(500)))
            .set_response_timeout(Some(Duration::from_millis(500)))
            .set_concurrency_limit(64);
        let connection = ConnectionManager::new_with_config(client, config).await?;
        Ok(Self::build(Some(connection)))
    }

    fn build(connection: Option<ConnectionManager>) -> Self {
        Self {
            connection,
            local: LocalWindows::default(),
            health_windows: LocalWindows::default(),
            health: Arc::new(Semaphore::new(4)),
            commands: Arc::new(Semaphore::new(64)),
            requests: Arc::new(Semaphore::new(128)),
            passwords: Arc::new(Semaphore::new(2)),
            sockets: Arc::new(Semaphore::new(256)),
        }
    }

    #[cfg(test)]
    pub(crate) fn new() -> Self {
        Self::build(None)
    }

    pub(crate) async fn check(&self, budgets: &[Budget]) -> Result<bool, ApiError> {
        let Some(connection) = &self.connection else {
            return Ok(self.local.check(budgets));
        };
        let _permit = self.commands.try_acquire().map_err(|_| unavailable())?;
        let mut connection = connection.clone();
        let script = redis::Script::new(WINDOW_SCRIPT);
        let mut invocation = script.prepare_invoke();
        for b in budgets {
            invocation.key(&b.key);
        }
        for b in budgets {
            invocation.arg(b.max).arg(b.window.as_millis() as u64);
        }
        invocation.arg(uuid::Uuid::new_v4().to_string());
        let result: Result<i32, _> = tokio::time::timeout(
            Duration::from_millis(750),
            invocation.invoke_async(&mut connection),
        )
        .await
        .map_err(|_| unavailable())?;
        result.map(|v| v == 1).map_err(|_| unavailable())
    }

    pub(crate) fn health_read(&self, ip: &str) -> bool {
        self.health_windows.check(&[
            Budget::new("health-service", "all", 1200, 60),
            Budget::new("health-ip", ip, 600, 60),
        ])
    }

    pub(crate) fn fallback_read(&self, ip: &str) -> bool {
        self.local.check(&[
            Budget::new("fallback-service", "all", 1200, 60),
            Budget::new("fallback-ip", ip, 300, 60),
        ])
    }
}

pub(crate) fn unavailable() -> ApiError {
    ApiError(
        StatusCode::SERVICE_UNAVAILABLE,
        "protection_unavailable".into(),
    )
}

pub(crate) fn busy() -> ApiError {
    ApiError(StatusCode::SERVICE_UNAVAILABLE, "resource_busy".into())
}

pub(crate) fn limited() -> ApiError {
    ApiError(StatusCode::TOO_MANY_REQUESTS, "too many requests".into())
}

pub(crate) async fn require(rl: &RateLimiter, budgets: &[Budget]) -> Result<(), ApiError> {
    if rl.check(budgets).await? {
        Ok(())
    } else {
        Err(limited())
    }
}

pub(crate) mod policy {
    use super::*;

    pub(crate) async fn login(rl: &RateLimiter, email: &str, ip: &str) -> Result<bool, ApiError> {
        if !rl.check(&[Budget::new("login-ip", ip, 120, 60)]).await? {
            return Ok(false);
        }
        rl.check(&[Budget::new("login-email", email, 5, 60)]).await
    }

    pub(crate) async fn delete_account(
        rl: &RateLimiter,
        account: &str,
        _ip: &str,
    ) -> Result<bool, ApiError> {
        rl.check(&[Budget::new("erase-account", account, 5, 60)])
            .await
    }

    pub(crate) async fn register(rl: &RateLimiter, ip: &str) -> Result<bool, ApiError> {
        rl.check(&[Budget::new("register-ip", ip, 10, 60)]).await
    }

    pub(crate) async fn mail(rl: &RateLimiter, account: &str, ip: &str) -> Result<bool, ApiError> {
        if !rl
            .check(&[
                Budget::new("mail-service", "all", 1000, 86400),
                Budget::new("mail-ip", ip, 100, 86400),
            ])
            .await?
        {
            return Ok(false);
        }
        mail_account(rl, account).await
    }

    pub(crate) async fn mail_request(
        rl: &RateLimiter,
        email: &str,
        ip: &str,
    ) -> Result<bool, ApiError> {
        if !rl
            .check(&[
                Budget::new("mail-service", "all", 1000, 86400),
                Budget::new("mail-ip", ip, 100, 86400),
            ])
            .await?
        {
            return Ok(false);
        }
        rl.check(&[
            Budget::new("mail-request-cooldown", email, 1, 60),
            Budget::new("mail-request-day", email, 10, 86400),
        ])
        .await
    }

    pub(crate) async fn mail_account(rl: &RateLimiter, account: &str) -> Result<bool, ApiError> {
        rl.check(&[
            Budget::new("mail-cooldown", account, 1, 60),
            Budget::new("mail-day", account, 10, 86400),
        ])
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn rejected_attempt_does_not_charge_other_windows() {
        let rl = RateLimiter::new();
        let a = Budget::new("test", "a", 1, 60);
        let b = Budget::new("test", "b", 1, 60);
        assert!(rl.check(std::slice::from_ref(&a)).await.unwrap());
        assert!(!rl.check(&[a, b.clone()]).await.unwrap());
        assert!(rl.check(&[b]).await.unwrap());
    }

    #[test]
    fn fallback_rejects_new_identities_at_capacity_without_resetting_live_limits() {
        let windows = LocalWindows::default();
        for i in 0..2048 {
            assert!(windows.check(&[Budget::new("test", &i.to_string(), 1, 60)]));
        }
        assert!(!windows.check(&[Budget::new("test", "extra", 1, 60)]));
        assert!(!windows.check(&[Budget::new("test", "0", 1, 60)]));
        assert_eq!(windows.0.lock().unwrap().len(), 2048);
    }
}
