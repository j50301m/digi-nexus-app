//! OpenTelemetry wiring: tracing subscriber + the three OTLP pipelines
//! (traces / metrics / logs) + the domain metric instruments.
//!
//! **Opt-in**: without `OTEL_EXPORTER_OTLP_ENDPOINT` only the stdout `fmt` layer is
//! installed — behaviour is identical to legacy. With it, spans/metrics/logs are
//! exported over OTLP gRPC to one endpoint (the docker-compose `otel-lgtm` container in
//! dev). Export is **fail-open**: a dead collector costs buffered/dropped telemetry,
//! never a failed request and never a refused startup.
//!
//! Version matrix (these crates only move in lockstep — see workspace `Cargo.toml`):
//! `opentelemetry` / `opentelemetry_sdk` / `opentelemetry-otlp` /
//! `opentelemetry-appender-tracing` 0.33 ↔ `tracing-opentelemetry` 0.34.

use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use opentelemetry::KeyValue;
use opentelemetry::global;
use opentelemetry::metrics::{Counter, Gauge, Histogram, UpDownCounter};
use opentelemetry::trace::TracerProvider as _;
use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_otlp::{WithExportConfig, WithTonicConfig};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::logs::SdkLoggerProvider;
use opentelemetry_sdk::metrics::{SdkMeterProvider, Temporality};
use opentelemetry_sdk::trace::{Sampler, SdkTracerProvider};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, Layer};

const SERVICE_NAME: &str = "digimon-api";

/// Shutdown guard: flushes the exporters on drop-by-hand at the end of `main`.
/// All fields `None` when telemetry export is off.
pub struct Telemetry {
    tracer_provider: Option<SdkTracerProvider>,
    meter_provider: Option<SdkMeterProvider>,
    logger_provider: Option<SdkLoggerProvider>,
}

impl Telemetry {
    /// Flush and shut down the pipelines (call once, at the end of `main`).
    pub fn shutdown(&self) {
        if let Some(p) = &self.tracer_provider {
            let _ = p.shutdown();
        }
        if let Some(p) = &self.meter_provider {
            let _ = p.shutdown();
        }
        if let Some(p) = &self.logger_provider {
            let _ = p.shutdown();
        }
    }

    fn off() -> Self {
        Self {
            tracer_provider: None,
            meter_provider: None,
            logger_provider: None,
        }
    }
}

/// Install the global tracing subscriber, and — when `endpoint` is set — the OTLP
/// pipelines. Uses `try_init` so a second call (tests) is a no-op, not a panic.
pub fn init(endpoint: Option<&str>) -> Telemetry {
    let env_filter = || EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into());
    let private_filter =
        || tracing_subscriber::filter::filter_fn(|meta| !sensitive_target(meta.target()));
    let fmt_layer = tracing_subscriber::fmt::layer().with_filter(env_filter());

    let Some(endpoint) = endpoint else {
        let _ = tracing_subscriber::registry()
            .with(private_filter())
            .with(fmt_layer)
            .try_init();
        return Telemetry::off();
    };

    let mut resource = Resource::builder().with_service_name(SERVICE_NAME);
    if managed_profile() {
        let slot = std::env::var("DIGINEXUS_OTEL_SLOT")
            .ok()
            .filter(|slot| matches!(slot.as_str(), "api" | "api-2" | "api-3" | "api-4"))
            .unwrap_or_else(|| "api".into());
        resource = resource.with_attributes([KeyValue::new("service.instance.id", slot)]);
    }
    let resource = resource.build();
    // Preserve tonic's existing unix:path spelling before OTLP adds a default URL scheme.
    let unix_endpoint = endpoint
        .strip_prefix("unix:")
        .filter(|path| !path.starts_with("//"))
        .map(|path| format!("unix://{path}"));
    let endpoint = unix_endpoint.as_deref().unwrap_or(endpoint);

    // Exporter builders only fail on malformed config (e.g. a bad endpoint URL) — a dead
    // collector is NOT an error here (fail-open: the batch pipelines buffer and drop).
    let pipelines = (|| -> Result<_, opentelemetry_otlp::ExporterBuildError> {
        // This build has no tonic compression; 0.32 rejected every Unicode value, even empty.
        for name in [
            "OTEL_EXPORTER_OTLP_COMPRESSION",
            "OTEL_EXPORTER_OTLP_TRACES_COMPRESSION",
            "OTEL_EXPORTER_OTLP_METRICS_COMPRESSION",
            "OTEL_EXPORTER_OTLP_LOGS_COMPRESSION",
        ] {
            if std::env::var(name).is_ok() {
                return Err(
                    opentelemetry_otlp::ExporterBuildError::InvalidConfiguration(format!(
                        "{name}: OTLP compression is not enabled in this build"
                    )),
                );
            }
        }
        // Keep the old all-or-none fallback instead of silently ignoring invalid temporality.
        let temporality = match std::env::var("OTEL_EXPORTER_OTLP_METRICS_TEMPORALITY_PREFERENCE") {
            Ok(value) => value.parse::<Temporality>().map_err(|_| {
                opentelemetry_otlp::ExporterBuildError::InvalidConfiguration(
                    "invalid OTLP metrics temporality".into(),
                )
            })?,
            Err(_) => Temporality::default(),
        };
        // Preserve one attempt per batch; 0.33 enables retries by default.
        let span_exporter = opentelemetry_otlp::SpanExporter::builder()
            .with_tonic()
            .with_endpoint(endpoint)
            .with_retry_policy(opentelemetry_otlp::RetryPolicy::disabled())
            .build()?;
        let metric_exporter = opentelemetry_otlp::MetricExporter::builder()
            .with_tonic()
            .with_endpoint(endpoint)
            .with_retry_policy(opentelemetry_otlp::RetryPolicy::disabled())
            .with_temporality(temporality)
            .build()?;
        let log_exporter = opentelemetry_otlp::LogExporter::builder()
            .with_tonic()
            .with_endpoint(endpoint)
            .with_retry_policy(opentelemetry_otlp::RetryPolicy::disabled())
            .build()?;
        Ok((span_exporter, metric_exporter, log_exporter))
    })();
    let (span_exporter, metric_exporter, log_exporter) = match pipelines {
        Ok(p) => p,
        Err(_) => {
            let _ = tracing_subscriber::registry()
                .with(private_filter())
                .with(fmt_layer)
                .try_init();
            tracing::warn!("OTLP exporter setup failed; telemetry export disabled");
            return Telemetry::off();
        }
    };

    let tracer_provider = SdkTracerProvider::builder()
        .with_batch_exporter(span_exporter)
        .with_sampler(sampler_from_env())
        .with_resource(resource.clone())
        .build();
    let meter_provider = SdkMeterProvider::builder()
        .with_periodic_exporter(metric_exporter)
        .with_resource(resource.clone())
        .build();
    let logger_provider = SdkLoggerProvider::builder()
        .with_batch_exporter(log_exporter)
        .with_resource(resource)
        .build();

    // The export stack's own spans must not feed the trace pipeline either (at
    // RUST_LOG=debug tonic/h2 emit spans; exporting them would emit more) — same
    // feedback-loop guard as the log bridge below.
    let otel_trace_layer = tracing_opentelemetry::layer()
        .with_tracer(tracer_provider.tracer(SERVICE_NAME))
        .with_filter(if managed_profile() {
            "info".into()
        } else {
            env_filter()
        });
    // The log bridge must never see the export stack's own events (otel/tonic/h2/…) — an
    // export failure would log, feed the bridge, trigger another export: a feedback loop.
    let log_bridge = OpenTelemetryTracingBridge::new(&logger_provider).with_filter(env_filter());

    global::set_tracer_provider(tracer_provider.clone());
    global::set_meter_provider(meter_provider.clone());

    if let Err(e) = tracing_subscriber::registry()
        .with(private_filter())
        .with(fmt_layer)
        .with(otel_trace_layer)
        .with(log_bridge)
        .try_init()
    {
        // A pre-existing global subscriber keeps spans/logs off the OTLP pipelines
        // (metrics still work — the meter provider is global). Say so, loudly.
        eprintln!("telemetry: subscriber already set ({e}); span/log export inactive");
    }
    tracing::info!("telemetry export enabled");

    Telemetry {
        tracer_provider: Some(tracer_provider),
        meter_provider: Some(meter_provider),
        logger_provider: Some(logger_provider),
    }
}

/// Transport and database targets may capture credentials in events or spans.
fn sensitive_target(target: &str) -> bool {
    export_stack_target(target)
        || ["lettre", "sqlx", "sea_orm"]
            .iter()
            .any(|prefix| target.starts_with(prefix))
}

/// Targets belonging to the OTLP export stack itself (excluded from the log bridge).
fn export_stack_target(target: &str) -> bool {
    // `reqwest` is defensive: the OTLP transport is tonic-only today, but a builder
    // that loses its `.with_tonic()` would silently switch to the http/reqwest path.
    ["opentelemetry", "tonic", "h2", "hyper", "tower", "reqwest"]
        .iter()
        .any(|p| target.starts_with(p))
}

/// Head sampling from the standard env vars (`OTEL_TRACES_SAMPLER` +
/// `OTEL_TRACES_SAMPLER_ARG`) so load tests can turn trace volume down without a code
/// change. Default: sample everything.
fn managed_profile() -> bool {
    std::env::var("DIGINEXUS_OTEL_MANAGED").as_deref() == Ok("1")
}

fn sampler_from_env() -> Sampler {
    if managed_profile() {
        // Outcome-based sampling happens after the operation in the Collector.
        return Sampler::AlwaysOn;
    }
    let ratio = || {
        let ratio = std::env::var("OTEL_TRACES_SAMPLER_ARG")
            .ok()
            .and_then(|v| v.parse::<f64>().ok())
            .filter(|v| (0.0..=1.0).contains(v));
        ratio.unwrap_or_else(|| {
            eprintln!("telemetry: invalid trace sampling ratio; using 0.01");
            0.01
        })
    };
    match std::env::var("OTEL_TRACES_SAMPLER").as_deref() {
        Ok("always_on") => Sampler::AlwaysOn,
        Ok("always_off") => Sampler::AlwaysOff,
        Ok("traceidratio") => Sampler::TraceIdRatioBased(ratio()),
        Ok("parentbased_always_off") => Sampler::ParentBased(Box::new(Sampler::AlwaysOff)),
        Ok("parentbased_traceidratio") => {
            Sampler::ParentBased(Box::new(Sampler::TraceIdRatioBased(ratio())))
        }
        Ok("parentbased_always_on") | Err(std::env::VarError::NotPresent) => {
            Sampler::ParentBased(Box::new(Sampler::AlwaysOn))
        }
        Ok(_) | Err(std::env::VarError::NotUnicode(_)) => {
            eprintln!("telemetry: unknown OTEL_TRACES_SAMPLER; using 0.01");
            Sampler::ParentBased(Box::new(Sampler::TraceIdRatioBased(0.01)))
        }
    }
}

/// Routes whose TRACES are pure noise (heartbeats, static images). They still count in
/// the RED metrics — only span creation is skipped.
pub fn trace_excluded(path: &str) -> bool {
    path == "/healthz"
        || path == "/images"
        || path.starts_with("/images/")
        || path == "/v1/site/visit"
        || (path.starts_with("/v1/matches/") && path.ends_with("/presence"))
}

/// The domain metric instruments. Instruments bind to the GLOBAL meter
/// provider, so this must be constructed AFTER [`init`]; without an installed provider
/// every instrument is a no-op — call sites never need to know whether export is on.
pub struct Metrics {
    pub recording_pending: Gauge<i64>,
    pub recording_prepared: Gauge<i64>,
    pub recording_bytes: Gauge<i64>,
    pub recording_oldest: Gauge<f64>,
    pub recording_worker: Histogram<f64>,
    /// RED histogram: `http.server.request.duration{method,route,status}` in seconds.
    pub http_duration: Histogram<f64>,
    /// Currently open WebSocket connections on THIS instance.
    pub ws_connections: UpDownCounter<i64>,
    /// Inbound WS messages by `type` (the ClientMsg variant name).
    pub ws_messages: Counter<u64>,
    /// Global in-game room count, reconciled only after complete successful observations.
    pub matches_active: UpDownCounter<i64>,
    pub matches_sample_time: Gauge<u64>,
    pub rooms_sample_time: Gauge<u64>,
    pub ai_active: Gauge<i64>,
    pub ai_limit: Gauge<i64>,
    pub ai_sample_time: Gauge<u64>,
    ai_admission: Counter<u64>,
    ai_limit_time: Gauge<u64>,
    /// One PURE engine step's wall time in seconds (`mode` = hotseat/bot): wraps only
    /// `advance_record`, no I/O. Online steps are a different animal — see `ws_step`.
    pub engine_step: Histogram<f64>,
    /// One ONLINE step's full server-side wall time in seconds: room+match loads,
    /// the authorization engine peek, the engine step, the store CAS and the bus
    /// publish. Successful steps only. Pure engine time within it is visible on the
    /// `engine.run_step` span in Tempo — do NOT compare this against `engine.step`.
    pub ws_step: Histogram<f64>,
    /// Backing value for the `rooms.open` observable gauge — a sampler task stores the
    /// lobby's open-room total here (see `spawn_rooms_open_sampler` in `main`).
    pub rooms_open: Arc<AtomicI64>,
}

impl Metrics {
    pub fn new() -> Self {
        let meter = global::meter(SERVICE_NAME);
        let rooms_open = Arc::new(AtomicI64::new(0));
        let backing = rooms_open.clone();
        meter
            .i64_observable_gauge("rooms.open")
            .with_description("open (joinable) lobby rooms")
            .with_callback(move |observer| observer.observe(backing.load(Ordering::Relaxed), &[]))
            .build();
        meter
            .u64_observable_gauge("api.telemetry.time")
            .with_description("API telemetry collection time since Unix epoch")
            .with_callback(|observer| observer.observe(unix_time(), &[]))
            .build();
        Self {
            matches_sample_time: meter.u64_gauge("matches.sample.time").build(),
            rooms_sample_time: meter.u64_gauge("rooms.sample.time").build(),
            ai_active: meter.i64_gauge("ai.reservations.active").build(),
            ai_limit: meter.i64_gauge("ai.reservations.limit").build(),
            ai_sample_time: meter.u64_gauge("ai.sample.time").build(),
            ai_admission: meter
                .u64_counter("ai.admission")
                .with_description("AI reservation decisions by outcome")
                .build(),
            ai_limit_time: meter
                .u64_gauge("ai.last.limit.time")
                .with_description("Last local or shared AI rejection since Unix epoch")
                .build(),
            recording_pending: meter.i64_gauge("replay.recording.pending").build(),
            recording_prepared: meter.i64_gauge("replay.recording.prepared").build(),
            recording_bytes: meter
                .i64_gauge("replay.recording.backlog.bytes")
                .with_unit("By")
                .build(),
            recording_oldest: meter
                .f64_gauge("replay.recording.oldest.age")
                .with_unit("s")
                .build(),
            recording_worker: meter
                .f64_histogram("replay.recording.worker.duration")
                .with_unit("s")
                .with_boundaries(vec![0.001, 0.01, 0.1, 1.0, 5.0, 30.0])
                .build(),
            http_duration: meter
                .f64_histogram("http.server.request.duration")
                .with_unit("s")
                .with_description("HTTP request latency by route template")
                // The SDK's default boundaries are millisecond-oriented (5/10/25…): every
                // seconds-scale sample lands in the first bucket and p99 reads ~5s for a
                // 5ms service. These are hand-tuned seconds boundaries for this service's latency scale.
                .with_boundaries(vec![
                    0.001, 0.0025, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0,
                ])
                .build(),
            ws_connections: meter
                .i64_up_down_counter("ws.connections.active")
                .with_description("open WebSocket connections on this instance")
                .build(),
            ws_messages: meter
                .u64_counter("ws.messages")
                .with_description("inbound WebSocket messages by type")
                .build(),
            matches_active: meter
                .i64_up_down_counter("matches.active")
                .with_description("online matches currently in game (drifts on restart)")
                .build(),
            engine_step: meter
                .f64_histogram("engine.step.duration")
                .with_unit("s")
                .with_description("one pure engine step's wall time (mode=hotseat/bot)")
                // Same seconds-vs-default-boundaries trap as http_duration; engine steps
                // are sub-ms to ~seconds (bot search), so start finer.
                .with_boundaries(vec![
                    0.0005, 0.001, 0.0025, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0,
                ])
                .build(),
            ws_step: meter
                .f64_histogram("ws.step.duration")
                .with_unit("s")
                .with_description(
                    "one online step's full server-side wall time (engine + store + publish)",
                )
                .with_boundaries(vec![
                    0.0005, 0.001, 0.0025, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0,
                ])
                .build(),
            rooms_open,
        }
    }

    pub(crate) fn record_ai_admission(&self, outcome: &'static str) {
        self.ai_admission
            .add(1, &[KeyValue::new("outcome", outcome)]);
        if matches!(outcome, "local_limit" | "shared_limit") {
            self.ai_limit_time.record(unix_time(), &[]);
        }
    }

    /// One engine step took `secs` seconds in the given mode.
    pub fn record_engine_step(&self, mode: &'static str, secs: f64) {
        self.engine_step
            .record(secs, &[KeyValue::new("mode", mode)]);
    }
}

pub(crate) fn unix_time() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

impl Default for Metrics {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Seam 2: heartbeat + static images are trace-excluded, real routes are not.
    #[test]
    fn trace_exclusion_covers_noise_routes_only() {
        assert!(trace_excluded("/healthz"));
        assert!(trace_excluded("/images"));
        assert!(trace_excluded("/images/BT1/BT1-001.webp"));
        assert!(!trace_excluded("/v1/cards/search"));
        assert!(!trace_excluded("/v1/ws"));
        assert!(!trace_excluded("/"));
        // Prefix must not overmatch sibling routes.
        assert!(!trace_excluded("/imagesx"));
    }

    /// Seam 3: with no endpoint, init is a pure no-op guard (no pipelines, no
    /// network) and instruments still construct as no-ops — the opt-out path never panics.
    #[test]
    fn init_without_endpoint_is_a_noop() {
        let telemetry = init(None);
        telemetry.shutdown(); // must be safe with nothing installed
        let metrics = Metrics::new(); // binds to the global no-op meter
        metrics.record_engine_step("hotseat", 0.001);
        metrics.ws_messages.add(1, &[]);
        metrics.rooms_open.store(3, Ordering::Relaxed);
    }
}

#[cfg(test)]
#[path = "telemetry_integration_tests.rs"]
mod integration_tests;
