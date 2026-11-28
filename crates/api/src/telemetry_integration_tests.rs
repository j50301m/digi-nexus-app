//! Real OTLP transport and fully layered HTTP controls, isolated from global test subscribers.
use super::*;
use axum::{body::Body, http::Request};
use opentelemetry_proto::tonic::{
    collector::{logs::v1 as logs, metrics::v1 as metrics, trace::v1 as trace},
    common::v1::{KeyValue as Attribute, any_value},
    metrics::v1::{metric::Data, number_data_point},
};
use prost::Message;
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::Mutex, time::Duration};
use tokio::{net::TcpListener, sync::oneshot};
use tokio_stream::wrappers::TcpListenerStream;
use tower::ServiceExt;
use tracing::Instrument;

#[derive(Default)]
struct Received {
    traces: Vec<trace::ExportTraceServiceRequest>,
    metrics: Vec<metrics::ExportMetricsServiceRequest>,
    logs: Vec<logs::ExportLogsServiceRequest>,
}

#[derive(Clone)]
struct Collector {
    received: Arc<Mutex<Received>>,
    mode: String,
}

impl Collector {
    async fn reply<T: Default>(&self) -> Result<tonic::Response<T>, tonic::Status> {
        if self.mode.starts_with("blocked") {
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
        if self.mode == "reject" {
            Err(tonic::Status::unavailable(
                "fixture collector rejected export",
            ))
        } else {
            Ok(tonic::Response::new(T::default()))
        }
    }
}

#[tonic::async_trait]
impl trace::trace_service_server::TraceService for Collector {
    async fn export(
        &self,
        req: tonic::Request<trace::ExportTraceServiceRequest>,
    ) -> Result<tonic::Response<trace::ExportTraceServiceResponse>, tonic::Status> {
        assert_eq!(req.metadata().get("fixture-key").unwrap(), "fixture-value");
        self.received.lock().unwrap().traces.push(req.into_inner());
        self.reply().await
    }
}
#[tonic::async_trait]
impl metrics::metrics_service_server::MetricsService for Collector {
    async fn export(
        &self,
        req: tonic::Request<metrics::ExportMetricsServiceRequest>,
    ) -> Result<tonic::Response<metrics::ExportMetricsServiceResponse>, tonic::Status> {
        assert_eq!(req.metadata().get("fixture-key").unwrap(), "fixture-value");
        self.received.lock().unwrap().metrics.push(req.into_inner());
        self.reply().await
    }
}
#[tonic::async_trait]
impl logs::logs_service_server::LogsService for Collector {
    async fn export(
        &self,
        req: tonic::Request<logs::ExportLogsServiceRequest>,
    ) -> Result<tonic::Response<logs::ExportLogsServiceResponse>, tonic::Status> {
        assert_eq!(req.metadata().get("fixture-key").unwrap(), "fixture-value");
        self.received.lock().unwrap().logs.push(req.into_inner());
        self.reply().await
    }
}

fn attributes(values: &[Attribute]) -> BTreeMap<String, Value> {
    values
        .iter()
        .map(|a| {
            let value = match a.value.as_ref().unwrap().value.as_ref().unwrap() {
                any_value::Value::StringValue(v) => json!(v),
                any_value::Value::IntValue(v) => json!(v),
                any_value::Value::BoolValue(v) => json!(v),
                other => panic!("unexpected fixture attribute: {other:?}"),
            };
            (a.key.clone(), value)
        })
        .collect()
}

fn inspect(data: &Received, sampled: bool, delta: bool) -> Value {
    let trace_resource = data
        .traces
        .iter()
        .flat_map(|r| &r.resource_spans)
        .next()
        .map(|r| attributes(&r.resource.as_ref().unwrap().attributes));
    let metric_resource = attributes(
        &data.metrics[0].resource_metrics[0]
            .resource
            .as_ref()
            .unwrap()
            .attributes,
    );
    let log_resource = attributes(
        &data.logs[0].resource_logs[0]
            .resource
            .as_ref()
            .unwrap()
            .attributes,
    );
    for resource in [&metric_resource, &log_resource]
        .into_iter()
        .chain(trace_resource.as_ref())
    {
        assert_eq!(resource["fixture.resource"], "retained");
        assert_eq!(resource["telemetry.sdk.language"], "rust");
        assert_eq!(resource["telemetry.sdk.name"], "opentelemetry");
        assert!(matches!(
            resource["telemetry.sdk.version"].as_str(),
            Some("0.32.1" | "0.33.1")
        ));
    }

    let spans: Vec<_> = data
        .traces
        .iter()
        .flat_map(|r| &r.resource_spans)
        .flat_map(|r| {
            assert_eq!(
                attributes(&r.resource.as_ref().unwrap().attributes)["service.name"],
                "digimon-api"
            );
            r.scope_spans.iter().flat_map(|s| {
                assert_eq!(s.scope.as_ref().unwrap().name, "digimon-api");
                assert!(s.scope.as_ref().unwrap().version.is_empty());
                assert!(s.scope.as_ref().unwrap().attributes.is_empty());
                assert!(s.schema_url.is_empty());
                &s.spans
            })
        })
        .collect();
    let logs: Vec<_> = data
        .logs
        .iter()
        .flat_map(|r| &r.resource_logs)
        .flat_map(|r| {
            assert_eq!(
                attributes(&r.resource.as_ref().unwrap().attributes)["service.name"],
                "digimon-api"
            );
            r.scope_logs.iter().flat_map(|s| {
                assert!(s.scope.as_ref().unwrap().version.is_empty());
                assert!(s.scope.as_ref().unwrap().attributes.is_empty());
                assert!(s.schema_url.is_empty());
                &s.log_records
            })
        })
        .collect();
    assert!(
        !logs.is_empty(),
        "logs must still export when trace sampling is off"
    );
    let fixture = logs
        .iter()
        .find(|l| {
            l.body.as_ref().and_then(|v| v.value.as_ref())
                == Some(&any_value::Value::StringValue("telemetry fixture".into()))
        })
        .expect("real log body");
    let fixture_scope = data
        .logs
        .iter()
        .flat_map(|r| &r.resource_logs)
        .flat_map(|r| &r.scope_logs)
        .find(|s| s.log_records.iter().any(|l| l.body == fixture.body))
        .unwrap();
    assert_eq!(fixture_scope.scope.as_ref().unwrap().name, "api_fixture");
    assert_eq!(fixture.severity_text, "INFO");
    assert_eq!(fixture.severity_number, 9);
    assert_eq!(attributes(&fixture.attributes)["fixture"], "retained");
    if sampled {
        let failure = spans
            .iter()
            .find(|s| s.name == "fixture.server_error")
            .unwrap();
        assert_eq!(failure.status.as_ref().unwrap().code, 2);
        let parent = spans.iter().find(|s| s.name == "fixture.parent").unwrap();
        let child = spans.iter().find(|s| s.name == "fixture.child").unwrap();
        assert_eq!(child.parent_span_id, parent.span_id);
        assert_eq!(child.trace_id, parent.trace_id);
        assert_eq!(fixture.trace_id, child.trace_id);
        assert_eq!(fixture.span_id, child.span_id);
        assert_eq!(parent.trace_id.len(), 16);
        assert_eq!(parent.span_id.len(), 8);
        assert_eq!(child.span_id.len(), 8);
        for id in [&parent.trace_id, &parent.span_id, &child.span_id] {
            assert!(id.iter().any(|b| *b != 0));
        }
        let http: Vec<_> = spans.iter().filter(|s| s.name == "http.request").collect();
        assert_eq!(
            http.len(),
            5,
            "health and image requests must have no HTTP trace"
        );
        for span in http {
            let attrs = attributes(&span.attributes);
            assert!(matches!(
                attrs["route"].as_str(),
                Some("/v1/meta/rules" | "/v1/cards/{card_number}" | "unmatched")
            ));
            assert_eq!(attrs["method"], "GET");
            assert_eq!(
                attrs["status"],
                if attrs["route"] == "/v1/meta/rules" {
                    "200"
                } else {
                    "404"
                }
            );
            assert_eq!(span.parent_span_id, parent.span_id);
        }
        let engine: Vec<_> = spans
            .iter()
            .filter(|s| s.name == "engine.run_step")
            .collect();
        assert!(!engine.is_empty());
        assert!(engine.iter().all(|s| s.trace_id == parent.trace_id));
        assert!(!spans.iter().any(|s| s.name == "excluded.export.stack"));
    } else {
        assert!(
            spans.is_empty(),
            "trace sampling must not disable metrics or logs"
        );
    }
    assert!(
        !logs
            .iter()
            .any(|l| l.body.as_ref().and_then(|v| v.value.as_ref())
                == Some(&any_value::Value::StringValue(
                    "excluded exporter event".into()
                )))
    );

    let mut instruments = BTreeMap::new();
    for resource in data.metrics.iter().flat_map(|r| &r.resource_metrics) {
        assert_eq!(
            attributes(&resource.resource.as_ref().unwrap().attributes)["service.name"],
            "digimon-api"
        );
        for scope in &resource.scope_metrics {
            assert_eq!(scope.scope.as_ref().unwrap().name, "digimon-api");
            assert!(scope.scope.as_ref().unwrap().version.is_empty());
            assert!(scope.scope.as_ref().unwrap().attributes.is_empty());
            assert!(scope.schema_url.is_empty());
            for metric in &scope.metrics {
                assert!(!metric.description.is_empty());
                let data = metric.data.as_ref().unwrap();
                let kind = match metric.name.as_str() {
                    "http.server.request.duration"
                    | "engine.step.duration"
                    | "ws.step.duration" => {
                        assert!(matches!(data, Data::Histogram(_)));
                        "histogram"
                    }
                    "ws.connections.active" | "matches.active" | "ws.messages" | "ai.admission" => {
                        assert!(matches!(data, Data::Sum(_)));
                        "sum"
                    }
                    "rooms.open" | "api.telemetry.time" | "ai.last.limit.time" => {
                        assert!(matches!(data, Data::Gauge(_)));
                        "gauge"
                    }
                    _ => panic!("unexpected instrument"),
                };
                let points = match data {
                    Data::Histogram(hist) => {
                        assert_eq!(metric.unit, "s");
                        assert_eq!(hist.aggregation_temporality, if delta {1} else {2});
                        hist.data_points.iter().map(|p| {
                            assert!(p.sum.unwrap().is_finite() && p.sum.unwrap() > 0.0);
                            assert_eq!(p.bucket_counts.iter().sum::<u64>(), p.count);
                            json!({"attributes": attributes(&p.attributes), "count": p.count, "bounds":p.explicit_bounds, "buckets":p.bucket_counts, "sum":p.sum})
                        }).collect::<Vec<_>>()
                    }
                    Data::Sum(sum) => {
                        assert_eq!(sum.aggregation_temporality,if delta && sum.is_monotonic {1} else {2});
                        assert_eq!(sum.is_monotonic, matches!(metric.name.as_str(), "ws.messages" | "ai.admission"));
                        sum.data_points.iter().map(|p| json!({"attributes":attributes(&p.attributes), "value":match p.value.as_ref().unwrap() { number_data_point::Value::AsInt(v) => *v, _ => panic!("integer counter") }})).collect()
                    }
                    Data::Gauge(gauge) => gauge.data_points.iter().map(|p| json!({"attributes":attributes(&p.attributes), "value":match p.value.as_ref().unwrap() { number_data_point::Value::AsInt(v) => *v, _ => panic!("integer gauge") }})).collect(),
                    other => panic!("unexpected metric: {other:?}"),
                };
                instruments.insert(
                    metric.name.clone(),
                    json!({"kind":kind,"unit":metric.unit,"description":metric.description,"points":points}),
                );
            }
        }
    }
    assert_eq!(instruments.len(), 10);
    assert!(
        instruments["ai.last.limit.time"]["points"][0]["value"]
            .as_u64()
            .unwrap()
            > 0
    );
    assert_eq!(
        instruments["ai.admission"]["points"][0]["attributes"]["outcome"],
        "local_limit"
    );
    assert!(
        instruments["api.telemetry.time"]["points"][0]["value"]
            .as_u64()
            .unwrap()
            > 0
    );
    for (name, value) in [
        ("ws.connections.active", 1),
        ("matches.active", 2),
        ("ws.messages", 2),
        ("rooms.open", 7),
    ] {
        assert_eq!(instruments[name]["points"][0]["value"], value);
    }
    assert_eq!(
        instruments["ws.messages"]["points"][0]["attributes"]["type"],
        "Answer"
    );
    let http = instruments["http.server.request.duration"]["points"]
        .as_array()
        .unwrap();
    assert_eq!(
        http.iter()
            .map(|p| p["count"].as_u64().unwrap())
            .sum::<u64>(),
        7
    );
    assert!(http.iter().any(|p| p["attributes"]["route"] == "/healthz"));
    assert!(
        http.iter()
            .any(|p| p["attributes"]["route"] == "unmatched" && p["count"] == 3),
        "two missing routes and the image service share the existing unmatched bucket"
    );
    assert!(
        http.iter()
            .any(|p| p["attributes"]["route"] == "/v1/cards/{card_number}" && p["count"] == 2)
    );
    assert!(http.iter().all(|p| p["attributes"]["method"] == "GET"));
    for p in http {
        assert_eq!(
            p["attributes"]["status"].as_i64().unwrap(),
            if p["attributes"]["route"] == "/healthz"
                || p["attributes"]["route"] == "/v1/meta/rules"
            {
                200
            } else {
                404
            }
        );
    }
    assert_eq!(
        http[0]["bounds"],
        json!([
            0.001, 0.0025, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0
        ])
    );
    for name in ["engine.step.duration", "ws.step.duration"] {
        for p in instruments[name]["points"].as_array().unwrap() {
            assert_eq!(p["count"], 1);
            assert_eq!(
                p["bounds"],
                json!([
                    0.0005, 0.001, 0.0025, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0
                ])
            );
        }
    }
    let engine = instruments["engine.step.duration"]["points"]
        .as_array()
        .unwrap();
    assert_eq!(engine.len(), 2);
    for (mode, sum) in [("hotseat", 0.012), ("bot", 0.023)] {
        assert!(
            engine
                .iter()
                .any(|p| p["attributes"]["mode"] == mode && p["sum"] == sum)
        );
    }
    assert_eq!(instruments["ws.step.duration"]["points"][0]["sum"], 0.034);
    json!({"sampled":sampled,"spans":spans.len(),"logs":logs.len(),"instruments":instruments,"resources":{"traces":trace_resource,"metrics":metric_resource,"logs":log_resource}})
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires dedicated DATABASE_URL and REDIS_URL, plus Meilisearch health"]
async fn collector_preserves_signals_and_failure_isolation() {
    let Ok(mode) = std::env::var("DTCG_OTEL_CASE") else {
        for (mode, sampler, ratio) in [
            ("signals", "always_on", "1"),
            ("sensitive", "always_on", "1"),
            ("off", "always_on", "1"),
            ("malformed", "always_on", "1"),
            ("unavailable", "always_on", "1"),
            ("reject", "always_on", "1"),
            ("blocked", "always_on", "1"),
            ("blocked_active", "always_on", "1"),
            ("always_off", "always_off", "1"),
            ("ratio_zero", "traceidratio", "0"),
            ("ratio_one", "traceidratio", "1"),
            ("parentbased_off", "parentbased_always_off", "1"),
            ("parentbased_on", "parentbased_always_on", "1"),
            ("bad_temporality", "always_on", "1"),
            ("empty_temporality", "always_on", "1"),
            ("bad_compression", "always_on", "1"),
            ("empty_compression", "always_on", "1"),
            ("uncompiled_gzip", "always_on", "1"),
            ("none_compression", "always_on", "1"),
            ("signal_compression", "always_on", "1"),
            ("protocol_ignored", "always_on", "1"),
            ("signal_headers", "always_on", "1"),
            ("delta", "always_on", "1"),
            ("lowmemory", "always_on", "1"),
            ("uppercase_temporality", "always_on", "1"),
            ("parent_ratio_zero", "parentbased_traceidratio", "0"),
            ("parent_ratio_one", "parentbased_traceidratio", "1"),
            ("remote_sampled", "parentbased_always_off", "1"),
            ("remote_unsampled", "parentbased_always_on", "1"),
            ("managed", "always_off", "0"),
            ("invalid_ratio", "traceidratio", "NaN"),
            ("invalid_sampler", "unknown-fixture", "1"),
            #[cfg(unix)]
            ("unix_endpoint", "always_on", "1"),
            #[cfg(unix)]
            ("unix_canonical", "always_on", "1"),
        ] {
            let mut command = tokio::process::Command::new(std::env::current_exe().unwrap());
            for (key, _) in std::env::vars_os().filter(|(k, _)| {
                k.to_string_lossy().starts_with("OTEL_") || k == "DIGINEXUS_OTEL_MANAGED"
            }) {
                command.env_remove(key);
            }
            command.args(["--exact","telemetry::integration_tests::collector_preserves_signals_and_failure_isolation","--ignored","--nocapture"])
                .env("DTCG_OTEL_CASE",mode).env("OTEL_TRACES_SAMPLER",sampler).env("OTEL_TRACES_SAMPLER_ARG",ratio)
                .env("RUST_LOG","debug,sqlx=warn").env("OTEL_EXPORTER_OTLP_TIMEOUT","250")
                .env("OTEL_EXPORTER_OTLP_HEADERS","fixture-key=fixture-value")
                .env("OTEL_METRIC_EXPORT_INTERVAL","3600000").env("OTEL_BSP_SCHEDULE_DELAY","3600000").env("OTEL_BLRP_SCHEDULE_DELAY","3600000")
                .kill_on_drop(true);
            match mode {
                "managed" => {
                    command.env("DIGINEXUS_OTEL_MANAGED", "1");
                }
                "sensitive" => {
                    command.env("RUST_LOG", "trace,sea_orm::driver::sqlx_postgres=trace,sqlx::query=trace,reqwest::connect=trace,lettre::transport::smtp=trace");
                }
                "blocked_active" => {
                    command.env("OTEL_EXPORTER_OTLP_TIMEOUT", "2000");
                }
                "delta" | "lowmemory" => {
                    command.env("OTEL_EXPORTER_OTLP_METRICS_TEMPORALITY_PREFERENCE", mode);
                }
                "uppercase_temporality" => {
                    command.env(
                        "OTEL_EXPORTER_OTLP_METRICS_TEMPORALITY_PREFERENCE",
                        "CUMULATIVE",
                    );
                }
                "bad_temporality" => {
                    command.env(
                        "OTEL_EXPORTER_OTLP_METRICS_TEMPORALITY_PREFERENCE",
                        "invalid",
                    );
                }
                "empty_temporality" => {
                    command.env("OTEL_EXPORTER_OTLP_METRICS_TEMPORALITY_PREFERENCE", "");
                }
                "bad_compression" => {
                    command.env("OTEL_EXPORTER_OTLP_COMPRESSION", "invalid");
                }
                "empty_compression" => {
                    command.env("OTEL_EXPORTER_OTLP_COMPRESSION", "");
                }
                "uncompiled_gzip" => {
                    command.env("OTEL_EXPORTER_OTLP_COMPRESSION", "gzip");
                }
                "none_compression" => {
                    command.env("OTEL_EXPORTER_OTLP_COMPRESSION", "none");
                }
                "signal_compression" => {
                    command.env("OTEL_EXPORTER_OTLP_LOGS_COMPRESSION", "zstd");
                }
                "signal_headers" => {
                    command.env("OTEL_EXPORTER_OTLP_HEADERS", "fixture-key=wrong-generic");
                    for name in [
                        "OTEL_EXPORTER_OTLP_TRACES_HEADERS",
                        "OTEL_EXPORTER_OTLP_METRICS_HEADERS",
                        "OTEL_EXPORTER_OTLP_LOGS_HEADERS",
                    ] {
                        command.env(name, "fixture-key=fixture-value");
                    }
                }
                "protocol_ignored" => {
                    command
                        .env("OTEL_EXPORTER_OTLP_PROTOCOL", "http/json")
                        .env("OTEL_EXPORTER_OTLP_TRACES_ENDPOINT", "http://127.0.0.1:1");
                }
                _ => {}
            }
            command.env("OTEL_RESOURCE_ATTRIBUTES", "fixture.resource=retained");
            let output = tokio::time::timeout(Duration::from_secs(40), command.output())
                .await
                .expect("bounded isolated telemetry scenario")
                .unwrap();
            assert!(
                output.status.success(),
                "{mode} failed:\n{}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(
                !String::from_utf8_lossy(&output.stdout)
                    .contains("production-safety-test-secret-canary")
            );
            assert!(
                !String::from_utf8_lossy(&output.stderr)
                    .contains("production-safety-test-secret-canary")
            );
            println!("OTLP scenario {mode}: passed");
        }
        return;
    };
    if matches!(mode.as_str(), "invalid_ratio" | "invalid_sampler") {
        use opentelemetry::trace::{SpanKind, TraceId};
        use opentelemetry_sdk::trace::{SamplingDecision, ShouldSample};
        let result = sampler_from_env().should_sample(
            None,
            TraceId::from_bytes([255; 16]),
            "fixture",
            &SpanKind::Server,
            &[],
            &[],
        );
        assert_eq!(result.decision, SamplingDecision::Drop);
        return;
    }
    let received = Arc::new(Mutex::new(Received::default()));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let endpoint = format!("http://{address}");
    #[cfg(unix)]
    let unix_path = mode.starts_with("unix_").then(|| {
        std::env::temp_dir().join(format!(
            "telemetry-test-{}-{}.sock",
            std::process::id(),
            mode
        ))
    });
    #[cfg(unix)]
    let unix_listener = unix_path.as_ref().map(|p| {
        assert!(!p.exists());
        tokio::net::UnixListener::bind(p).unwrap()
    });
    #[cfg(unix)]
    let endpoint = if let Some(path) = &unix_path {
        format!(
            "unix:{}{}",
            if mode == "unix_canonical" { "//" } else { "" },
            path.display()
        )
    } else {
        endpoint
    };
    let (stop, done) = oneshot::channel();
    let collector = Collector {
        received: received.clone(),
        mode: mode.clone(),
    };
    let server = if mode == "unavailable" {
        drop(listener);
        None
    } else {
        Some(tokio::spawn(async move {
            let server = tonic::transport::Server::builder()
                .add_service(trace::trace_service_server::TraceServiceServer::new(
                    collector.clone(),
                ))
                .add_service(metrics::metrics_service_server::MetricsServiceServer::new(
                    collector.clone(),
                ))
                .add_service(logs::logs_service_server::LogsServiceServer::new(collector));
            #[cfg(unix)]
            if let Some(unix) = unix_listener {
                server
                    .serve_with_incoming_shutdown(
                        tokio_stream::wrappers::UnixListenerStream::new(unix),
                        async {
                            let _ = done.await;
                        },
                    )
                    .await
                    .unwrap();
                return;
            }
            server
                .serve_with_incoming_shutdown(TcpListenerStream::new(listener), async {
                    let _ = done.await;
                })
                .await
                .unwrap();
        }))
    };
    let telemetry = init(match mode.as_str() {
        "off" => None,
        "malformed" => Some("http://[invalid"),
        _ => Some(&endpoint),
    });
    let disabled = matches!(
        mode.as_str(),
        "off"
            | "malformed"
            | "bad_temporality"
            | "empty_temporality"
            | "bad_compression"
            | "empty_compression"
            | "uncompiled_gzip"
            | "none_compression"
            | "signal_compression"
    );
    assert_eq!(telemetry.tracer_provider.is_none(), disabled);
    assert_eq!(telemetry.meter_provider.is_none(), disabled);
    assert_eq!(telemetry.logger_provider.is_none(), disabled);
    let mut cfg = config::AppConfig::init();
    cfg.erasure_journal_dir = crate::state::test_erasure_journal();
    cfg.database_url = std::env::var("DATABASE_URL").expect("dedicated DATABASE_URL");
    cfg.redis_url = std::env::var("REDIS_URL").expect("dedicated REDIS_URL");
    cfg.storage_dir = std::env::temp_dir()
        .join("telemetry-test-nonexistent-images")
        .to_string_lossy()
        .into_owned();
    cfg.smtp_url.clear();
    cfg.jwt_secret = "telemetry-fixture-only".into();
    let state = crate::state::AppState::from_config(&cfg).await.unwrap();
    let registry = state.registry.clone();
    let metrics = state.metrics.clone();
    let app = crate::router::router(state);
    let parent = tracing::info_span!("fixture.parent");
    if matches!(mode.as_str(), "remote_sampled" | "remote_unsampled") {
        use opentelemetry::trace::{
            SpanContext, SpanId, TraceContextExt, TraceFlags, TraceId, TraceState,
        };
        use tracing_opentelemetry::OpenTelemetrySpanExt;
        let remote = SpanContext::new(
            TraceId::from_bytes([0x61; 16]),
            SpanId::from_bytes([0x16; 8]),
            if mode == "remote_sampled" {
                TraceFlags::SAMPLED
            } else {
                TraceFlags::default()
            },
            true,
            TraceState::default(),
        );
        parent
            .set_parent(opentelemetry::Context::new().with_remote_span_context(remote))
            .unwrap();
    }
    async {
        let deck = engine_core::Deck {
            main: vec!["ST1-03".into(); 50],
            eggs: vec!["ST1-01".into(); 5],
        };
        let (_, projection) = live_match::run_step(
            &registry,
            live_match::EngineInput::Begin {
                d0: deck.clone(),
                d1: deck,
                first: 0,
                seed: 616,
            },
        )
        .unwrap();
        assert!(projection.output.decision.is_some());
        tracing::info_span!("fixture.child").in_scope(
            || tracing::info!(target:"api_fixture",fixture="retained","telemetry fixture"),
        );
        let failure = tracing::info_span!("fixture.server_error", status = tracing::field::Empty);
        crate::router::record_http_response(&failure, axum::http::StatusCode::SERVICE_UNAVAILABLE);
        drop(failure);
        tracing::trace_span!(target:"sea_orm::driver::sqlx_postgres", "secret_span", credential="production-safety-test-secret-canary")
            .in_scope(|| tracing::trace!(target:"sqlx::query", credential="production-safety-test-secret-canary", "private event"));
        tracing::trace!(target:"lettre::transport::smtp", credential="production-safety-test-secret-canary", "private mail transport");
        tracing::trace!(target:"reqwest::connect", credential="production-safety-test-secret-canary", "private HTTP transport");
        tracing::info_span!(target:"opentelemetry::fixture","excluded.export.stack")
            .in_scope(|| tracing::warn!(target:"opentelemetry::fixture","excluded exporter event"));
        for (path, status) in [
            ("/v1/meta/rules", 200),
            ("/v1/cards/telemetry-test-missing-a", 404),
            ("/v1/cards/telemetry-test-missing-b", 404),
            ("/unknown-fixture-a", 404),
            ("/unknown-fixture-b", 404),
            ("/healthz", 200),
            ("/images/missing-fixture", 404),
        ] {
            let response = tokio::time::timeout(
                Duration::from_secs(5),
                app.clone()
                    .oneshot(Request::get(path).body(Body::empty()).unwrap()),
            )
            .await
            .expect("collector must not block requests")
            .unwrap();
            assert_eq!(response.status().as_u16(), status);
            if path == "/v1/meta/rules" {
                let body = axum::body::to_bytes(response.into_body(), 1_000_000)
                    .await
                    .unwrap();
                let value: Value = serde_json::from_slice(&body).unwrap();
                assert_eq!(value["rules_version"], restriction::RULES_VERSION);
                assert!(value["restriction"].is_object());
            }
        }
        metrics.record_ai_admission("local_limit");
        metrics.ws_connections.add(2, &[]);
        metrics.ws_connections.add(-1, &[]);
        metrics.matches_active.add(3, &[]);
        metrics.matches_active.add(-1, &[]);
        metrics
            .ws_messages
            .add(2, &[KeyValue::new("type", "Answer")]);
        metrics.record_engine_step("hotseat", 0.012);
        metrics.record_engine_step("bot", 0.023);
        metrics.ws_step.record(0.034, &[]);
        metrics.rooms_open.store(7, Ordering::Relaxed);
    }
    .instrument(parent)
    .await;
    if mode == "blocked_active" {
        let trace = telemetry.tracer_provider.as_ref().unwrap().clone();
        let meter = telemetry.meter_provider.as_ref().unwrap().clone();
        let logger = telemetry.logger_provider.as_ref().unwrap().clone();
        let exports = [
            tokio::task::spawn_blocking(move || trace.force_flush()),
            tokio::task::spawn_blocking(move || meter.force_flush()),
            tokio::task::spawn_blocking(move || logger.force_flush()),
        ];
        tokio::time::timeout(Duration::from_secs(2), async {
            loop {
                let started = {
                    let data = received.lock().unwrap();
                    !data.traces.is_empty() && !data.metrics.is_empty() && !data.logs.is_empty()
                };
                if started {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
        })
        .await
        .expect("all three exports entered the blocked collector");
        assert!(exports.iter().all(|task| !task.is_finished()));
        let response = tokio::time::timeout(
            Duration::from_secs(1),
            app.clone()
                .oneshot(Request::get("/v1/meta/rules").body(Body::empty()).unwrap()),
        )
        .await
        .expect("API responds during active export failure")
        .unwrap();
        assert_eq!(response.status().as_u16(), 200);
        let body = axum::body::to_bytes(response.into_body(), 1_000_000)
            .await
            .unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&body).unwrap()["rules_version"],
            restriction::RULES_VERSION
        );
        assert!(
            exports.iter().all(|task| !task.is_finished()),
            "requests completed while exports were still blocked"
        );
        for task in exports {
            let _ = task.await.unwrap();
        }
    }
    let started = std::time::Instant::now();
    tokio::task::spawn_blocking(move || telemetry.shutdown())
        .await
        .unwrap();
    assert!(
        started.elapsed() < Duration::from_secs(15),
        "bounded shutdown under collector failure"
    );
    {
        let data = received.lock().unwrap();
        assert!(!format!("{:?}", data.traces).contains("production-safety-test-secret-canary"));
        assert!(!format!("{:?}", data.logs).contains("production-safety-test-secret-canary"));
        let report = if mode == "blocked_active" {
            assert!(!data.traces.is_empty() && !data.metrics.is_empty() && !data.logs.is_empty());
            json!({"api_responded_while_all_three_exports_were_blocked": true})
        } else if disabled || mode == "unavailable" {
            assert!(data.traces.is_empty() && data.metrics.is_empty() && data.logs.is_empty());
            json!({"disabled":disabled})
        } else {
            if matches!(mode.as_str(), "reject" | "blocked") {
                assert_eq!(
                    (data.traces.len(), data.metrics.len(), data.logs.len()),
                    (1, 1, 1),
                    "preserve single-attempt export"
                );
            }
            inspect(
                &data,
                !matches!(
                    mode.as_str(),
                    "always_off"
                        | "ratio_zero"
                        | "parentbased_off"
                        | "parent_ratio_zero"
                        | "remote_unsampled"
                ),
                matches!(mode.as_str(), "delta" | "lowmemory"),
            )
        };
        if let Ok(dir) = std::env::var("DTCG_OTEL_CAPTURE_DIR") {
            let dir = std::path::PathBuf::from(dir).join(&mode);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                dir.join("summary.json"),
                serde_json::to_vec_pretty(&report).unwrap(),
            )
            .unwrap();
            for (i, r) in data.traces.iter().enumerate() {
                std::fs::write(dir.join(format!("traces-{i}.bin")), r.encode_to_vec()).unwrap();
            }
            for (i, r) in data.metrics.iter().enumerate() {
                std::fs::write(dir.join(format!("metrics-{i}.bin")), r.encode_to_vec()).unwrap();
            }
            for (i, r) in data.logs.iter().enumerate() {
                std::fs::write(dir.join(format!("logs-{i}.bin")), r.encode_to_vec()).unwrap();
            }
        }
    }
    let _ = stop.send(());
    if let Some(task) = server {
        if mode.starts_with("blocked") {
            task.abort();
            assert!(task.await.unwrap_err().is_cancelled());
            return;
        }
        tokio::time::timeout(Duration::from_secs(2), task)
            .await
            .expect("collector stopped")
            .unwrap();
    }
    #[cfg(unix)]
    if let Some(path) = unix_path {
        std::fs::remove_file(path).unwrap();
    }
}

#[cfg(unix)]
#[path = "active_match_metrics_tests.rs"]
mod active_matches;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires isolated application services and the Collector rehearsal"]
async fn managed_collector_play_and_reconnect() {
    use futures_util::{SinkExt, StreamExt};
    use live_match::{EngineInput, RedisRoomStore, RoomStore, StepOp};
    use tokio_tungstenite::{connect_async, tungstenite::Message};

    let fixture = std::env::var("DIGINEXUS_OTEL_REHEARSAL_STATE").expect("dedicated fixture");
    let mut cfg = config::AppConfig::init();
    cfg.erasure_journal_dir = crate::state::test_erasure_journal();
    cfg.jwt_secret = "otel-rehearsal-fixture".into();
    cfg.smtp_url.clear();
    let telemetry = init(cfg.otel_endpoint());
    let state = crate::state::AppState::from_config(&cfg).await.unwrap();
    let (room_id, match_id, seats): (String, String, [String; 2]) =
        match std::fs::read_to_string(&fixture) {
            Ok(saved) => serde_json::from_str(&saved).unwrap(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let mut seats = [String::new(), String::new()];
                for seat in &mut seats {
                    let user = state
                        .uow
                        .user_repo()
                        .insert(
                            &format!("otel-{}@example.test", uuid::Uuid::new_v4()),
                            "unused",
                            "OTLP fixture",
                        )
                        .await
                        .unwrap();
                    state
                        .uow
                        .user_repo()
                        .set_email_verified(user.id)
                        .await
                        .unwrap();
                    *seat = user.id.to_string();
                }
                let room = state
                    .live
                    .create_room(&seats[0], "Host", "OTLP fixture", None)
                    .await
                    .unwrap();
                let rooms = RedisRoomStore::connect(cfg.redis_url().unwrap())
                    .await
                    .unwrap();
                rooms
                    .join_room(&room.id, &seats[1], "Guest", None)
                    .await
                    .unwrap()
                    .unwrap();
                let guest_room = state.live.get_room(&room.id).await.unwrap().unwrap();
                let guest_binding = guest_room.binding_version(&seats[1]).unwrap();
                rooms
                    .bind_presence(&seats[1], &room.id, guest_binding)
                    .await
                    .unwrap();
                let scenario = serde_json::from_value(json!({"players": [{}, {}]})).unwrap();
                let record = live_match::scenario_record(&state.registry, &scenario).unwrap();
                let (match_id, _) = state.match_store.new_match(record).await.unwrap();
                rooms
                    .mark_in_game(&room.id, &match_id)
                    .await
                    .unwrap()
                    .unwrap();
                let saved = (room.id, match_id, seats);
                std::fs::write(&fixture, serde_json::to_string(&saved).unwrap()).unwrap();
                saved
            }
            Err(error) => panic!("reading fixture: {error}"),
        };
    let (record, version) = state
        .match_store
        .load_match(&match_id)
        .await
        .unwrap()
        .unwrap();
    let (_, current) = live_match::run_step(
        &state.registry,
        EngineInput::step(record.cont, StepOp::Read),
    )
    .unwrap();
    let (seat, mut input) = if let Some(decision) = &current.output.decision {
        assert!(matches!(
            decision.kind,
            engine_core::DecisionKind::ChooseMode { .. }
        ));
        (
            decision.chooser,
            json!({"type":"Answer", "answer":engine_core::Answer::Number(0)}),
        )
    } else {
        let action = current
            .output
            .legal_actions
            .first()
            .expect("playable fixture");
        (
            current.output.to_act,
            json!({"type":"Act", "action":action}),
        )
    };
    let token = auth::issue_session(
        &state.jwt_keys,
        &seats[seat],
        "OTLP fixture",
        unix_time(),
        600,
    )
    .unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let app = crate::router::router(state.clone());
    let server = tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .await
        .unwrap();
    });

    tokio::time::timeout(Duration::from_secs(6), async {
        let (mut socket, _) = connect_async(format!("ws://{address}/v1/ws"))
            .await
            .unwrap();
        socket
            .send(Message::Text(
                json!({"type":"Hello", "token":token, "lang":"en"})
                    .to_string()
                    .into(),
            ))
            .await
            .unwrap();
        let mut saw_match = false;
        let sync = loop {
            let frame = socket.next().await.unwrap().unwrap();
            let message: Value = serde_json::from_str(frame.to_text().unwrap()).unwrap();
            match message["type"].as_str() {
                Some("MatchStarted") => saw_match = message["match_id"] == match_id,
                Some("Synchronized") => break message["sync_token"].as_str().unwrap().to_owned(),
                Some("Error") => panic!("fixture WebSocket rejected: {}", message["code"]),
                _ => {}
            }
        };
        assert!(saw_match, "Hello must restore the same match");
        input["room_id"] = json!(room_id);
        input["sync_token"] = json!(sync);
        socket
            .send(Message::Text(input.to_string().into()))
            .await
            .unwrap();
        loop {
            let (_, current) = state
                .match_store
                .load_match(&match_id)
                .await
                .unwrap()
                .unwrap();
            if current > version {
                break;
            }
            tokio::time::sleep(Duration::from_millis(15)).await;
        }
        socket.close(None).await.unwrap();
        let account = &seats[seat];
        let lifecycle_key =
            crate::rate_limit::Budget::new("connection-lifecycle", account, 1, 30).key;
        let mut redis = redis::Client::open(cfg.redis_url().unwrap())
            .unwrap()
            .get_multiplexed_async_connection()
            .await
            .unwrap();
        while state
            .rate_limiter
            .connected_elsewhere(account)
            .await
            .unwrap()
            || redis::cmd("EXISTS")
                .arg(&lifecycle_key)
                .query_async::<bool>(&mut redis)
                .await
                .unwrap()
        {
            tokio::time::sleep(Duration::from_millis(15)).await;
        }
    })
    .await
    .expect("match operations must finish independently of the Collector");
    server.abort();
    tokio::task::spawn_blocking(move || telemetry.shutdown())
        .await
        .unwrap();
}
