//! Expiring shared connection slots survive crashes without accumulating reservations.

use crate::error::ApiError;
use crate::rate_limit::{Budget, RateLimiter, limited, unavailable};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Notify;

fn marker(token: &str) -> String {
    format!("diginexus:{{abuse}}:connection-token:{token}")
}

const SCRIPT: &str = r#"
local marker = KEYS[#KEYS]
if redis.call('EXISTS', marker) == 0 then return 0 end
local t = redis.call('TIME')
local now = t[1] * 1000 + math.floor(t[2] / 1000)
for i = 1, #KEYS - 1 do
    local key = KEYS[i]
    redis.call('ZREMRANGEBYSCORE', key, '-inf', now)
    local exists = redis.call('ZSCORE', key, ARGV[1])
    if ARGV[2] == 'renew' and not exists then return 0 end
    if not exists and redis.call('ZCARD', key) >= tonumber(ARGV[i + 2]) then return 0 end
end
for i = 1, #KEYS - 1 do
    redis.call('ZADD', KEYS[i], now + 30000, ARGV[1])
    redis.call('PEXPIRE', KEYS[i], 30000)
end
redis.call('PEXPIRE', marker, 30000)
return 1
"#;

const RELEASE: &str = r#"
redis.call('DEL', KEYS[#KEYS])
for i = 1, #KEYS - 1 do redis.call('ZREM', KEYS[i], ARGV[1]) end
return 1
"#;

pub(crate) struct SocketLease {
    task: Option<tokio::task::JoinHandle<()>>,
    limiter: Arc<RateLimiter>,
    budgets: Vec<Budget>,
    token: String,
}

impl RateLimiter {
    async fn lease_update(
        &self,
        budgets: &[Budget],
        token: &str,
        renew: bool,
    ) -> Result<bool, ApiError> {
        let Some(connection) = &self.connection else {
            return Ok(true);
        };
        let _permit = self.commands.try_acquire().map_err(|_| unavailable())?;
        let mut connection = connection.clone();
        let script = redis::Script::new(SCRIPT);
        let mut call = script.prepare_invoke();
        for b in budgets {
            call.key(&b.key);
        }
        call.key(marker(token));
        call.arg(token).arg(if renew { "renew" } else { "acquire" });
        for b in budgets {
            call.arg(b.max);
        }
        let result: Result<i32, _> = tokio::time::timeout(
            Duration::from_millis(750),
            call.invoke_async(&mut connection),
        )
        .await
        .map_err(|_| unavailable())?;
        result.map(|v| v == 1).map_err(|_| unavailable())
    }

    async fn release_lease(&self, budgets: &[Budget], token: &str) -> Result<(), ApiError> {
        let Some(mut connection) = self.connection.clone() else {
            return Ok(());
        };
        let _permit = self.commands.try_acquire().map_err(|_| unavailable())?;
        let script = redis::Script::new(RELEASE);
        let mut call = script.prepare_invoke();
        for b in budgets {
            call.key(&b.key);
        }
        call.key(marker(token)).arg(token);
        let result: Result<i32, _> = tokio::time::timeout(
            Duration::from_millis(750),
            call.invoke_async(&mut connection),
        )
        .await
        .map_err(|_| unavailable())?;
        result.map(|_| ()).map_err(|_| unavailable())
    }
}

impl SocketLease {
    pub(crate) fn pending(limiter: Arc<RateLimiter>, budgets: Vec<Budget>) -> Self {
        Self {
            task: None,
            limiter,
            budgets,
            token: uuid::Uuid::new_v4().to_string(),
        }
    }

    async fn seed(&self) -> Result<(), ApiError> {
        if let Some(mut connection) = self.limiter.connection.clone() {
            let _permit = self
                .limiter
                .commands
                .try_acquire()
                .map_err(|_| unavailable())?;
            let result: Result<(), _> = tokio::time::timeout(
                Duration::from_millis(750),
                redis::cmd("SET")
                    .arg(marker(&self.token))
                    .arg("pending")
                    .arg("PX")
                    .arg(30000)
                    .query_async(&mut connection),
            )
            .await
            .map_err(|_| unavailable())?;
            result.map_err(|_| unavailable())?;
        }
        Ok(())
    }

    pub(crate) async fn activate(&mut self, closed: Arc<Notify>) -> Result<(), ApiError> {
        // Acquisition requires a seeded marker; release prevents delayed publication.
        self.seed().await?;
        if !self
            .limiter
            .lease_update(&self.budgets, &self.token, false)
            .await?
        {
            return Err(limited());
        }
        let (rl, keys, id) = (
            self.limiter.clone(),
            self.budgets.clone(),
            self.token.clone(),
        );
        self.task = Some(tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(10)).await;
                if !matches!(rl.lease_update(&keys, &id, true).await, Ok(true)) {
                    closed.notify_one();
                    break;
                }
            }
        }));
        Ok(())
    }

    pub(crate) async fn acquire(
        limiter: Arc<RateLimiter>,
        budgets: Vec<Budget>,
        closed: Arc<Notify>,
    ) -> Result<Self, ApiError> {
        let mut lease = Self::pending(limiter, budgets);
        lease.activate(closed).await?;
        Ok(lease)
    }

    pub(crate) async fn release(&mut self) -> Result<(), ApiError> {
        if let Some(task) = self.task.take() {
            task.abort();
        }
        self.limiter
            .release_lease(&self.budgets, &self.token)
            .await?;
        self.budgets.clear();
        Ok(())
    }
}

impl Drop for SocketLease {
    fn drop(&mut self) {
        if let Some(task) = self.task.take() {
            task.abort();
        }
        if self.budgets.is_empty() {
            return;
        }
        let (limiter, keys, token) = (
            self.limiter.clone(),
            self.budgets.clone(),
            self.token.clone(),
        );
        tokio::spawn(async move {
            let _ = limiter.release_lease(&keys, &token).await;
        });
    }
}

/// Serialize attach/disconnect across API instances, within their bounded lifecycle deadline.
pub(crate) struct AccountGate {
    connection: Option<redis::aio::ConnectionManager>,
    key: String,
    token: String,
}

impl AccountGate {
    pub(crate) async fn acquire(limiter: &RateLimiter, account: &str) -> Result<Self, ApiError> {
        let key = Budget::new("connection-lifecycle", account, 1, 30).key;
        let token = uuid::Uuid::new_v4().to_string();
        let mut connection = limiter.connection.clone();
        if let Some(conn) = &mut connection {
            tokio::time::timeout(Duration::from_secs(2), async {
                loop {
                    let _permit = limiter.commands.try_acquire().map_err(|_| unavailable())?;
                    let acquired: Option<String> = redis::cmd("SET")
                        .arg(&key)
                        .arg(&token)
                        .arg("NX")
                        .arg("PX")
                        .arg(30000)
                        .query_async(conn)
                        .await
                        .map_err(|_| unavailable())?;
                    if acquired.is_some() {
                        return Ok::<_, ApiError>(());
                    }
                    drop(_permit);
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
            })
            .await
            .map_err(|_| unavailable())??;
        }
        Ok(Self {
            connection,
            key,
            token,
        })
    }
}

impl Drop for AccountGate {
    fn drop(&mut self) {
        if let Some(mut connection) = self.connection.take() {
            let (key, token) = (self.key.clone(), self.token.clone());
            tokio::spawn(async move {
                let script = redis::Script::new(
                    "if redis.call('GET', KEYS[1]) == ARGV[1] then return redis.call('DEL', KEYS[1]) end return 0",
                );
                let _: Result<i32, _> = script
                    .key(key)
                    .arg(token)
                    .invoke_async(&mut connection)
                    .await;
            });
        }
    }
}

impl RateLimiter {
    pub(crate) async fn connected_elsewhere(&self, account: &str) -> Result<bool, ApiError> {
        let Some(mut connection) = self.connection.clone() else {
            return Ok(false);
        };
        let _permit = self.commands.try_acquire().map_err(|_| unavailable())?;
        let script = redis::Script::new(
            r#"
            local t = redis.call('TIME')
            local now = t[1] * 1000 + math.floor(t[2] / 1000)
            redis.call('ZREMRANGEBYSCORE', KEYS[1], '-inf', now)
            return redis.call('ZCARD', KEYS[1])
        "#,
        );
        let count: usize = script
            .key(Budget::new("connections-account", account, 4, 30).key)
            .invoke_async(&mut connection)
            .await
            .map_err(|_| unavailable())?;
        Ok(count > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore = "requires isolated ABUSE_TEST_REDIS_URL"]
    async fn shared_connection_slots_release_expire_and_refuse_lost_renewal() {
        use redis::AsyncCommands;
        let url = std::env::var("ABUSE_TEST_REDIS_URL").unwrap();
        let a = Arc::new(RateLimiter::connect(&url).await.unwrap());
        let b = Arc::new(RateLimiter::connect(&url).await.unwrap());
        let budget = Budget::new("lease-control", &uuid::Uuid::new_v4().to_string(), 1, 30);
        let closed = Arc::new(Notify::new());
        let mut lease = SocketLease::acquire(a.clone(), vec![budget.clone()], closed.clone())
            .await
            .unwrap();
        assert_eq!(
            SocketLease::acquire(b.clone(), vec![budget.clone()], closed.clone())
                .await
                .err()
                .unwrap()
                .0,
            axum::http::StatusCode::TOO_MANY_REQUESTS
        );
        lease.release().await.unwrap();
        let mut replacement = SocketLease::acquire(b.clone(), vec![budget.clone()], closed)
            .await
            .unwrap();
        let mut connection = redis::Client::open(url)
            .unwrap()
            .get_multiplexed_async_connection()
            .await
            .unwrap();
        let _: () = connection
            .zadd(&budget.key, &replacement.token, 1)
            .await
            .unwrap();
        assert!(
            !b.lease_update(std::slice::from_ref(&budget), &replacement.token, true)
                .await
                .unwrap()
        );
        let mut next = SocketLease::acquire(a, vec![budget], Arc::new(Notify::new()))
            .await
            .unwrap();
        replacement.release().await.unwrap();
        next.release().await.unwrap();
    }
    #[tokio::test]
    #[ignore = "requires isolated ABUSE_TEST_REDIS_URL"]
    async fn released_tokens_cannot_be_republished_by_late_acquire_or_renewal() {
        use redis::AsyncCommands;
        let limiter = Arc::new(
            RateLimiter::connect(&std::env::var("ABUSE_TEST_REDIS_URL").unwrap())
                .await
                .unwrap(),
        );
        let budget = Budget::new("late-control", &uuid::Uuid::new_v4().to_string(), 1, 30);
        let mut lease = SocketLease::pending(limiter.clone(), vec![budget.clone()]);
        lease.seed().await.unwrap();
        assert!(
            limiter
                .lease_update(&lease.budgets, &lease.token, false)
                .await
                .unwrap()
        );
        let keys = lease.budgets.clone();
        lease.release().await.unwrap();
        assert!(
            !limiter
                .lease_update(&keys, &lease.token, false)
                .await
                .unwrap()
        );
        assert!(
            !limiter
                .lease_update(&keys, &lease.token, true)
                .await
                .unwrap()
        );
        let mut connection = limiter.connection.clone().unwrap();
        assert_eq!(connection.zcard::<_, usize>(budget.key).await.unwrap(), 0);
    }

    #[tokio::test]
    #[ignore = "requires isolated ABUSE_TEST_REDIS_URL"]
    async fn an_unacknowledged_acquisition_keeps_a_releasable_owned_token() {
        use redis::AsyncCommands;
        let limiter = Arc::new(
            RateLimiter::connect(&std::env::var("ABUSE_TEST_REDIS_URL").unwrap())
                .await
                .unwrap(),
        );
        let budget = Budget::new("ack-control", &uuid::Uuid::new_v4().to_string(), 1, 30);
        let mut lease = SocketLease::pending(limiter.clone(), vec![budget.clone()]);
        lease.seed().await.unwrap();
        // Delay acknowledgement after the real publication on the owned Redis server.
        let delayed = SCRIPT.replace(
            "return 1",
            "local sum = 0; for i = 1, 50000000 do sum = sum + i end; return 1",
        );
        let script = redis::Script::new(&delayed);
        let mut connection = limiter.connection.clone().unwrap();
        let mut call = script.prepare_invoke();
        call.key(&budget.key)
            .key(marker(&lease.token))
            .arg(&lease.token)
            .arg("acquire")
            .arg(1);
        assert!(
            tokio::time::timeout(
                Duration::from_millis(10),
                call.invoke_async::<i32>(&mut connection)
            )
            .await
            .is_err()
        );
        assert!(!lease.budgets.is_empty());
        tokio::time::timeout(Duration::from_secs(4), async {
            while lease.release().await.is_err() {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .unwrap();
        assert_eq!(connection.zcard::<_, usize>(&budget.key).await.unwrap(), 0);
        assert!(
            !limiter
                .lease_update(&[budget], &lease.token, false)
                .await
                .unwrap()
        );
    }
}
