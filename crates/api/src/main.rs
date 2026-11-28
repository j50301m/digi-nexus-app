//! DigiNexus HTTP delivery calls subsystems; it owns no batch jobs.

use anyhow::{Context, Result};

#[cfg(test)]
mod abuse_tests;
mod account_erasure;
#[cfg(test)]
mod account_erasure_tests;
mod active_match_metrics;
mod admission;
mod ai_work;
mod error;
mod handlers;
mod images;
#[cfg(test)]
mod live_recovery_tests;
mod load_fixture;
mod mailer;
mod password_work;
mod rate_limit;
mod recording;
mod router;
mod security;
mod service_recovery;
mod socket_lease;
mod socket_queue;
mod state;
mod telemetry;
mod turnstile;
mod website_status;

use state::AppState;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let owner = if args.is_empty() || args == ["service-recovery", "restore"] {
        service_recovery::OwnerLock::configured()?
    } else {
        None
    };
    // Detached publishers must stop before the next process can take ownership.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    runtime.block_on(run(args, owner.as_ref()))
}

async fn run(args: Vec<String>, owner: Option<&service_recovery::OwnerLock>) -> Result<()> {
    let cfg = config::AppConfig::init();
    // Before AppState: metric instruments bind to the global meter provider at
    // construction, so the provider must already be installed.
    let telemetry = telemetry::init(cfg.otel_endpoint());

    if !args.is_empty() {
        let result = if args == ["reindex"] {
            operator_reindex(&cfg).await
        } else if args == ["service-recovery", "restore"] {
            service_recovery::restore(&cfg, owner).await
        } else if args == ["load-fixture"] {
            load_fixture::run(&cfg).await
        } else if args.first().map(String::as_str) == Some("replay-recording") {
            recording::operator(&cfg, &args[1..]).await
        } else if args.first().map(String::as_str) == Some("erasure-journal") {
            account_erasure::operator(&cfg, &args[1..]).await
        } else {
            Err(anyhow::anyhow!(
                "usage: api [reindex|replay-recording <command>|erasure-journal <check|recover>|service-recovery restore|load-fixture]"
            ))
        };
        telemetry.shutdown();
        return result;
    }
    let state = AppState::from_config_with_epoch(&cfg, owner.map(|owner| owner.epoch)).await?;
    let recovery = if let Some(owner) = owner {
        Some(service_recovery::reconcile(&cfg, &state, owner, false).await?)
    } else {
        None
    };
    let listener = tokio::net::TcpListener::bind(&cfg.api_addr)
        .await
        .with_context(|| format!("binding {}", cfg.api_addr))?;
    if let Some(rooms) = recovery {
        rooms.open_recovery_windows().await?;
    }
    let erasure_recovery = account_erasure::spawn_recovery(state.clone());
    let recording_recovery = recording::spawn(state.clone());
    // Per-instance live-play delivery: bus events → the sockets this instance holds.
    handlers::live::spawn_deliverer(state.clone());
    // Per-instance forfeit reaper: due disconnect-grace deadlines → terminal states.
    handlers::live::spawn_reaper(state.clone());
    let match_sampler = if cfg.otel_endpoint().is_some() {
        spawn_rooms_open_sampler(state.clone());
        Some(active_match_metrics::spawn(
            state.live.clone(),
            state.metrics.matches_active.clone(),
            state.metrics.matches_sample_time.clone(),
        ))
    } else {
        None
    };
    let status_sampler = cfg
        .otel_endpoint()
        .is_some()
        .then(|| website_status::spawn(state.clone()));
    let out = serve(state, listener).await;
    erasure_recovery.abort();
    recording_recovery.abort();
    if let Some(task) = match_sampler {
        task.abort();
    }
    if let Some(task) = status_sampler {
        task.abort();
    }
    telemetry.shutdown();
    out
}

async fn operator_reindex(cfg: &config::AppConfig) -> Result<()> {
    let redis = cfg
        .redis_url()
        .context("REDIS_URL is required for display cache invalidation")?;
    let db = sea_orm::Database::connect(&cfg.database_url)
        .await
        .map_err(|_| anyhow::anyhow!("connecting to Postgres"))?;
    let search = search::SearchClient::connect(&cfg.meili_url, cfg.meili_key())
        .map_err(|_| anyhow::anyhow!("connecting to Meilisearch"))?;
    let cache = handlers::display::CardDisplayCache::connect(redis)
        .await
        .map_err(|_| anyhow::anyhow!("connecting to display cache"))?;
    cache
        .clear()
        .await
        .map_err(|_| anyhow::anyhow!("clearing display cache"))?;
    let queued = search
        .reindex(&repo::UnitOfWork::new(db))
        .await
        .map_err(|_| anyhow::anyhow!("queueing search reindex"))?;
    tracing::info!(
        queued,
        "reindex requests queued; check Meilisearch task completion"
    );
    Ok(())
}

/// Every 10s, sample the lobby's open-room total into the `rooms.open` gauge backing.
/// (`list_open_page` with limit 1 = one ZCARD + one small read — negligible.)
fn spawn_rooms_open_sampler(state: AppState) {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(10));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tick.tick().await;
            let (rooms, ()) = tokio::join!(
                tokio::time::timeout(
                    std::time::Duration::from_millis(750),
                    state.live.list_open_page(None, 0, 1),
                ),
                state.ai_work.observe(&state.metrics),
            );
            if let Ok(Ok((_, total))) = rooms {
                state
                    .metrics
                    .rooms_open
                    .store(total as i64, std::sync::atomic::Ordering::Relaxed);
                state
                    .metrics
                    .rooms_sample_time
                    .record(telemetry::unix_time(), &[]);
            }
        }
    });
}

async fn serve(state: AppState, listener: tokio::net::TcpListener) -> Result<()> {
    let app = router::router(state);
    tracing::info!(addr=%listener.local_addr()?, "api listening");
    // with_connect_info: the auth rate limiter keys on the peer IP.
    // Graceful shutdown on Ctrl-C / SIGTERM: without it, `main` never gets
    // past this await and the telemetry flush guard would be dead code on every normal
    // stop (docker stop, ^C).
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .context("server error")?;
    Ok(())
}

/// Resolves on SIGINT (Ctrl-C) or SIGTERM (docker stop).
async fn shutdown_signal() {
    let ctrl_c = tokio::signal::ctrl_c();
    #[cfg(unix)]
    {
        let mut term =
            match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
                Ok(t) => t,
                Err(_) => return ctrl_c.await.unwrap_or(()),
            };
        tokio::select! {
            _ = ctrl_c => {}
            _ = term.recv() => {}
        }
    }
    #[cfg(not(unix))]
    {
        let _ = ctrl_c.await;
    }
}

#[cfg(test)]
fn edit_players(game: &mut engine_core::Game, edit: impl FnOnce(&mut [engine_core::Player; 2])) {
    let mut players = game.players.clone();
    edit(&mut players);
    *game = std::mem::take(game).with_players(players);
}
