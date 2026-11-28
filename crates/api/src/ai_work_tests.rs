use super::*;
use axum::{
    Extension, Router,
    extract::Path,
    http::Request as HttpRequest,
    routing::{get, post},
};
use redis::AsyncCommands;
use serde_json::{Value, json};
use std::sync::{
    Mutex,
    atomic::{AtomicUsize, Ordering},
    mpsc,
};
use tokio::sync::Notify;
use tower::ServiceExt;

fn config() -> config::AppConfig {
    let mut cfg = config::AppConfig::init();
    cfg.database_url = std::env::var("AI_WORK_TEST_DATABASE_URL").expect("isolated test database");
    assert!(
        cfg.database_url
            .rsplit('/')
            .next()
            .unwrap()
            .starts_with("ai_work_test_")
    );
    cfg.redis_url = std::env::var("AI_WORK_TEST_REDIS_URL").expect("isolated Redis");
    cfg.meili_url = std::env::var("AI_WORK_TEST_MEILI_URL").expect("isolated search");
    cfg.meili_master_key.clear();
    cfg.app_env = "development".into();
    cfg.jwt_secret = "public-test-only-ai-admission-key".into();
    cfg.smtp_url.clear();
    cfg.turnstile_site_key.clear();
    cfg.turnstile_secret_key.clear();
    cfg.trusted_proxy_ips.clear();
    cfg.ai_max_in_flight = 2;
    cfg.ai_max_per_instance = 1;
    cfg.erasure_journal_dir = crate::state::test_erasure_journal();
    cfg
}

async fn state() -> AppState {
    AppState::from_config(&config()).await.unwrap()
}
fn operation() -> String {
    format!(
        "{}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis(),
        uuid::Uuid::new_v4()
    )
}
async fn member(s: &AppState) -> (String, String) {
    let email = format!("{}@example.test", uuid::Uuid::new_v4());
    let user = s
        .uow
        .user_repo()
        .insert(&email, "test-only-no-login", "AI control")
        .await
        .unwrap();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let token =
        auth::issue_session(&s.jwt_keys, &user.id.to_string(), "AI control", now, 300).unwrap();
    (user.id.to_string(), token)
}
async fn game(s: &AppState, account: &str) -> String {
    let scenario = serde_json::from_value(
        json!({"phase":"Breeding","bot":{"seat":1,"difficulty":0},"players":[{},{}]}),
    )
    .unwrap();
    let mut record = live_match::scenario_record(&s.registry, &scenario).unwrap();
    record.origin.owner = Some(account.into());
    s.match_store.new_match(record).await.unwrap().0
}

struct Control {
    entered: Notify,
    calls: AtomicUsize,
    release: Mutex<mpsc::Receiver<()>>,
}
struct Release(mpsc::Sender<()>);
impl Drop for Release {
    fn drop(&mut self) {
        let _ = self.0.send(());
    }
}
fn control() -> (Arc<Control>, Release) {
    let (send, receive) = mpsc::channel();
    (
        Arc::new(Control {
            entered: Notify::new(),
            calls: AtomicUsize::new(0),
            release: Mutex::new(receive),
        }),
        Release(send),
    )
}
async fn controlled(
    State(s): State<AppState>,
    Extension(control): Extension<Arc<Control>>,
    fence: Option<Extension<WriteFence>>,
    Path(id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let s = guarded(s, fence);
    let (mut record, version) = s.match_store.load_match(&id).await?.unwrap();
    let record = cpu(&s, move || {
        control.calls.fetch_add(1, Ordering::SeqCst);
        control.entered.notify_one();
        control
            .release
            .lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(15))
            .unwrap();
        record.events_delivered += 1;
        record
    })
    .await?;
    let revision = s.match_store.store_match(&id, record, version).await?;
    Ok(Json(json!({"match_id":id,"revision":revision})))
}
fn controlled_router(s: AppState, control: Arc<Control>) -> Router {
    Router::new()
        .route("/v1/matches/{id}/action", post(controlled))
        .route("/v1/matches/{id}/concede", post(controlled))
        .route("/v1/ai/operations/{id}", get(status))
        .layer(Extension(control))
        .layer(axum::middleware::from_fn_with_state(s.clone(), boundary))
        .with_state(s)
}
async fn request(
    app: &Router,
    method: &str,
    path: &str,
    token: &str,
    id: Option<&str>,
    revision: u64,
    body: Value,
) -> (StatusCode, Value) {
    let mut request = HttpRequest::builder()
        .method(method)
        .uri(path)
        .header("authorization", format!("Bearer {token}"))
        .header("content-type", "application/json")
        .header("X-Match-Revision", revision.to_string());
    if let Some(id) = id {
        request = request.header("Idempotency-Key", id);
    }
    let response = app
        .clone()
        .oneshot(request.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 16 * 1024 * 1024)
        .await
        .unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}
async fn entered(c: &Control) {
    tokio::time::timeout(Duration::from_secs(5), c.entered.notified())
        .await
        .unwrap();
}

#[test]
fn malformed_and_noncanonical_operation_ids_are_rejected() {
    for id in [
        "",
        "123",
        "0001-123",
        "18446744073709551616-123",
        "1-not-a-uuid",
    ] {
        assert!(validate_id(id).is_err(), "{id}");
    }
    assert!(validate_id(&operation()).is_ok());
}

#[tokio::test]
#[ignore = "requires isolated AI_WORK_TEST_DATABASE_URL, AI_WORK_TEST_REDIS_URL and AI_WORK_TEST_MEILI_URL"]
async fn cancelled_request_finishes_once_and_keeps_account_match_and_local_slots() {
    let s = state().await;
    let replica = state().await;
    let (account, token) = member(&s).await;
    let id = game(&s, &account).await;
    let other = game(&s, &account).await;
    let (c, release) = control();
    let app = controlled_router(s.clone(), c.clone());
    let peer = controlled_router(replica, c.clone());
    let op = operation();
    let request_task = tokio::spawn({
        let app = app.clone();
        let id = id.clone();
        let token = token.clone();
        let op = op.clone();
        async move {
            request(
                &app,
                "POST",
                &format!("/v1/matches/{id}/action"),
                &token,
                Some(&op),
                1,
                json!({"action":"AdvancePhase"}),
            )
            .await
        }
    });
    entered(&c).await;
    request_task.abort();
    let _ = request_task.await;
    assert_eq!(
        s.ai_work.slots.available_permits(),
        0,
        "a departed browser must not free running CPU work"
    );
    let raw = s
        .ai_work
        .raw(&job_key(&account, &op))
        .await
        .unwrap()
        .unwrap();
    let mut foreign: Job = serde_json::from_str(&raw).unwrap();
    foreign.token = uuid::Uuid::new_v4().to_string();
    s.ai_work.abort(&foreign).await;
    assert!(
        s.ai_work.active(&id).await.unwrap().unwrap().active,
        "another token must not release the real owner"
    );
    let repeated = request(
        &peer,
        "POST",
        &format!("/v1/matches/{id}/action"),
        &token,
        Some(&op),
        1,
        json!({"action":"AdvancePhase"}),
    )
    .await;
    assert_eq!(repeated.0, StatusCode::ACCEPTED, "{:?}", repeated);
    assert_eq!(repeated.1["phase"], "running");
    assert_eq!(
        request(
            &peer,
            "POST",
            &format!("/v1/matches/{other}/action"),
            &token,
            Some(&operation()),
            1,
            json!({"action":"AdvancePhase"})
        )
        .await
        .0,
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(
        request(
            &peer,
            "POST",
            &format!("/v1/matches/{id}/concede"),
            &token,
            Some(&operation()),
            1,
            json!({"seat":0})
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        request(
            &peer,
            "POST",
            &format!("/v1/matches/{id}/action"),
            &token,
            Some(&op),
            1,
            json!({"action":"Pass"})
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    drop(release);
    tokio::time::timeout(Duration::from_secs(5), async {
        while s.ai_work.slots.available_permits() == 0 {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    let saved = s.match_store.load_match(&id).await.unwrap().unwrap();
    assert_eq!(saved.1, 2);
    assert_eq!(saved.0.events_delivered, 1);
    assert_eq!(
        s.match_store.load_match(&other).await.unwrap().unwrap().1,
        1
    );
    assert_eq!(c.calls.load(Ordering::SeqCst), 1);
    let done = request(
        &peer,
        "POST",
        &format!("/v1/matches/{id}/action"),
        &token,
        Some(&op),
        1,
        json!({"action":"AdvancePhase"}),
    )
    .await;
    assert_eq!(done.0, StatusCode::ACCEPTED);
    assert_eq!(done.1["phase"], "completed");
    assert_eq!(c.calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
#[ignore = "requires isolated AI_WORK_TEST_DATABASE_URL, AI_WORK_TEST_REDIS_URL and AI_WORK_TEST_MEILI_URL"]
async fn shared_ceiling_protects_other_accounts_and_real_http_reads() {
    let s = state().await;
    let peer = state().await;
    let third = state().await;
    let (a, at) = member(&s).await;
    let (b, bt) = member(&s).await;
    let (d, dt) = member(&s).await;
    let ai = game(&s, &a).await;
    let bi = game(&s, &b).await;
    let di = game(&s, &d).await;
    let (ca, ra) = control();
    let (cb, rb) = control();
    let (cc, _rc) = control();
    let appa = controlled_router(s.clone(), ca.clone());
    let appb = controlled_router(peer, cb.clone());
    let appc = controlled_router(third, cc.clone());
    let first = tokio::spawn({
        let app = appa.clone();
        async move {
            request(
                &app,
                "POST",
                &format!("/v1/matches/{ai}/action"),
                &at,
                Some(&operation()),
                1,
                json!({"action":"AdvancePhase"}),
            )
            .await
        }
    });
    entered(&ca).await;
    let second = tokio::spawn({
        let app = appb.clone();
        async move {
            request(
                &app,
                "POST",
                &format!("/v1/matches/{bi}/action"),
                &bt,
                Some(&operation()),
                1,
                json!({"action":"AdvancePhase"}),
            )
            .await
        }
    });
    entered(&cb).await;
    let before = s.match_store.load_match(&di).await.unwrap().unwrap();
    assert_eq!(
        request(
            &appc,
            "POST",
            &format!("/v1/matches/{di}/action"),
            &dt,
            Some(&operation()),
            1,
            json!({"action":"AdvancePhase"})
        )
        .await
        .0,
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(cc.calls.load(Ordering::SeqCst), 0);
    assert_eq!(
        serde_json::to_value(s.match_store.load_match(&di).await.unwrap().unwrap()).unwrap(),
        serde_json::to_value(before).unwrap()
    );
    let app = crate::router::router(s);
    let mut human = live_match::scenario_record(
        &state().await.registry,
        &serde_json::from_value(json!({"phase":"Breeding","players":[{},{}]})).unwrap(),
    )
    .unwrap();
    human.origin.playground = true;
    let human_store = state().await.match_store;
    let (human_id, _) = human_store.new_match(human).await.unwrap();
    let response = tokio::time::timeout(
        Duration::from_secs(2),
        request(
            &app,
            "POST",
            &format!("/v1/matches/{human_id}/action"),
            &dt,
            None,
            1,
            json!({"action":"AdvancePhase"}),
        ),
    )
    .await
    .unwrap();
    assert_eq!(response.0, StatusCode::OK, "{:?}", response);
    drop(ra);
    drop(rb);
    assert_eq!(first.await.unwrap().0, StatusCode::OK);
    assert_eq!(second.await.unwrap().0, StatusCode::OK);
}

#[tokio::test]
#[ignore = "requires isolated AI_WORK_TEST_DATABASE_URL, AI_WORK_TEST_REDIS_URL and AI_WORK_TEST_MEILI_URL"]
async fn resolving_an_unseen_operation_prevents_its_late_execution_and_stale_inputs_fail() {
    let s = state().await;
    let (a, token) = member(&s).await;
    let id = game(&s, &a).await;
    let (c, _release) = control();
    let app = controlled_router(s.clone(), c.clone());
    let op = operation();
    let result = request(
        &app,
        "GET",
        &format!("/v1/ai/operations/{op}"),
        &token,
        None,
        1,
        Value::Null,
    )
    .await;
    assert_eq!(result.1["phase"], "rejected");
    assert_eq!(
        request(
            &app,
            "POST",
            &format!("/v1/matches/{id}/action"),
            &token,
            Some(&op),
            1,
            json!({"action":"AdvancePhase"})
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        request(
            &app,
            "POST",
            &format!("/v1/matches/{id}/action"),
            &token,
            Some(&operation()),
            0,
            json!({"action":"AdvancePhase"})
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        request(
            &app,
            "POST",
            &format!("/v1/matches/{id}/action"),
            &token,
            None,
            1,
            json!({"action":"AdvancePhase"})
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    let old = format!("1-{}", uuid::Uuid::new_v4());
    assert_eq!(
        request(
            &app,
            "POST",
            &format!("/v1/matches/{id}/action"),
            &token,
            Some(&old),
            1,
            json!({"action":"AdvancePhase"})
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    assert_eq!(c.calls.load(Ordering::SeqCst), 0);
    assert_eq!(s.match_store.load_match(&id).await.unwrap().unwrap().1, 1);
}

#[tokio::test]
#[ignore = "requires isolated AI_WORK_TEST_DATABASE_URL, AI_WORK_TEST_REDIS_URL and AI_WORK_TEST_MEILI_URL"]
async fn a_lost_publication_fence_cannot_write_a_candidate_or_free_a_running_local_slot() {
    let s = state().await;
    let (a, token) = member(&s).await;
    let id = game(&s, &a).await;
    let (c, release) = control();
    let app = controlled_router(s.clone(), c.clone());
    let op = operation();
    let jobkey = job_key(&a, &op);
    let task = tokio::spawn({
        let app = app.clone();
        let id = id.clone();
        async move {
            request(
                &app,
                "POST",
                &format!("/v1/matches/{id}/action"),
                &token,
                Some(&op),
                1,
                json!({"action":"AdvancePhase"}),
            )
            .await
        }
    });
    entered(&c).await;
    let raw = s.ai_work.raw(&jobkey).await.unwrap().unwrap();
    let job: Job = serde_json::from_str(&raw).unwrap();
    let mut conn = redis::Client::open(config().redis_url)
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap();
    let _: usize = conn.del(lease_key(&job.token)).await.unwrap();
    assert_eq!(s.ai_work.slots.available_permits(), 0);
    drop(release);
    assert_eq!(task.await.unwrap().0, StatusCode::CONFLICT);
    assert_eq!(s.match_store.load_match(&id).await.unwrap().unwrap().1, 1);
    let raw = s.ai_work.raw(&jobkey).await.unwrap().unwrap();
    assert_eq!(s.ai_work.view(&raw).await.unwrap().phase, "uncertain");
    assert_eq!(s.ai_work.slots.available_permits(), 1);
}

#[tokio::test]
#[ignore = "requires isolated AI_WORK_TEST_DATABASE_URL, AI_WORK_TEST_REDIS_URL and AI_WORK_TEST_MEILI_URL"]
async fn real_bot_creation_answers_actions_and_get_healing_keep_one_authoritative_revision() {
    let s = state().await;
    let (account, token) = member(&s).await;
    s.uow
        .user_repo()
        .set_email_verified(uuid::Uuid::parse_str(&account).unwrap())
        .await
        .unwrap();
    let app = crate::router::router(s.clone());
    let code = crate::router::access_tests::deck_code();
    let body = json!({"deck_a":code,"deck_b":code,"first":0,"seed":42,"bot":{"seat":1,"difficulty":"easy"}});
    let op = operation();
    let created = request(
        &app,
        "POST",
        "/v1/matches",
        &token,
        Some(&op),
        0,
        body.clone(),
    )
    .await;
    assert_eq!(created.0, StatusCode::CREATED, "{:?}", created);
    assert_eq!(created.1["revision"], 1);
    let id = created.1["match_id"].as_str().unwrap().to_string();
    let repeated = request(&app, "POST", "/v1/matches", &token, Some(&op), 0, body).await;
    assert_eq!(repeated.0, StatusCode::ACCEPTED);
    assert_eq!(repeated.1["match_id"], id);
    let (record, version) = s.match_store.load_match(&id).await.unwrap().unwrap();
    assert_eq!(version, 1);
    let (_, projection) = live_match::run_step(
        &s.registry,
        live_match::EngineInput::step(record.cont.clone(), live_match::StepOp::Read),
    )
    .unwrap();
    let decision = projection.output.decision.as_ref().unwrap();
    let brain = match_ai::make_brain(match_ai::Difficulty::Easy, 0);
    let choice = brain
        .decide_with_cont(
            match_ai::BotInput::Answer {
                view: &projection.views[0].view,
                decision,
            },
            Some(&record.cont),
            &s.registry,
            &mut match_ai::SplitMix64::seeded(1),
        )
        .unwrap();
    let match_ai::BotChoice::Answer(answer) = choice else {
        panic!("expected a mulligan answer")
    };
    let answered = request(
        &app,
        "POST",
        &format!("/v1/matches/{id}/answer"),
        &token,
        Some(&operation()),
        version,
        json!({"answer":answer}),
    )
    .await;
    assert_eq!(answered.0, StatusCode::OK, "{:?}", answered);
    let mut revision = answered.1["revision"].as_u64().unwrap();
    for action in [engine_core::Action::AdvancePhase, engine_core::Action::Pass] {
        let op = operation();
        let response = request(
            &app,
            "POST",
            &format!("/v1/matches/{id}/action"),
            &token,
            Some(&op),
            revision,
            json!({"action":action}),
        )
        .await;
        assert_eq!(response.0, StatusCode::OK, "{:?}", response);
        let saved = s.match_store.load_match(&id).await.unwrap().unwrap();
        assert_eq!(response.1["revision"], saved.1);
        let again = request(
            &app,
            "POST",
            &format!("/v1/matches/{id}/action"),
            &token,
            Some(&op),
            revision,
            json!({"action":action}),
        )
        .await;
        assert_eq!(again.0, StatusCode::ACCEPTED);
        assert_eq!(
            s.match_store.load_match(&id).await.unwrap().unwrap().1,
            saved.1
        );
        revision = saved.1;
    }
    // A saved opening stranded on the BOT's pending choice must be healed and actually saved.
    let (mut stranded, ver) = s.match_store.load_match(&id).await.unwrap().unwrap();
    let fresh_code = crate::router::access_tests::deck_code();
    let fresh=request(&app,"POST","/v1/matches",&token,Some(&operation()),0,json!({"deck_a":fresh_code,"deck_b":fresh_code,"first":0,"seed":43,"bot":{"seat":1,"difficulty":"easy"}})).await;
    assert_eq!(fresh.0, StatusCode::CREATED);
    let fresh_id = fresh.1["match_id"].as_str().unwrap();
    let (mut initial, initial_ver) = s.match_store.load_match(fresh_id).await.unwrap().unwrap();
    initial.origin.bot = Some(live_match::BotSeat {
        seat: 0,
        difficulty: 0,
    });
    let before = s
        .match_store
        .store_match(fresh_id, initial, initial_ver)
        .await
        .unwrap();
    let healed = request(
        &app,
        "GET",
        &format!("/v1/matches/{fresh_id}"),
        &token,
        None,
        0,
        Value::Null,
    )
    .await;
    assert_eq!(healed.0, StatusCode::OK, "{:?}", healed);
    assert_eq!(healed.1["revision"], before + 1);
    assert_eq!(
        s.match_store.load_match(fresh_id).await.unwrap().unwrap().1,
        before + 1
    );
    assert_eq!(healed.1["view"]["viewer"], 1);
    // An absent publication fence cannot publish a candidate.
    stranded.events_delivered += 1;
    let fence = WriteFence {
        key: "diginexus:{ai}:absent-fence".into(),
        token: "absent".into(),
        match_id: id.clone(),
    };
    assert!(
        s.match_store
            .store_match_guarded(&id, stranded, ver, &fence)
            .await
            .is_err()
    );
}

#[tokio::test]
#[ignore = "requires isolated AI_WORK_TEST_DATABASE_URL, AI_WORK_TEST_REDIS_URL and AI_WORK_TEST_MEILI_URL"]
async fn expired_lease_keeps_global_cpu_capacity_until_work_really_finishes() {
    let mut s = state().await;
    let mut peer = state().await;
    s.ai_work = Arc::new(AiWork::connect(&config().redis_url, 1, 1).await.unwrap());
    peer.ai_work = Arc::new(AiWork::connect(&config().redis_url, 1, 1).await.unwrap());
    let (a, at) = member(&s).await;
    let (b, bt) = member(&s).await;
    let ai = game(&s, &a).await;
    let bi = game(&s, &b).await;
    let (c, release) = control();
    let (other, _other_release) = control();
    let app = controlled_router(s.clone(), c.clone());
    let peer_app = controlled_router(peer.clone(), other.clone());
    let op = operation();
    let key = job_key(&a, &op);
    let task = tokio::spawn({
        let id = ai.clone();
        async move {
            request(
                &app,
                "POST",
                &format!("/v1/matches/{id}/action"),
                &at,
                Some(&op),
                1,
                json!({"action":"AdvancePhase"}),
            )
            .await
        }
    });
    entered(&c).await;
    let raw = s.ai_work.raw(&key).await.unwrap().unwrap();
    let job: Job = serde_json::from_str(&raw).unwrap();
    let mut conn = redis::Client::open(config().redis_url)
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap();
    let _: usize = conn.del(lease_key(&job.token)).await.unwrap();
    let _: usize = conn
        .zadd(format!("{PREFIX}active"), &job.token, 0)
        .await
        .unwrap();
    assert_eq!(
        request(
            &peer_app,
            "POST",
            &format!("/v1/matches/{bi}/action"),
            &bt,
            Some(&operation()),
            1,
            json!({"action":"AdvancePhase"})
        )
        .await
        .0,
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(other.calls.load(Ordering::SeqCst), 0);
    drop(release);
    assert_eq!(task.await.unwrap().0, StatusCode::CONFLICT);
    let raw = s.ai_work.raw(&key).await.unwrap().unwrap();
    assert!(!s.ai_work.view(&raw).await.unwrap().active);
    assert_eq!(s.ai_work.slots.available_permits(), 1);
}

#[tokio::test]
#[ignore = "requires isolated AI_WORK_TEST_DATABASE_URL, AI_WORK_TEST_REDIS_URL and AI_WORK_TEST_MEILI_URL"]
async fn hotseat_receipts_survive_commit_reply_loss_and_other_games_can_concede_during_ai() {
    let s = state().await;
    let (account, token) = member(&s).await;
    s.uow
        .user_repo()
        .set_email_verified(uuid::Uuid::parse_str(&account).unwrap())
        .await
        .unwrap();
    let app = crate::router::router(s.clone());
    let code = crate::router::access_tests::deck_code();
    let op = operation();
    let created = request(
        &app,
        "POST",
        "/v1/matches",
        &token,
        Some(&op),
        0,
        json!({"deck_a":code,"deck_b":code,"seed":7}),
    )
    .await;
    assert_eq!(created.0, StatusCode::CREATED, "{:?}", created);
    // The first reply may be lost: a receipt still identifies the one created match.
    let receipt = request(
        &app,
        "GET",
        &format!("/v1/ai/operations/{op}"),
        &token,
        None,
        0,
        Value::Null,
    )
    .await;
    assert_eq!(receipt.1["phase"], "completed");
    assert_eq!(receipt.1["match_id"], created.1["match_id"]);
    assert_eq!(receipt.1["creation"], true);
    let id = game(&s, &account).await;
    let other = game(&s, &account).await;
    let (c, release) = control();
    let controlled = controlled_router(s.clone(), c.clone());
    let task = tokio::spawn({
        let token = token.clone();
        async move {
            request(
                &controlled,
                "POST",
                &format!("/v1/matches/{id}/action"),
                &token,
                Some(&operation()),
                1,
                json!({"action":"AdvancePhase"}),
            )
            .await
        }
    });
    entered(&c).await;
    let concession = request(
        &app,
        "POST",
        &format!("/v1/matches/{other}/concede"),
        &token,
        Some(&operation()),
        1,
        json!({"seat":0}),
    )
    .await;
    assert_eq!(concession.0, StatusCode::OK, "{:?}", concession);
    assert_eq!(concession.1["winner"], 1);
    drop(release);
    assert_eq!(task.await.unwrap().0, StatusCode::OK);
}

#[tokio::test]
#[ignore = "requires isolated AI_WORK_TEST_DATABASE_URL, AI_WORK_TEST_REDIS_URL and AI_WORK_TEST_MEILI_URL"]
async fn another_operation_id_is_refused_and_account_erasure_wins_over_pending_publication() {
    let s = state().await;
    let replica = state().await;
    let (account, token) = member(&s).await;
    let id = game(&s, &account).await;
    let (c, release) = control();
    let app = controlled_router(s.clone(), c.clone());
    let peer = controlled_router(replica, c.clone());
    let task = tokio::spawn({
        let app = app.clone();
        let token = token.clone();
        let id = id.clone();
        async move {
            request(
                &app,
                "POST",
                &format!("/v1/matches/{id}/action"),
                &token,
                Some(&operation()),
                1,
                json!({"action":"AdvancePhase"}),
            )
            .await
        }
    });
    entered(&c).await;
    let refused = request(
        &peer,
        "POST",
        &format!("/v1/matches/{id}/action"),
        &token,
        Some(&operation()),
        1,
        json!({"action":"Pass"}),
    )
    .await;
    assert_eq!(refused.0, StatusCode::CONFLICT, "{:?}", refused);
    assert_eq!(refused.1["error"], "ai_operation_running");
    s.match_store.erase_owner(&account).await.unwrap();
    drop(release);
    assert_eq!(task.await.unwrap().0, StatusCode::CONFLICT);
    assert!(s.match_store.load_match(&id).await.unwrap().is_none());
    assert_eq!(s.ai_work.slots.available_permits(), 1);
}

#[tokio::test]
#[ignore = "requires isolated AI_WORK_TEST_DATABASE_URL, AI_WORK_TEST_REDIS_URL and AI_WORK_TEST_MEILI_URL"]
async fn cancelled_non_ai_cpu_work_keeps_its_bound_until_closures_exit() {
    let s = state().await;
    let slots = s.ai_work.engine_slots.clone();
    let mut releases = Vec::new();
    for _ in 0..4 {
        let (send, receive) = mpsc::channel::<()>();
        releases.push(send);
        let started = Arc::new(Notify::new());
        let entered = started.clone();
        let state = s.clone();
        let task = tokio::spawn(async move {
            cpu(&state, move || {
                entered.notify_one();
                let _ = receive.recv_timeout(Duration::from_secs(10));
            })
            .await
        });
        tokio::time::timeout(Duration::from_secs(2), started.notified())
            .await
            .unwrap();
        task.abort();
        let _ = task.await;
    }
    assert_eq!(slots.available_permits(), 0);
    assert_eq!(cpu(&s, || ()).await.unwrap_err().1, "resource_busy");
    drop(releases);
    tokio::time::timeout(Duration::from_secs(2), async {
        while slots.available_permits() != 4 {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
}

struct DelayedRedis {
    url: String,
    held: Arc<Notify>,
    release: Option<oneshot::Sender<()>>,
    task: tokio::task::JoinHandle<()>,
}
impl Drop for DelayedRedis {
    fn drop(&mut self) {
        self.task.abort();
    }
}
async fn delayed_acquisition() -> DelayedRedis {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let cfg = config();
    let mut conn = redis::Client::open(cfg.redis_url.clone())
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap();
    let _: String = redis::cmd("SCRIPT")
        .arg("LOAD")
        .arg(ACQUIRE)
        .query_async(&mut conn)
        .await
        .unwrap();
    let target = reqwest::Url::parse(&cfg.redis_url).unwrap();
    let target = format!(
        "{}:{}",
        target.host_str().unwrap(),
        target.port().unwrap_or(6379)
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("redis://{}/0", listener.local_addr().unwrap());
    let held = Arc::new(Notify::new());
    let notice = held.clone();
    let (release, receive) = oneshot::channel();
    let task = tokio::spawn(async move {
        let (client, _) = listener.accept().await.unwrap();
        let backend = tokio::net::TcpStream::connect(target).await.unwrap();
        let (mut cr, mut cw) = client.into_split();
        let (mut br, mut bw) = backend.into_split();
        let watch = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let watch_read = watch.clone();
        let upload = async move {
            let mut bytes = [0; 32768];
            let mut recent = Vec::new();
            let mut matched = false;
            loop {
                let size = cr.read(&mut bytes).await.unwrap();
                if size == 0 {
                    break;
                }
                recent.extend_from_slice(&bytes[..size]);
                if !matched
                    && recent
                        .windows(b"diginexus:{ai}:active".len())
                        .any(|w| w == b"diginexus:{ai}:active")
                {
                    matched = true;
                    watch.store(true, Ordering::SeqCst);
                }
                if recent.len() > 64 {
                    recent.drain(..recent.len() - 64);
                }
                bw.write_all(&bytes[..size]).await.unwrap();
            }
        };
        let download = async move {
            let mut bytes = [0; 32768];
            let mut gate = Some(receive);
            loop {
                let size = br.read(&mut bytes).await.unwrap();
                if size == 0 {
                    break;
                }
                if watch_read.load(Ordering::SeqCst)
                    && let Some(wait) = gate.take()
                {
                    notice.notify_one();
                    let _ = wait.await;
                }
                cw.write_all(&bytes[..size]).await.unwrap();
            }
        };
        tokio::join!(upload, download);
    });
    DelayedRedis {
        url,
        held,
        release: Some(release),
        task,
    }
}

#[tokio::test]
#[ignore = "requires isolated AI_WORK_TEST_DATABASE_URL, AI_WORK_TEST_REDIS_URL and AI_WORK_TEST_MEILI_URL"]
async fn cancellation_before_admission_ack_retains_completion_or_cleans_uncertain_reservations() {
    for (timeout, receipt_expired) in [(false, false), (true, false), (true, true)] {
        let mut proxy = delayed_acquisition().await;
        let mut s = state().await;
        s.ai_work = Arc::new(AiWork::connect(&proxy.url, 2, 1).await.unwrap());
        let (account, token) = member(&s).await;
        let id = game(&s, &account).await;
        let op = operation();
        let key = job_key(&account, &op);
        let (c, release) = control();
        let app = controlled_router(s.clone(), c.clone());
        let request = tokio::spawn({
            let id = id.clone();
            async move {
                request(
                    &app,
                    "POST",
                    &format!("/v1/matches/{id}/action"),
                    &token,
                    Some(&op),
                    1,
                    json!({"action":"AdvancePhase"}),
                )
                .await
            }
        });
        tokio::time::timeout(Duration::from_secs(3), proxy.held.notified())
            .await
            .unwrap();
        // Redis has accepted the operation, but its acknowledgement has not reached the API.
        request.abort();
        let _ = request.await;
        assert_eq!(s.ai_work.slots.available_permits(), 0);
        if receipt_expired {
            let mut connection = redis::Client::open(config().redis_url)
                .unwrap()
                .get_multiplexed_async_connection()
                .await
                .unwrap();
            let _: usize = connection.del(&key).await.unwrap();
        }
        if timeout {
            tokio::time::sleep(Duration::from_millis(1100)).await;
            assert_eq!(s.ai_work.slots.available_permits(), 0);
        }
        let _ = proxy.release.take().unwrap().send(());
        if !timeout {
            entered(&c).await;
        }
        drop(release);
        tokio::time::timeout(Duration::from_secs(5), async {
            while s.ai_work.slots.available_permits() != 1 {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
        assert_eq!(c.calls.load(Ordering::SeqCst), usize::from(!timeout));
        assert_eq!(
            s.match_store.load_match(&id).await.unwrap().unwrap().1,
            if timeout { 1 } else { 2 }
        );
        let mut conn = redis::Client::open(config().redis_url)
            .unwrap()
            .get_multiplexed_async_connection()
            .await
            .unwrap();
        assert!(!conn.exists::<_, bool>(account_key(&account)).await.unwrap());
        assert!(!conn.exists::<_, bool>(resource_key(&id)).await.unwrap());
        if timeout {
            assert!(s.ai_work.raw(&key).await.unwrap().is_none());
        }
    }
}

fn expert_player_response(
    registry: &engine_core::Registry,
    account: &str,
) -> (MatchRecord, live_match::StepOp, usize) {
    let raw: Value = serde_json::from_str(include_str!(
        "../../match-ai/fixtures/reported-expert-game.json"
    ))
    .unwrap();
    let deck = |name: &str| engine_core::Deck {
        main: serde_json::from_value(raw[name]["main"].clone()).unwrap(),
        eggs: serde_json::from_value(raw[name]["eggs"].clone()).unwrap(),
    };
    let first = raw["first"].as_u64().unwrap() as usize;
    let seed = raw["seed"].as_u64().unwrap();
    let (cont, _) = live_match::run_step(
        registry,
        live_match::EngineInput::Begin {
            d0: deck("deck_a"),
            d1: deck("deck_b"),
            first,
            seed,
        },
    )
    .unwrap();
    let mut record = MatchRecord {
        cont,
        log: Vec::new(),
        next_seq: 0,
        inputs: Vec::new(),
        origin: live_match::MatchOrigin {
            deck_a: String::new(),
            deck_b: String::new(),
            first,
            seed,
            bot: Some(live_match::BotSeat {
                seat: 1,
                difficulty: 3,
            }),
            manual_breeding_skip: true,
            playground: true,
            owner: Some(account.into()),
        },
        events_delivered: 0,
        replay_id: None,
        recording: None,
        board_seq: 0,
    };
    let mut chosen = None;
    for (index, input) in raw["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .take(90)
        .enumerate()
    {
        let (_, before) = live_match::run_step(
            registry,
            live_match::EngineInput::step(record.cont.clone(), live_match::StepOp::Read),
        )
        .unwrap();
        let actor = before
            .output
            .decision
            .as_ref()
            .map_or(before.output.to_act, |d| d.chooser);
        let op = if let Some(action) = input.get("Act") {
            live_match::StepOp::Act(serde_json::from_value(action.clone()).unwrap())
        } else {
            live_match::StepOp::Resume(serde_json::from_value(input["Resume"].clone()).unwrap())
        };
        let (next, after) =
            live_match::advance_record(registry, record.clone(), op.clone()).unwrap();
        let next_actor = after
            .output
            .decision
            .as_ref()
            .map_or(after.output.to_act, |d| d.chooser);
        let battle: usize = after.views[0]
            .view
            .players
            .iter()
            .map(|p| p.battle.len())
            .sum();
        if actor == 0 && next_actor == 1 && battle >= 5 {
            chosen = Some((record.clone(), op, index));
        }
        record = next;
    }
    chosen.expect("the formal corpus must contain a human input followed by a complex BOT response")
}

fn http_client() -> reqwest::Client {
    let tls = rustls::ClientConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .unwrap()
    .with_root_certificates(rustls::RootCertStore::from_iter(
        webpki_roots::TLS_SERVER_ROOTS.iter().cloned(),
    ))
    .with_no_client_auth();
    reqwest::Client::builder()
        .tls_backend_preconfigured(tls)
        .build()
        .unwrap()
}

#[tokio::test(flavor = "current_thread")]
#[ignore = "quiet debug CPU-isolation acceptance; requires isolated AI_WORK_TEST_DATABASE_URL, AI_WORK_TEST_REDIS_URL and AI_WORK_TEST_MEILI_URL"]
async fn real_expert_http_does_not_block_human_websocket_or_independent_http_progress() {
    let s = state().await;
    let (owner, token) = member(&s).await;
    let (p0, t0) = member(&s).await;
    let (p1, t1) = member(&s).await;
    for account in [&owner, &p0, &p1] {
        s.uow
            .user_repo()
            .set_email_verified(uuid::Uuid::parse_str(account).unwrap())
            .await
            .unwrap();
    }
    let room = s
        .live
        .create_room(&p0, "Host", "Mixed control", None)
        .await
        .unwrap();
    s.live
        .join_room(&p1, "Guest", &room.id, None)
        .await
        .unwrap();
    for player in [&p0, &p1] {
        s.live
            .pick_deck(
                player,
                &room.id,
                Some(crate::router::access_tests::deck_code()),
            )
            .await
            .unwrap();
        s.live.set_ready(player, &room.id, true).await.unwrap();
    }
    let game = s.live.rehydrate(&p0).await.unwrap().unwrap().game.unwrap();
    let seat = game.proj.output.decision.as_ref().unwrap().chooser;
    let (record, op, position) = expert_player_response(&s.registry, &owner);
    let (id, _) = s.match_store.new_match(record).await.unwrap();
    let (url, server) = crate::abuse_tests::serve(s.clone()).await;
    let base = url
        .replace("ws://", "http://")
        .trim_end_matches("/v1/ws")
        .to_string();
    let (mut socket, sync_token) =
        crate::abuse_tests::hello(&url, if seat == 0 { &t0 } else { &t1 }).await;
    let (route, body) = match op {
        live_match::StepOp::Act(action) => ("action", json!({"action":action})),
        live_match::StepOp::Resume(answer) => ("answer", json!({"answer":answer})),
        _ => panic!("expected a player input"),
    };
    let started = std::time::Instant::now();
    let expert = tokio::spawn({
        let base = base.clone();
        async move {
            let response = http_client()
                .post(format!("{base}/v1/matches/{id}/{route}"))
                .bearer_auth(token)
                .header("Idempotency-Key", operation())
                .header("X-Match-Revision", "1")
                .header("content-type", "application/json")
                .body(body.to_string())
                .send()
                .await
                .unwrap();
            (
                response.status(),
                serde_json::from_str::<Value>(&response.text().await.unwrap()).unwrap(),
            )
        }
    });
    tokio::time::timeout(Duration::from_secs(2), async {
        while s.ai_work.slots.available_permits() != 0 {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    })
    .await
    .unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "production Expert work blocked the single async worker for {:?}",
        started.elapsed()
    );
    assert!(
        !expert.is_finished(),
        "the control must exercise progress while real Expert work is still in flight"
    );
    let progress_start = std::time::Instant::now();
    crate::abuse_tests::send(
        &mut socket,
        json!({"type":"Answer","room_id":room.id,"sync_token":sync_token,"answer":{"Bool":false}}),
    )
    .await;
    let update = crate::abuse_tests::receive(&mut socket, "State").await;
    let read = http_client()
        .get(format!("{base}/v1/meta/rules"))
        .send()
        .await
        .unwrap();
    assert!(read.status().is_success());
    let saved = s
        .match_store
        .load_match(&game.match_id)
        .await
        .unwrap()
        .unwrap();
    assert!(
        saved.1 > 1,
        "the human WebSocket answer must commit authoritative progress"
    );
    assert_eq!(update["state"]["view"]["viewer"], seat);
    assert!(
        progress_start.elapsed() < Duration::from_secs(1),
        "human/HTTP progress took {:?}",
        progress_start.elapsed()
    );
    assert!(
        !expert.is_finished(),
        "AI must still be running when independent traffic completes"
    );
    let human_read_elapsed = progress_start.elapsed();
    let result = expert.await.unwrap();
    assert_eq!(result.0, StatusCode::OK, "{:?}", result);
    println!(
        "mixed_expert_case={position} human_read_ms={:.3} ai_total_ms={:.3}",
        human_read_elapsed.as_secs_f64() * 1000.,
        started.elapsed().as_secs_f64() * 1000.
    );
    socket.close(None).await.unwrap();
    server.abort();
}

#[tokio::test]
#[ignore = "requires isolated AI_WORK_TEST_DATABASE_URL, AI_WORK_TEST_REDIS_URL and AI_WORK_TEST_MEILI_URL with ACL administration"]
async fn partially_failed_acquisition_cleans_its_acknowledged_seed_and_reservations() {
    let mut s = state().await;
    let (account, token) = member(&s).await;
    let id = game(&s, &account).await;
    let mut conn = redis::Client::open(config().redis_url.clone())
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap();
    let user = format!("ai-control-{}", uuid::Uuid::new_v4());
    let _: () = redis::cmd("ACL")
        .arg("SETUSER")
        .arg(&user)
        .arg("on")
        .arg(">test-only-password")
        .arg("~diginexus:*")
        .arg("+@all")
        .arg("-zadd")
        .query_async(&mut conn)
        .await
        .unwrap();
    let mut url = reqwest::Url::parse(&config().redis_url).unwrap();
    url.set_username(&user).unwrap();
    url.set_password(Some("test-only-password")).unwrap();
    s.ai_work = Arc::new(AiWork::connect(url.as_str(), 2, 1).await.unwrap());
    let (c, _release) = control();
    let app = controlled_router(s.clone(), c.clone());
    let op = operation();
    let result = request(
        &app,
        "POST",
        &format!("/v1/matches/{id}/action"),
        &token,
        Some(&op),
        1,
        json!({"action":"AdvancePhase"}),
    )
    .await;
    assert_eq!(result.0, StatusCode::SERVICE_UNAVAILABLE, "{:?}", result);
    assert_eq!(c.calls.load(Ordering::SeqCst), 0);
    assert_eq!(s.ai_work.slots.available_permits(), 1);
    assert!(!conn.exists::<_, bool>(account_key(&account)).await.unwrap());
    assert!(!conn.exists::<_, bool>(resource_key(&id)).await.unwrap());
    assert!(
        !conn
            .exists::<_, bool>(job_key(&account, &op))
            .await
            .unwrap()
    );
    assert_eq!(s.match_store.load_match(&id).await.unwrap().unwrap().1, 1);
    let _: usize = redis::cmd("ACL")
        .arg("DELUSER")
        .arg(&user)
        .query_async(&mut conn)
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "requires isolated AI_WORK_TEST_DATABASE_URL, AI_WORK_TEST_REDIS_URL and AI_WORK_TEST_MEILI_URL"]
async fn one_accounts_invalid_inputs_cannot_fill_the_shared_receipt_history() {
    let s = state().await;
    let (a, at) = member(&s).await;
    let (b, bt) = member(&s).await;
    let ai = game(&s, &a).await;
    let bi = game(&s, &b).await;
    let app = Router::new()
        .route(
            "/v1/matches/{id}/action",
            post(|| async {
                (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(json!({"error":"invalid fixture input"})),
                )
            }),
        )
        .layer(axum::middleware::from_fn_with_state(s.clone(), boundary))
        .with_state(s.clone());
    for _ in 0..512 {
        assert_eq!(
            request(
                &app,
                "POST",
                &format!("/v1/matches/{ai}/action"),
                &at,
                Some(&operation()),
                1,
                json!({"action":"invalid"})
            )
            .await
            .0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }
    assert_eq!(
        request(
            &app,
            "POST",
            &format!("/v1/matches/{ai}/action"),
            &at,
            Some(&operation()),
            1,
            json!({"action":"invalid"})
        )
        .await
        .0,
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(
        request(
            &app,
            "POST",
            &format!("/v1/matches/{bi}/action"),
            &bt,
            Some(&operation()),
            1,
            json!({"action":"invalid"})
        )
        .await
        .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(s.match_store.load_match(&ai).await.unwrap().unwrap().1, 1);
    assert_eq!(s.match_store.load_match(&bi).await.unwrap().unwrap().1, 1);
}

struct ChangedBetweenReads {
    inner: Arc<dyn MatchStore>,
    next: Mutex<Option<MatchRecord>>,
}
#[async_trait::async_trait]
impl MatchStore for ChangedBetweenReads {
    async fn new_match(&self, record: MatchRecord) -> Result<(String, Version), StoreError> {
        self.inner.new_match(record).await
    }
    async fn load_match(&self, id: &str) -> Result<Option<(MatchRecord, Version)>, StoreError> {
        let loaded = self.inner.load_match(id).await?;
        let next = { self.next.lock().unwrap().take() };
        if let Some(next) = next {
            self.inner
                .store_match(id, next, loaded.as_ref().unwrap().1)
                .await?;
        }
        Ok(loaded)
    }
    async fn store_match(
        &self,
        id: &str,
        record: MatchRecord,
        version: Version,
    ) -> Result<Version, StoreError> {
        self.inner.store_match(id, record, version).await
    }
}

#[tokio::test]
#[ignore = "requires isolated AI_WORK_TEST_DATABASE_URL, AI_WORK_TEST_REDIS_URL and AI_WORK_TEST_MEILI_URL"]
async fn a_get_snapshot_race_cannot_drive_a_new_bot_decision_without_admission() {
    let mut s = state().await;
    let (account, token) = member(&s).await;
    s.uow
        .user_repo()
        .set_email_verified(uuid::Uuid::parse_str(&account).unwrap())
        .await
        .unwrap();
    let code = crate::router::access_tests::deck_code();
    let created = request(
        &crate::router::router(s.clone()),
        "POST",
        "/v1/matches",
        &token,
        Some(&operation()),
        0,
        json!({"deck_a":code,"deck_b":code,"seed":44,"bot":{"seat":1,"difficulty":"easy"}}),
    )
    .await;
    assert_eq!(created.0, StatusCode::CREATED, "{:?}", created);
    let id = created.1["match_id"].as_str().unwrap().to_string();
    let (record, _) = s.match_store.load_match(&id).await.unwrap().unwrap();
    let (_, projection) = live_match::run_step(
        &s.registry,
        live_match::EngineInput::step(record.cont.clone(), live_match::StepOp::Read),
    )
    .unwrap();
    let decision = projection.output.decision.as_ref().unwrap();
    assert_eq!(decision.chooser, 0);
    let choice = match_ai::make_brain(match_ai::Difficulty::Easy, 0)
        .decide_with_cont(
            match_ai::BotInput::Answer {
                view: &projection.views[0].view,
                decision,
            },
            Some(&record.cont),
            &s.registry,
            &mut match_ai::SplitMix64::seeded(1),
        )
        .unwrap();
    let match_ai::BotChoice::Answer(answer) = choice else {
        panic!("expected an opening answer")
    };
    let (next, after) =
        live_match::advance_record(&s.registry, record, live_match::StepOp::Resume(answer))
            .unwrap();
    assert_eq!(after.output.decision.as_ref().unwrap().chooser, 1);
    let original = s.match_store.clone();
    s.match_store = Arc::new(ChangedBetweenReads {
        inner: original.clone(),
        next: Mutex::new(Some(next)),
    });
    let result = request(
        &crate::router::router(s.clone()),
        "GET",
        &format!("/v1/matches/{id}"),
        &token,
        None,
        0,
        Value::Null,
    )
    .await;
    assert_eq!(
        result.0,
        StatusCode::SERVICE_UNAVAILABLE,
        "a new BOT decision must go through admission: {:?}",
        result
    );
    assert_eq!(
        original.load_match(&id).await.unwrap().unwrap().1,
        2,
        "the read must not silently heal and save a third revision"
    );
    assert_eq!(s.ai_work.slots.available_permits(), 1);
}

async fn panicking_operation(
    State(s): State<AppState>,
    Extension(in_cpu): Extension<bool>,
) -> Result<Json<Value>, ApiError> {
    if in_cpu {
        cpu(&s, || panic!("controlled CPU operation panic")).await?;
    }
    panic!("controlled accepted operation panic")
}

#[tokio::test]
#[ignore = "requires isolated AI_WORK_TEST_DATABASE_URL, AI_WORK_TEST_REDIS_URL and AI_WORK_TEST_MEILI_URL"]
async fn accepted_panics_release_all_ownership_and_leave_capacity_reusable() {
    for in_cpu in [false, true] {
        let s = state().await;
        let (account, token) = member(&s).await;
        let id = game(&s, &account).await;
        let op = operation();
        let app = Router::new()
            .route("/v1/matches/{id}/action", post(panicking_operation))
            .layer(Extension(in_cpu))
            .layer(axum::middleware::from_fn_with_state(s.clone(), boundary))
            .with_state(s.clone());
        let result = request(
            &app,
            "POST",
            &format!("/v1/matches/{id}/action"),
            &token,
            Some(&op),
            1,
            json!({"action":"AdvancePhase"}),
        )
        .await;
        assert_eq!(result.0, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(s.match_store.load_match(&id).await.unwrap().unwrap().1, 1);
        assert_eq!(s.ai_work.slots.available_permits(), 1);
        assert_eq!(s.ai_work.engine_slots.available_permits(), 4);
        let mut conn = redis::Client::open(config().redis_url)
            .unwrap()
            .get_multiplexed_async_connection()
            .await
            .unwrap();
        assert!(
            !conn.exists::<_, bool>(account_key(&account)).await.unwrap(),
            "a caught panic must release the persistent account claim"
        );
        assert!(!conn.exists::<_, bool>(resource_key(&id)).await.unwrap());
        let raw = s
            .ai_work
            .raw(&job_key(&account, &op))
            .await
            .unwrap()
            .unwrap();
        let job: Job = serde_json::from_str(&raw).unwrap();
        let global: Option<f64> = conn
            .zscore(format!("{PREFIX}active"), &job.token)
            .await
            .unwrap();
        assert!(global.is_none());
        let available = Router::new()
            .route(
                "/v1/matches/{id}/action",
                post(|| async { Json(json!({"available":true})) }),
            )
            .layer(axum::middleware::from_fn_with_state(s.clone(), boundary))
            .with_state(s);
        assert_eq!(
            request(
                &available,
                "POST",
                &format!("/v1/matches/{id}/action"),
                &token,
                Some(&operation()),
                1,
                json!({"action":"AdvancePhase"})
            )
            .await
            .0,
            StatusCode::OK
        );
    }
}

#[tokio::test]
#[ignore = "requires isolated AI_WORK_TEST_DATABASE_URL, AI_WORK_TEST_REDIS_URL and AI_WORK_TEST_MEILI_URL"]
async fn lost_active_receipt_is_uncertain_not_rejected_and_cannot_restart_the_same_operation() {
    let s = state().await;
    let replica = state().await;
    let (account, token) = member(&s).await;
    let id = game(&s, &account).await;
    let op = operation();
    let key = job_key(&account, &op);
    let (c, release) = control();
    let app = controlled_router(s.clone(), c.clone());
    let peer = controlled_router(replica, c.clone());
    let task = tokio::spawn({
        let app = app.clone();
        let id = id.clone();
        let token = token.clone();
        let op = op.clone();
        async move {
            request(
                &app,
                "POST",
                &format!("/v1/matches/{id}/action"),
                &token,
                Some(&op),
                1,
                json!({"action":"AdvancePhase"}),
            )
            .await
        }
    });
    entered(&c).await;
    let mut conn = redis::Client::open(config().redis_url)
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap();
    let _: usize = conn.del(&key).await.unwrap();
    let status = request(
        &peer,
        "GET",
        &format!("/v1/ai/operations/{op}"),
        &token,
        None,
        0,
        Value::Null,
    )
    .await;
    assert_eq!(
        status.1["phase"], "uncertain",
        "accepted history must not become a rejected tombstone: {:?}",
        status
    );
    let duplicate = request(
        &peer,
        "POST",
        &format!("/v1/matches/{id}/action"),
        &token,
        Some(&op),
        1,
        json!({"action":"AdvancePhase"}),
    )
    .await;
    assert_eq!(duplicate.0, StatusCode::CONFLICT);
    assert_eq!(duplicate.1["error"], "ai_operation_uncertain");
    assert_eq!(c.calls.load(Ordering::SeqCst), 1);
    drop(release);
    assert_eq!(task.await.unwrap().0, StatusCode::OK);
    assert_eq!(s.match_store.load_match(&id).await.unwrap().unwrap().1, 2);
    assert!(!conn.exists::<_, bool>(account_key(&account)).await.unwrap());
    assert!(!conn.exists::<_, bool>(resource_key(&id)).await.unwrap());
    let status = request(
        &peer,
        "GET",
        &format!("/v1/ai/operations/{op}"),
        &token,
        None,
        0,
        Value::Null,
    )
    .await;
    assert_eq!(status.1["phase"], "uncertain");
    assert_eq!(status.1["match_id"], id);
    assert_eq!(status.1["active"], false);
}

#[tokio::test]
#[ignore = "requires isolated AI_WORK_TEST_DATABASE_URL, AI_WORK_TEST_REDIS_URL and AI_WORK_TEST_MEILI_URL"]
async fn finalization_releases_own_claims_without_overwriting_a_foreign_receipt() {
    let s = state().await;
    let (account, token) = member(&s).await;
    let id = game(&s, &account).await;
    let op = operation();
    let key = job_key(&account, &op);
    let (c, release) = control();
    let app = controlled_router(s.clone(), c.clone());
    let task = tokio::spawn({
        let app = app.clone();
        let id = id.clone();
        let op = op.clone();
        async move {
            request(
                &app,
                "POST",
                &format!("/v1/matches/{id}/action"),
                &token,
                Some(&op),
                1,
                json!({"action":"AdvancePhase"}),
            )
            .await
        }
    });
    entered(&c).await;
    let raw = s.ai_work.raw(&key).await.unwrap().unwrap();
    let mut foreign: Job = serde_json::from_str(&raw).unwrap();
    let own = foreign.token.clone();
    foreign.token = uuid::Uuid::new_v4().to_string();
    foreign.phase = "rejected".into();
    let foreign_json = serde_json::to_string(&foreign).unwrap();
    let mut conn = redis::Client::open(config().redis_url)
        .unwrap()
        .get_multiplexed_async_connection()
        .await
        .unwrap();
    let _: () = conn.set_ex(&key, &foreign_json, RETENTION).await.unwrap();
    drop(release);
    assert_eq!(task.await.unwrap().0, StatusCode::OK);
    assert_eq!(
        s.ai_work.raw(&key).await.unwrap().as_deref(),
        Some(foreign_json.as_str())
    );
    assert!(!conn.exists::<_, bool>(account_key(&account)).await.unwrap());
    assert!(!conn.exists::<_, bool>(resource_key(&id)).await.unwrap());
    let entry: Option<f64> = conn.zscore(format!("{PREFIX}active"), own).await.unwrap();
    assert!(entry.is_none());
    assert_eq!(s.ai_work.slots.available_permits(), 1);
}

#[tokio::test]
#[ignore = "requires isolated AI_WORK_TEST_DATABASE_URL, AI_WORK_TEST_REDIS_URL and AI_WORK_TEST_MEILI_URL"]
async fn saturated_projection_refuses_concession_before_any_authoritative_change() {
    let s = state().await;
    let (account, token) = member(&s).await;
    let id = game(&s, &account).await;
    let before = s.match_store.load_match(&id).await.unwrap().unwrap();
    let held = s
        .ai_work
        .engine_slots
        .clone()
        .acquire_many_owned(4)
        .await
        .unwrap();
    let app = crate::router::router(s.clone());
    let result = request(
        &app,
        "POST",
        &format!("/v1/matches/{id}/concede"),
        &token,
        Some(&operation()),
        1,
        json!({"seat":0}),
    )
    .await;
    assert_eq!(result.0, StatusCode::SERVICE_UNAVAILABLE, "{:?}", result);
    let after = s.match_store.load_match(&id).await.unwrap().unwrap();
    assert_eq!(
        serde_json::to_value(&before).unwrap(),
        serde_json::to_value(&after).unwrap(),
        "a busy concession must not save a winner"
    );
    drop(held);
    let result = request(
        &app,
        "POST",
        &format!("/v1/matches/{id}/concede"),
        &token,
        Some(&operation()),
        1,
        json!({"seat":0}),
    )
    .await;
    assert_eq!(result.0, StatusCode::OK, "{:?}", result);
    assert_eq!(result.1["winner"], 1);
    assert_eq!(result.1["revision"], 2);
}

struct LostStoreAcknowledgement {
    inner: Arc<dyn MatchStore>,
    create: bool,
    lose: std::sync::atomic::AtomicBool,
}
#[async_trait::async_trait]
impl MatchStore for LostStoreAcknowledgement {
    async fn new_match(&self, record: MatchRecord) -> Result<(String, Version), StoreError> {
        self.inner.new_match(record).await
    }
    async fn load_match(&self, id: &str) -> Result<Option<(MatchRecord, Version)>, StoreError> {
        self.inner.load_match(id).await
    }
    async fn store_match(
        &self,
        id: &str,
        record: MatchRecord,
        version: Version,
    ) -> Result<Version, StoreError> {
        self.inner.store_match(id, record, version).await
    }
    async fn new_match_guarded(
        &self,
        record: MatchRecord,
        fence: &WriteFence,
    ) -> Result<(String, Version), StoreError> {
        let result = self.inner.new_match_guarded(record, fence).await?;
        if self.create && self.lose.swap(false, Ordering::SeqCst) {
            return Err(StoreError::Backend(
                "controlled lost commit acknowledgement".into(),
            ));
        }
        Ok(result)
    }
    async fn store_match_guarded(
        &self,
        id: &str,
        record: MatchRecord,
        version: Version,
        fence: &WriteFence,
    ) -> Result<Version, StoreError> {
        let result = self
            .inner
            .store_match_guarded(id, record, version, fence)
            .await?;
        if !self.create && self.lose.swap(false, Ordering::SeqCst) {
            return Err(StoreError::Backend(
                "controlled lost commit acknowledgement".into(),
            ));
        }
        Ok(result)
    }
}

#[tokio::test]
#[ignore = "requires isolated AI_WORK_TEST_DATABASE_URL, AI_WORK_TEST_REDIS_URL and AI_WORK_TEST_MEILI_URL"]
async fn committed_store_ack_loss_is_uncertain_and_recovers_the_one_saved_match() {
    let mut s = state().await;
    let (account, token) = member(&s).await;
    s.uow
        .user_repo()
        .set_email_verified(uuid::Uuid::parse_str(&account).unwrap())
        .await
        .unwrap();
    let underlying = s.match_store.clone();
    s.match_store = Arc::new(LostStoreAcknowledgement {
        inner: underlying.clone(),
        create: true,
        lose: std::sync::atomic::AtomicBool::new(true),
    });
    let app = crate::router::router(s.clone());
    let code = crate::router::access_tests::deck_code();
    let op = operation();
    let body = json!({"deck_a":code,"deck_b":code,"seed":42,"bot":{"seat":1,"difficulty":"easy"}});
    let result = request(
        &app,
        "POST",
        "/v1/matches",
        &token,
        Some(&op),
        0,
        body.clone(),
    )
    .await;
    assert_eq!(result.0, StatusCode::INTERNAL_SERVER_ERROR);
    let receipt = request(
        &app,
        "GET",
        &format!("/v1/ai/operations/{op}"),
        &token,
        None,
        0,
        Value::Null,
    )
    .await;
    assert_eq!(
        receipt.1["phase"], "uncertain",
        "a persisted match with a lost ack is not a definite failure: {:?}",
        receipt
    );
    let id = receipt.1["match_id"].as_str().unwrap();
    assert_eq!(underlying.load_match(id).await.unwrap().unwrap().1, 1);
    let retry = request(&app, "POST", "/v1/matches", &token, Some(&op), 0, body).await;
    assert_eq!(retry.0, StatusCode::ACCEPTED);
    assert_eq!(retry.1["match_id"], id);
    let snapshot = request(
        &app,
        "GET",
        &format!("/v1/matches/{id}"),
        &token,
        None,
        0,
        Value::Null,
    )
    .await;
    assert_eq!(snapshot.0, StatusCode::OK);
    assert_eq!(snapshot.1["revision"], 1);
    let (record, _) = underlying.load_match(id).await.unwrap().unwrap();
    let (_, projection) = live_match::run_step(
        &s.registry,
        live_match::EngineInput::step(record.cont.clone(), live_match::StepOp::Read),
    )
    .unwrap();
    let decision = projection.output.decision.as_ref().unwrap();
    let choice = match_ai::make_brain(match_ai::Difficulty::Easy, 0)
        .decide_with_cont(
            match_ai::BotInput::Answer {
                view: &projection.views[0].view,
                decision,
            },
            Some(&record.cont),
            &s.registry,
            &mut match_ai::SplitMix64::seeded(1),
        )
        .unwrap();
    let match_ai::BotChoice::Answer(answer) = choice else {
        panic!("expected an opening answer")
    };
    s.match_store = Arc::new(LostStoreAcknowledgement {
        inner: underlying.clone(),
        create: false,
        lose: std::sync::atomic::AtomicBool::new(true),
    });
    let app = crate::router::router(s);
    let op = operation();
    let body = json!({"answer": answer});
    let result = request(
        &app,
        "POST",
        &format!("/v1/matches/{id}/answer"),
        &token,
        Some(&op),
        1,
        body.clone(),
    )
    .await;
    assert_eq!(result.0, StatusCode::INTERNAL_SERVER_ERROR);
    let receipt = request(
        &app,
        "GET",
        &format!("/v1/ai/operations/{op}"),
        &token,
        None,
        0,
        Value::Null,
    )
    .await;
    assert_eq!(receipt.1["phase"], "uncertain");
    assert_eq!(underlying.load_match(id).await.unwrap().unwrap().1, 2);
    let repeated = request(
        &app,
        "POST",
        &format!("/v1/matches/{id}/answer"),
        &token,
        Some(&op),
        1,
        body,
    )
    .await;
    assert_eq!(repeated.0, StatusCode::ACCEPTED);
    assert_eq!(
        underlying.load_match(id).await.unwrap().unwrap().1,
        2,
        "a lost save acknowledgement must not repeat the input"
    );
}
