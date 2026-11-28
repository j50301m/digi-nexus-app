use std::{sync::Arc, time::Duration};

use live_match::LiveService;
use opentelemetry::metrics::{Gauge, UpDownCounter};

pub(crate) fn spawn(
    live: Arc<LiveService>,
    counter: UpDownCounter<i64>,
    sample_time: Gauge<u64>,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(10));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut previous = 0_i64;
        loop {
            interval.tick().await;
            match live.count_in_game().await {
                Ok(count) => match i64::try_from(count) {
                    Ok(value) => {
                        counter.add(value - previous, &[]);
                        previous = value;
                        sample_time.record(crate::telemetry::unix_time(), &[]);
                    }
                    Err(error) => {
                        tracing::warn!(%error, "active match sample overflow; retaining last value")
                    }
                },
                Err(error) => {
                    tracing::warn!(?error, "active match sample failed; retaining last value")
                }
            }
        }
    })
}
