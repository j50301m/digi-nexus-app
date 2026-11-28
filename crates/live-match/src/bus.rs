//! Cross-instance notifications; local and remote seats share the same delivery path.

use async_trait::async_trait;
use redis::IntoConnectionInfo;
use std::time::Duration;
use tokio::sync::{broadcast, watch};

use crate::protocol::BusEvent;
use crate::store::StoreError;

/// Channel capacity for the in-process fan-out. A lagged subscriber drops the oldest events
/// (clients recover via reconnect/resync); 256 is far beyond any realistic burst.
const CAPACITY: usize = 256;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubscriptionState {
    pub generation: u64,
    pub connected: bool,
}

impl SubscriptionState {
    const INITIAL: Self = Self {
        generation: 1,
        connected: true,
    };
}

/// Publish + subscribe for [`BusEvent`]s. `subscribe` hands out an in-process receiver — on
/// the Redis impl an internal task forwards the Redis channel into it, so subscribers never
/// touch the Redis connection.
#[async_trait]
pub trait MatchBus: Send + Sync {
    async fn publish(&self, ev: &BusEvent) -> Result<(), StoreError>;
    fn subscribe(&self) -> broadcast::Receiver<BusEvent>;
    fn subscription(&self) -> watch::Receiver<SubscriptionState>;
}

// ── In-process impl (tests / single-node Redis-less dev) ─────────────────────

pub struct MemBus {
    tx: broadcast::Sender<BusEvent>,
    subscription: watch::Sender<SubscriptionState>,
}

impl MemBus {
    pub fn new() -> Self {
        Self {
            tx: broadcast::channel(CAPACITY).0,
            subscription: watch::channel(SubscriptionState::INITIAL).0,
        }
    }
}

impl Default for MemBus {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl MatchBus for MemBus {
    async fn publish(&self, ev: &BusEvent) -> Result<(), StoreError> {
        // No subscriber yet is fine (send only fails when there are zero receivers).
        let _ = self.tx.send(ev.clone());
        Ok(())
    }

    fn subscribe(&self) -> broadcast::Receiver<BusEvent> {
        self.tx.subscribe()
    }

    fn subscription(&self) -> watch::Receiver<SubscriptionState> {
        self.subscription.subscribe()
    }
}

// ── Redis impl (cluster: PUBLISH on a multiplexed conn; one dedicated pubsub conn per
//    instance forwards inbound messages into the in-process broadcast) ─────────

const CHANNEL: &str = "dm:ch:live";
const PROBE_PREFIX: &str = "\0dm:live-probe:";

pub struct RedisBus {
    conn: redis::aio::ConnectionManager,
    tx: broadcast::Sender<BusEvent>,
    subscription: watch::Sender<SubscriptionState>,
    forward: tokio::task::JoinHandle<()>,
}

impl RedisBus {
    /// Connect: a multiplexed manager for PUBLISH + a dedicated pubsub connection (a Redis
    /// connection in subscribe mode can run nothing else) owned by a forwarding task.
    pub async fn connect(url: &str) -> Result<Self, StoreError> {
        let be = |e: redis::RedisError| StoreError::Backend(e.to_string());
        let info = url.into_connection_info().map_err(be)?.set_tcp_settings(
            redis::io::tcp::TcpSettings::default()
                .set_keepalive(redis::io::tcp::socket2::TcpKeepalive::new()),
        );
        let client = redis::Client::open(info).map_err(be)?;
        let config = redis::aio::ConnectionManagerConfig::new()
            // Preserve the old client's effective backoff and unbounded command responses.
            .set_exponent_base(100.0)
            .set_min_delay(std::time::Duration::from_secs(1))
            .set_max_delay(std::time::Duration::from_secs(60))
            .set_response_timeout(None)
            .set_connection_timeout(Some(std::time::Duration::from_secs(5)))
            .set_number_of_retries(3);
        let conn = redis::aio::ConnectionManager::new_with_config(client.clone(), config)
            .await
            .map_err(be)?;

        let (tx, _) = broadcast::channel(CAPACITY);
        let pubsub = subscribe(&client, &conn, &tx).await?;
        let (subscription, _) = watch::channel(SubscriptionState::INITIAL);
        let forward = tokio::spawn(forward(
            client,
            conn.clone(),
            pubsub,
            tx.clone(),
            subscription.clone(),
        ));
        Ok(Self {
            conn,
            tx,
            subscription,
            forward,
        })
    }
}

#[async_trait]
impl MatchBus for RedisBus {
    async fn publish(&self, ev: &BusEvent) -> Result<(), StoreError> {
        let payload = serde_json::to_string(ev).map_err(|e| StoreError::Backend(e.to_string()))?;
        let mut conn = self.conn.clone();
        let _: i64 = redis::cmd("PUBLISH")
            .arg(CHANNEL)
            .arg(payload)
            .query_async(&mut conn)
            .await
            .map_err(|e| StoreError::Backend(e.to_string()))?;
        Ok(())
    }

    fn subscribe(&self) -> broadcast::Receiver<BusEvent> {
        self.tx.subscribe()
    }

    fn subscription(&self) -> watch::Receiver<SubscriptionState> {
        self.subscription.subscribe()
    }
}

impl Drop for RedisBus {
    fn drop(&mut self) {
        self.forward.abort();
    }
}

async fn subscribe(
    client: &redis::Client,
    publisher: &redis::aio::ConnectionManager,
    tx: &broadcast::Sender<BusEvent>,
) -> Result<redis::aio::PubSub, StoreError> {
    tokio::time::timeout(CONNECT_TIMEOUT, async {
        let mut pubsub = client.get_async_pubsub().await?;
        pubsub.subscribe(CHANNEL).await?;
        // An acknowledged command alone does not prove channel delivery.
        let probe = format!("{PROBE_PREFIX}{}", uuid::Uuid::new_v4());
        let mut publisher = publisher.clone();
        let _: i64 = redis::cmd("PUBLISH")
            .arg(CHANNEL)
            .arg(&probe)
            .query_async(&mut publisher)
            .await?;
        {
            use futures_util::StreamExt;
            let mut messages = pubsub.on_message();
            loop {
                let Some(message) = messages.next().await else {
                    return Err(redis::RedisError::from((
                        redis::ErrorKind::Io,
                        "subscription ended before its probe",
                    )));
                };
                if message.get_payload::<String>().ok().as_deref() == Some(&probe) {
                    break;
                }
                forward_message(message, tx);
            }
        }
        Ok::<_, redis::RedisError>(pubsub)
    })
    .await
    .map_err(|_| StoreError::Backend("live subscription timed out".into()))?
    .map_err(|error| StoreError::Backend(error.to_string()))
}

async fn forward(
    client: redis::Client,
    publisher: redis::aio::ConnectionManager,
    mut pubsub: redis::aio::PubSub,
    tx: broadcast::Sender<BusEvent>,
    subscription: watch::Sender<SubscriptionState>,
) {
    use futures_util::StreamExt;
    let mut generation = SubscriptionState::INITIAL.generation;
    loop {
        {
            let (mut sink, mut stream) = pubsub.split();
            let mut heartbeat = tokio::time::interval(HEARTBEAT_INTERVAL);
            heartbeat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            heartbeat.tick().await;
            loop {
                tokio::select! {
                    message = stream.next() => {
                        let Some(message) = message else { break };
                        forward_message(message, &tx);
                    }
                    _ = heartbeat.tick() => {
                        let pong = tokio::time::timeout(CONNECT_TIMEOUT, sink.ping::<redis::Value>()).await;
                        let healthy = match pong {
                            Ok(Ok(value)) => value.extract_error().is_ok(),
                            _ => false,
                        };
                        if !healthy { break; }
                    }
                }
            }
        }
        let next = generation.checked_add(1);
        subscription.send_replace(SubscriptionState {
            generation: next.unwrap_or(generation),
            connected: false,
        });
        let Some(next) = next else {
            tracing::error!("live subscription generation exhausted");
            return;
        };
        generation = next;
        tracing::warn!(generation, "live subscription lost; reconnecting");
        let mut delay = Duration::from_secs(1);
        loop {
            tokio::time::sleep(delay).await;
            match subscribe(&client, &publisher, &tx).await {
                Ok(connected) => {
                    pubsub = connected;
                    subscription.send_replace(SubscriptionState {
                        generation,
                        connected: true,
                    });
                    break;
                }
                Err(error) => tracing::warn!(%error, "live subscription reconnect failed"),
            }
            delay = (delay * 2).min(Duration::from_secs(30));
        }
    }
}

fn forward_message(message: redis::Msg, tx: &broadcast::Sender<BusEvent>) {
    let Ok(payload) = message.get_payload::<String>() else {
        return;
    };
    if payload.starts_with(PROBE_PREFIX) {
        return;
    }
    match serde_json::from_str::<BusEvent>(&payload) {
        Ok(event) => {
            let _ = tx.send(event);
        }
        Err(error) => tracing::warn!(%error, "live bus: undecodable event dropped"),
    }
}
