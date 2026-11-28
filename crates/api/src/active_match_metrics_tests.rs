use super::*;
use live_match::{MatchBus, MatchStore, RedisBus, RedisRoomStore, RedisStore, RoomStore};
use std::{fs::File, net::SocketAddr, path::PathBuf, process::Stdio, time::Instant};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
use tokio::process::{Child, Command};

struct OwnedRedis {
    container: String,
    cleanup: bool,
}

impl Drop for OwnedRedis {
    fn drop(&mut self) {
        if !self.cleanup {
            return;
        }
        for args in [vec!["ACL", "SETUSER", "default", "+scan"], vec!["FLUSHDB"]] {
            let _ = std::process::Command::new("docker")
                .args(["exec", &self.container, "redis-cli"])
                .args(args)
                .output();
        }
    }
}

fn owned_redis() -> (OwnedRedis, String) {
    let url = std::env::var("ACTIVE_MATCH_METRICS_REDIS_URL").expect("dedicated Redis URL");
    let address: SocketAddr = url
        .strip_prefix("redis://")
        .unwrap()
        .trim_end_matches('/')
        .parse()
        .unwrap();
    assert!(address.ip().is_loopback() && ![6379, 6381].contains(&address.port()));
    let container = std::env::var("ACTIVE_MATCH_METRICS_REDIS_CONTAINER").expect("owned Redis");
    let output = std::process::Command::new("docker")
        .args(["inspect", &container])
        .output()
        .unwrap();
    assert!(output.status.success());
    let inspect: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        inspect[0]["Config"]["Labels"]["codex.task"],
        "active_matches_test"
    );
    assert_eq!(
        inspect[0]["NetworkSettings"]["Ports"]["6379/tcp"][0]["HostPort"]
            .as_str()
            .unwrap(),
        address.port().to_string()
    );
    (
        OwnedRedis {
            container,
            cleanup: false,
        },
        url,
    )
}

fn latest(data: &Received) -> BTreeMap<String, (u64, i64)> {
    let mut values = BTreeMap::new();
    for resource in data.metrics.iter().flat_map(|r| &r.resource_metrics) {
        let attrs = attributes(&resource.resource.as_ref().unwrap().attributes);
        let Some(node) = attrs.get("service.instance.id").and_then(Value::as_str) else {
            continue;
        };
        for metric in resource
            .scope_metrics
            .iter()
            .flat_map(|s| &s.metrics)
            .filter(|m| m.name == "matches.active")
        {
            assert_eq!(
                metric.description,
                "online matches currently in game (drifts on restart)"
            );
            assert!(metric.unit.is_empty());
            let Data::Sum(sum) = metric.data.as_ref().unwrap() else {
                panic!("expected original Sum")
            };
            assert!(!sum.is_monotonic);
            assert_eq!(sum.aggregation_temporality, 2);
            for point in &sum.data_points {
                assert!(point.attributes.is_empty());
                let Some(number_data_point::Value::AsInt(value)) = point.value else {
                    panic!("expected i64")
                };
                let entry = values.entry(node.to_owned()).or_insert((0, 0));
                if point.time_unix_nano >= entry.0 {
                    *entry = (point.time_unix_nano, value);
                }
            }
        }
    }
    values
}

async fn expect_count(received: &Arc<Mutex<Received>>, expected: i64) {
    let deadline = Instant::now() + Duration::from_secs(14);
    loop {
        let values = latest(&received.lock().unwrap());
        if values.len() == 2 && values.values().all(|(_, n)| *n == expected) {
            assert_eq!(values.values().map(|(_, n)| *n).max(), Some(expected));
            return;
        }
        assert!(
            Instant::now() < deadline,
            "expected both API producers to report {expected}, observed {values:?}"
        );
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
}

async fn healthy(base: &str, path: &str) -> bool {
    tokio::time::timeout(Duration::from_secs(2), async {
        let mut stream =
            tokio::net::TcpStream::connect(base.strip_prefix("http://").unwrap()).await?;
        stream
            .write_all(
                format!("GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                    .as_bytes(),
            )
            .await?;
        let mut line = String::new();
        tokio::io::BufReader::new(stream)
            .read_line(&mut line)
            .await?;
        Ok::<_, std::io::Error>(line.split_whitespace().nth(1) == Some("200"))
    })
    .await
    .is_ok_and(|result| result.unwrap_or(false))
}

async fn spawn_node(
    node: &str,
    endpoint: &str,
    url: &str,
    out: &std::path::Path,
    generation: u8,
) -> (Child, String) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    drop(listener);
    let binary = PathBuf::from(
        std::env::var("ACTIVE_MATCH_METRICS_API_BINARY").expect("explicit production API binary"),
    );
    assert!(binary.is_absolute() && binary.is_file());
    let mut command = Command::new(binary);
    for (key, _) in
        std::env::vars_os().filter(|(key, _)| key.to_string_lossy().starts_with("OTEL_"))
    {
        command.env_remove(key);
    }
    let file = File::create(out.join(format!("{node}-{generation}.log"))).unwrap();
    let child = command
        .env("REDIS_URL", url)
        .env("API_ADDR", address.to_string())
        .env(
            "ACCOUNT_ERASURE_JOURNAL_DIR",
            crate::state::test_erasure_journal(),
        )
        .env("SMTP_URL", "")
        .env("RUST_LOG", "warn")
        .env("OTEL_EXPORTER_OTLP_ENDPOINT", endpoint)
        .env(
            "OTEL_RESOURCE_ATTRIBUTES",
            format!("service.instance.id={node}"),
        )
        .env("OTEL_EXPORTER_OTLP_HEADERS", "fixture-key=fixture-value")
        .env("OTEL_METRIC_EXPORT_INTERVAL", "100")
        .stdout(Stdio::from(file.try_clone().unwrap()))
        .stderr(Stdio::from(file))
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let base = format!("http://{address}");
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        if healthy(&base, "/healthz").await {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "API {node} failed to become ready; see {}",
            out.display()
        );
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    (child, base)
}

async fn stop_node(child: &mut Child) {
    let pid = child.id().unwrap();
    assert!(
        std::process::Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .status()
            .unwrap()
            .success()
    );
    assert!(
        tokio::time::timeout(Duration::from_secs(10), child.wait())
            .await
            .unwrap()
            .unwrap()
            .success()
    );
}

async fn running_room(
    rooms: &RedisRoomStore,
    store: &RedisStore,
    registry: &engine_core::Registry,
) -> live_match::Room {
    let host = uuid::Uuid::new_v4().to_string();
    let room = rooms
        .create_room(&host, "Host", "Metric fixture", None)
        .await
        .unwrap();
    rooms
        .join_room(&room.id, &format!("{host}-guest"), "Guest", None)
        .await
        .unwrap();
    for seat in 0..2 {
        rooms
            .set_deck(&room.id, seat, Some("fixture".into()))
            .await
            .unwrap();
        rooms.set_ready(&room.id, seat, true).await.unwrap();
    }
    let scenario = serde_json::from_value(
        json!({"memory":6,"players":[{"hand":["ST1-02"]},{"hand":["BT1-011"]}]}),
    )
    .unwrap();
    let (id, _) = store
        .new_match(live_match::scenario_record(registry, &scenario).unwrap())
        .await
        .unwrap();
    rooms.mark_in_game(&room.id, &id).await.unwrap().unwrap()
}

async fn run_scenario(startup: bool) {
    let (mut owned, url) = owned_redis();
    let client = redis::Client::open(url.as_str()).unwrap();
    let mut connection = client.get_multiplexed_async_connection().await.unwrap();
    assert_eq!(
        redis::cmd("DBSIZE")
            .query_async::<u64>(&mut connection)
            .await
            .unwrap(),
        0,
        "fresh dedicated Redis required"
    );
    owned.cleanup = true;
    let path = PathBuf::from(
        std::env::var("ACTIVE_MATCH_METRICS_CAPTURE_DIR").expect("scratch output directory"),
    );
    assert!(
        path.is_absolute()
            && path.components().any(|c| c.as_os_str() == ".scratch")
            && !path.exists()
    );
    std::fs::create_dir_all(&path).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    let received = Arc::new(Mutex::new(Received::default()));
    let collector = Collector {
        received: received.clone(),
        mode: "signals".into(),
    };
    let server = tokio::spawn(
        tonic::transport::Server::builder()
            .add_service(trace::trace_service_server::TraceServiceServer::new(
                collector.clone(),
            ))
            .add_service(metrics::metrics_service_server::MetricsServiceServer::new(
                collector.clone(),
            ))
            .add_service(logs::logs_service_server::LogsServiceServer::new(collector))
            .serve_with_incoming(TcpListenerStream::new(listener)),
    );
    let rooms = RedisRoomStore::connect(&url).await.unwrap();
    let store = RedisStore::connect(&url).await.unwrap();
    let registry = engine_core::card_registry();
    let first = if startup {
        Some(running_room(&rooms, &store, &registry).await)
    } else {
        None
    };
    let (mut one, one_url) = spawn_node("node-a", &endpoint, &url, &path, 0).await;
    let (mut two, _) = spawn_node("node-b", &endpoint, &url, &path, 0).await;
    let bus = RedisBus::connect(&url).await.unwrap();
    if let Some(first) = first {
        expect_count(&received, 1).await;
        let second = running_room(&rooms, &store, &registry).await;
        let third = running_room(&rooms, &store, &registry).await;
        expect_count(&received, 3).await;
        rooms.mark_finished(&second.id).await.unwrap();
        redis::cmd("PEXPIRE")
            .arg(format!("dm:room:{}", third.id))
            .arg(10)
            .query_async::<i64>(&mut connection)
            .await
            .unwrap();
        expect_count(&received, 1).await;
        redis::cmd("ACL")
            .arg("SETUSER")
            .arg("default")
            .arg("-scan")
            .query_async::<String>(&mut connection)
            .await
            .unwrap();
        rooms.mark_finished(&first.id).await.unwrap();
        running_room(&rooms, &store, &registry).await;
        running_room(&rooms, &store, &registry).await;
        let until = Instant::now() + Duration::from_secs(13);
        while Instant::now() < until {
            assert!(
                latest(&received.lock().unwrap())
                    .values()
                    .all(|(_, n)| *n == 1),
                "failed sample must retain last success"
            );
            assert!(healthy(&one_url, "/v1/meta/rules").await);
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        let errors: String = redis::cmd("INFO")
            .arg("errorstats")
            .query_async(&mut connection)
            .await
            .unwrap();
        assert!(
            errors.contains("errorstat_NOPERM"),
            "sampling must actually encounter the denied SCAN"
        );
        redis::cmd("ACL")
            .arg("SETUSER")
            .arg("default")
            .arg("+scan")
            .query_async::<String>(&mut connection)
            .await
            .unwrap();
        expect_count(&received, 2).await;
        stop_node(&mut one).await;
        received.lock().unwrap().metrics.clear();
        (one, _) = spawn_node("node-a", &endpoint, &url, &path, 1).await;
        expect_count(&received, 2).await;
    } else {
        let room = running_room(&rooms, &store, &registry).await;
        bus.publish(&live_match::BusEvent::RoomChanged { room: room.clone() })
            .await
            .unwrap();
        expect_count(&received, 1).await;
        let subscribers: String = redis::cmd("CLIENT")
            .arg("LIST")
            .arg("TYPE")
            .arg("PUBSUB")
            .query_async(&mut connection)
            .await
            .unwrap();
        let old_ids: Vec<_> = subscribers
            .lines()
            .map(|line| line.split_whitespace().next().unwrap().to_owned())
            .collect();
        assert_eq!(old_ids.len(), 3);
        assert_eq!(
            redis::cmd("CLIENT")
                .arg("KILL")
                .arg("TYPE")
                .arg("PUBSUB")
                .query_async::<u64>(&mut connection)
                .await
                .unwrap(),
            3
        );
        rooms.mark_finished(&room.id).await.unwrap();
        expect_count(&received, 0).await;
        let restored: String = redis::cmd("CLIENT")
            .arg("LIST")
            .arg("TYPE")
            .arg("PUBSUB")
            .query_async(&mut connection)
            .await
            .unwrap();
        assert_eq!(
            restored.lines().count(),
            3,
            "all three subscriptions must recover"
        );
        assert!(
            restored
                .lines()
                .all(|line| !old_ids.contains(&line.split_whitespace().next().unwrap().to_owned()))
        );
        for _ in 0..3 {
            bus.publish(&live_match::BusEvent::RoomChanged { room: room.clone() })
                .await
                .unwrap();
        }
        tokio::time::sleep(Duration::from_secs(11)).await;
        expect_count(&received, 0).await;
    }
    stop_node(&mut one).await;
    stop_node(&mut two).await;
    let values = latest(&received.lock().unwrap());
    std::fs::write(path.join("result.json"), serde_json::to_vec_pretty(&json!({"startup":startup,"latest":values,"two_real_api_processes":true,"kind":"i64 non-monotonic cumulative Sum","unchanged_schema":true})).unwrap()).unwrap();
    server.abort();
    drop(owned);
}

#[cfg(unix)]
#[tokio::test]
#[ignore = "requires owned empty Redis, migrated DATABASE_URL, Meili and scratch capture directory"]
async fn startup_rooms_expiry_store_failure_and_restart_reconcile() {
    run_scenario(true).await;
}

#[cfg(unix)]
#[tokio::test]
#[ignore = "requires owned empty Redis, migrated DATABASE_URL, Meili and scratch capture directory"]
async fn missed_finish_and_delayed_events_cannot_drift() {
    run_scenario(false).await;
}
