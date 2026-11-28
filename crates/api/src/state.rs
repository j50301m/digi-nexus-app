//! Shared application state.

use anyhow::{Context, Result};
use config::AppConfig;
use live_match::{
    LiveService, MatchBus, MatchStore, RedisBus, RedisRoomStore, RedisStore, RoomStore,
};
use repo::UnitOfWork;
use sea_orm::Database;
use search::SearchClient;
use std::path::PathBuf;
use std::sync::Arc;

use crate::handlers::display::CardDisplayCache;
use crate::handlers::live::LocalSockets;
use crate::handlers::replays::DbReplaySink;
use crate::mailer::Mailer;
use crate::rate_limit::RateLimiter;
use crate::telemetry::Metrics;

#[derive(Clone)]
pub struct AppState {
    pub(crate) ai_work: Arc<crate::ai_work::AiWork>,
    pub(crate) request_policy: Arc<crate::security::RequestPolicy>,
    pub(crate) turnstile: Arc<crate::turnstile::Turnstile>,
    pub uow: UnitOfWork,
    pub(crate) erasure_journal: Arc<crate::account_erasure::ErasureJournal>,
    pub search: SearchClient,
    pub storage_dir: PathBuf,
    /// The card-rules registry, built once at startup and shared (read-only,
    /// `Send + Sync`) across every match request.
    pub registry: Arc<engine_core::Registry>,
    /// Match store: the resumable continuation + game log + replay tape per match, behind the
    /// [`MatchStore`] trait. Always Redis — required, see `from_config`.
    pub match_store: Arc<dyn MatchStore>,
    pub(crate) service_epoch: Option<uuid::Uuid>,
    /// Online-play orchestration: rooms + authorized engine stepping. Shares the
    /// match store above; outcomes go out through `live_bus`.
    pub live: Arc<LiveService>,
    /// The live event bus: Redis pub/sub (cross-instance) — required, see `from_config`.
    pub live_bus: Arc<dyn MatchBus>,
    /// The WebSocket connections physically held by THIS instance (an fd is per-node by
    /// nature; durable state lives in the stores). Written by the WS handler, read by the
    /// bus deliverer.
    pub local_sockets: Arc<LocalSockets>,
    /// Member-session signing material.
    pub jwt_keys: Arc<auth::JwtKeys>,
    /// Auth mail transport (verification / password reset); no-op when SMTP is unset.
    pub mailer: Arc<Mailer>,
    /// Shared admission and per-instance hard resource bounds.
    pub rate_limiter: Arc<RateLimiter>,
    /// Domain metric instruments — no-ops unless telemetry export is on.
    pub metrics: Arc<Metrics>,
    /// Per-language card display data, memoized so a match response doesn't re-query Postgres for
    /// printed faces. Redis-backed so every pod shares one copy and one reindex flush invalidates
    /// them all (see [`CardDisplayCache`]).
    pub card_display: Arc<CardDisplayCache>,
}

impl AppState {
    /// Build from loaded [`AppConfig`].
    pub async fn from_config(cfg: &AppConfig) -> Result<Self> {
        Self::from_config_with_epoch(cfg, None).await
    }

    pub(crate) async fn from_config_with_epoch(
        cfg: &AppConfig,
        service_epoch: Option<uuid::Uuid>,
    ) -> Result<Self> {
        let request_policy = crate::security::RequestPolicy::from_config(cfg)?;
        let turnstile =
            crate::turnstile::Turnstile::from_config(cfg, request_policy.hostname.clone())?;
        let mailer = Mailer::from_config(
            &cfg.smtp_url,
            &cfg.smtp_from,
            &cfg.app_base_url,
            request_policy.production,
            cfg.smtp_max_in_flight,
        )
        .context("building mailer")?;
        let journal = crate::account_erasure::ErasureJournal::open(
            cfg.erasure_journal_path(),
            cfg.erasure_journal_durability,
            cfg.erasure_journal_dir
                .is_empty()
                .then(|| std::path::Path::new(".account-erasures")),
        )
        .context("initializing account erasure journal")?;
        let db = Database::connect(&cfg.database_url)
            .await
            .context("connecting to Postgres")?;
        let uow = UnitOfWork::new(db);
        let search = SearchClient::connect(&cfg.meili_url, cfg.meili_key())
            .context("connecting to Meilisearch")?;

        // Redis is REQUIRED, not an optimisation: match/room state, the live bus and the card
        // cache all live there, so every node resumes the same matches and one invalidation is
        // seen by all. There is no in-memory fallback on purpose — it would let a multi-pod
        // deployment start looking healthy while each pod served its own divergent state.
        let redis_url = cfg.redis_url().ok_or_else(|| {
            anyhow::anyhow!(
                "REDIS_URL is not set — it is required (match state, live bus, card cache). \
                 See .env.example; there is no in-memory mode."
            )
        })?;
        let match_store: Arc<dyn MatchStore> = Arc::new(
            RedisStore::connect(redis_url)
                .await
                .context("connecting to Redis (REDIS_URL)")?
                .with_service_epoch(service_epoch)
                .with_recordings(Arc::new(crate::recording::PgArchive { uow: uow.clone() })),
        );
        let room_store: Arc<dyn RoomStore> = Arc::new(
            RedisRoomStore::connect(redis_url)
                .await
                .context("connecting to Redis (rooms)")?
                .with_service_epoch(service_epoch),
        );
        let live_bus: Arc<dyn MatchBus> = Arc::new(
            RedisBus::connect(redis_url)
                .await
                .context("connecting to Redis (live bus)")?,
        );

        let registry = Arc::new(engine_core::card_registry());
        // The UnitOfWork is shared: request handlers hold one, and the online finish funnel
        // persists replays through a clone behind the ReplaySink.
        let replay_sink = Arc::new(DbReplaySink { uow: uow.clone() });
        let live = Arc::new(
            LiveService::new(
                room_store,
                match_store.clone(),
                live_bus.clone(),
                registry.clone(),
            )
            .with_replay_sink(replay_sink),
        );

        if cfg.jwt_secret == "digimon_dev_jwt_secret" {
            tracing::warn!("JWT_SECRET is the DEV default — set a real secret in production");
        }
        let state = Self {
            service_epoch,
            ai_work: Arc::new(
                crate::ai_work::AiWork::connect(
                    redis_url,
                    cfg.ai_max_in_flight,
                    cfg.ai_max_per_instance,
                )
                .await?,
            ),
            request_policy: Arc::new(request_policy),
            turnstile: Arc::new(turnstile),
            uow,
            erasure_journal: Arc::new(journal),
            search,
            storage_dir: PathBuf::from(&cfg.storage_dir),
            registry,
            match_store,
            live,
            live_bus,
            local_sockets: Arc::new(LocalSockets::new()),
            jwt_keys: Arc::new(auth::JwtKeys::new(&cfg.jwt_secret)),
            mailer: Arc::new(mailer),
            rate_limiter: Arc::new(
                RateLimiter::connect(redis_url)
                    .await
                    .context("connecting shared admission")?,
            ),
            card_display: Arc::new(CardDisplayCache::connect(redis_url).await?),
            metrics: Arc::new(Metrics::new()),
        };
        state
            .erasure_journal
            .recover(&state)
            .await
            .context("reapplying account erasures")?;
        Ok(state)
    }
}

#[cfg(test)]
pub(crate) fn test_erasure_journal() -> String {
    let path =
        std::env::temp_dir().join(format!("diginexus-erasure-tests-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&path).expect("create isolated empty erasure journal");
    path.to_string_lossy().into_owned()
}
