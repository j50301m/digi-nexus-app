//! Site-wide status measurement. Reporting is isolated from match state and game availability.

use std::sync::{Arc, RwLock};
use std::time::Duration;

use axum::Json;
use axum::extract::{Extension, Path, State};
use axum::http::{HeaderMap, StatusCode, header::ORIGIN};
use futures_util::{StreamExt, TryStreamExt, stream};
use opentelemetry::{KeyValue, global};
use repo::site_status;
use serde::Deserialize;
use uuid::{Uuid, Version};

use crate::error::ApiError;
use crate::handlers::{auth::AuthUser, matches::gate_record};
use crate::state::AppState;

#[derive(Clone)]
pub(crate) struct VisitorRegion(String);

impl VisitorRegion {
    pub(crate) fn from_edge(value: &str) -> Option<Self> {
        (value.len() == 2 && value != "XX" && value.bytes().all(|b| b.is_ascii_uppercase()))
            .then(|| Self(value.to_owned()))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BrowserReport {
    browser: Uuid,
    foreground: bool,
}

fn unavailable() -> ApiError {
    ApiError(
        StatusCode::SERVICE_UNAVAILABLE,
        "status reporting unavailable".into(),
    )
}

pub(crate) async fn visit(
    State(state): State<AppState>,
    headers: HeaderMap,
    region: Option<Extension<VisitorRegion>>,
    Json(report): Json<BrowserReport>,
) -> Result<StatusCode, ApiError> {
    if headers.get(ORIGIN) != Some(&state.request_policy.origin) {
        return Err(ApiError(StatusCode::FORBIDDEN, "invalid origin".into()));
    }
    if !state.request_policy.site_status_enabled {
        return Ok(StatusCode::NO_CONTENT);
    }
    if report.browser.get_version() != Some(Version::Random) {
        return Err(ApiError(
            StatusCode::BAD_REQUEST,
            "invalid browser identifier".into(),
        ));
    }
    let region = region.as_ref().map(|Extension(value)| value.0.as_str());
    site_status::report_visit(
        state.uow.db(),
        report.browser,
        None,
        report.foreground,
        region,
    )
    .await
    .map_err(|_| unavailable())?;
    Ok(StatusCode::NO_CONTENT)
}

fn active_bot(record: &live_match::MatchRecord) -> bool {
    record.origin.bot.is_some()
        && record.origin.owner.is_some()
        && !record.origin.playground
        && record.cont.committed.result.is_none()
}

pub(crate) async fn bot_view(
    State(state): State<AppState>,
    Path(id): Path<String>,
    user: AuthUser,
) -> Result<StatusCode, ApiError> {
    if !state.request_policy.site_status_enabled {
        return Ok(StatusCode::NO_CONTENT);
    }
    let missing = || ApiError(StatusCode::NOT_FOUND, "match not found".into());
    let uuid = Uuid::parse_str(&id).map_err(|_| missing())?;
    let (record, _) = state
        .match_store
        .peek_match(&id)
        .await
        .map_err(|_| unavailable())?
        .ok_or_else(missing)?;
    gate_record(&id, &record, Some(&user))?;
    if active_bot(&record) {
        site_status::report_bot_view(state.uow.db(), uuid, None)
            .await
            .map_err(|_| unavailable())?;
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Default)]
struct Readings {
    visitors: Option<site_status::Visitors>,
    bots: Option<(i64, i64)>,
}

impl Readings {
    fn register() -> Arc<RwLock<Self>> {
        let readings = Arc::new(RwLock::new(Self::default()));
        let samples = readings.clone();
        global::meter("digimon-api")
            .i64_observable_gauge("site.status.reading")
            .with_callback(move |observer| {
                // One callback observes the counts and their own sample times together.
                if let Ok(values) = samples.read() {
                    if let Some(visitors) = &values.visitors {
                        let rolling = visitors.origins.values().sum();
                        for (kind, value) in [
                            ("total", visitors.total),
                            ("online", visitors.online),
                            ("since", visitors.since),
                            ("rolling", rolling),
                            ("visitor_at", visitors.at),
                        ] {
                            observer.observe(value, &[KeyValue::new("kind", kind)]);
                        }
                        for (region, count) in &visitors.origins {
                            observer.observe(
                                *count,
                                &[
                                    KeyValue::new("kind", "origin"),
                                    KeyValue::new("region", region.clone()),
                                ],
                            );
                            observer.observe(
                                visitors.at,
                                &[
                                    KeyValue::new("kind", "origin_at"),
                                    KeyValue::new("region", region.clone()),
                                ],
                            );
                        }
                    }
                    if let Some((count, at)) = values.bots {
                        observer.observe(count, &[KeyValue::new("kind", "bot")]);
                        observer.observe(at, &[KeyValue::new("kind", "bot_at")]);
                    }
                }
            })
            .build();
        readings
    }
}

async fn sample_bots(state: &AppState) -> anyhow::Result<(i64, i64)> {
    let active = site_status::active_bot_views(state.uow.db(), None).await?;
    // A match can finish or disappear between reports. Observe confirmed state without replay writes.
    let count = stream::iter(active.matches)
        .map(|id| async move {
            state
                .match_store
                .peek_match(&id.simple().to_string())
                .await
                .map(|found| i64::from(found.is_some_and(|(record, _)| active_bot(&record))))
        })
        .buffer_unordered(4)
        .try_fold(0, |sum, count| async move { Ok(sum + count) })
        .await?;
    Ok((count, active.at))
}

pub(crate) fn spawn(state: AppState) -> tokio::task::JoinHandle<()> {
    let readings = Readings::register();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(30));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            interval.tick().await;
            let (visitors, bots) = tokio::join!(
                tokio::time::timeout(
                    Duration::from_secs(10),
                    site_status::visitors(state.uow.db(), None)
                ),
                tokio::time::timeout(Duration::from_secs(10), sample_bots(&state)),
            );
            if let Ok(mut samples) = readings.write() {
                match visitors {
                    Ok(Ok(values)) => samples.visitors = Some(values),
                    _ => tracing::warn!("site visitor sampling failed"),
                }
                match bots {
                    Ok(Ok(values)) => samples.bots = Some(values),
                    _ => tracing::warn!("site BOT sampling failed"),
                }
            }
            if !matches!(
                tokio::time::timeout(
                    Duration::from_secs(5),
                    site_status::expire(state.uow.db(), None)
                )
                .await,
                Ok(Ok(()))
            ) {
                tracing::warn!("site status observation expiry failed");
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine_core::{Deck, Engine, GameResult};
    use live_match::{BotSeat, MatchOrigin, MatchRecord};

    #[test]
    fn bot_presence_only_counts_owned_unfinished_bot_games() {
        let registry = engine_core::card_registry();
        let deck = Deck {
            main: vec!["ST1-03".to_owned(); 50],
            eggs: vec!["ST1-01".to_owned(); 5],
        };
        let (engine, _) = Engine::begin(deck.clone(), deck, 0, 9, &registry);
        let mut record = MatchRecord {
            cont: engine.snapshot(),
            origin: MatchOrigin {
                deck_a: String::new(),
                deck_b: String::new(),
                first: 0,
                seed: 9,
                bot: None,
                owner: Some(Uuid::new_v4().to_string()),
                manual_breeding_skip: true,
                playground: false,
            },
            log: Vec::new(),
            next_seq: 0,
            inputs: Vec::new(),
            recording: None,
            replay_id: None,
            events_delivered: 0,
            board_seq: 0,
        };
        assert!(!active_bot(&record));
        record.origin.bot = Some(BotSeat {
            seat: 1,
            difficulty: 0,
        });
        assert!(active_bot(&record));
        record.origin.playground = true;
        assert!(!active_bot(&record));
        record.origin.playground = false;
        record.cont.committed.result = Some(GameResult::Win { player: 0 });
        assert!(!active_bot(&record));
    }

    #[test]
    fn edge_region_discards_unknown_and_non_country_values() {
        assert_eq!(VisitorRegion::from_edge("TW").unwrap().0, "TW");
        for invalid in ["XX", "T1", "tw", "127.0.0.1", "TW,JP", ""] {
            assert!(VisitorRegion::from_edge(invalid).is_none());
        }
    }
}
