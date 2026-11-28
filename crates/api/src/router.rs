//! Application router: wires routes to handlers + applies layers.

use axum::Router;
use axum::body::Body;
use axum::extract::{DefaultBodyLimit, MatchedPath, Request, State};
use axum::middleware::Next;
use axum::response::Response;
use axum::routing::{get, post};
use opentelemetry::KeyValue;
use std::time::{Duration, Instant};
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing::Span;
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::handlers::{auth, cards, decks, health, live, matches, meta, replays};
use crate::state::AppState;
use crate::telemetry;

/// Build the application router.
pub fn router(state: AppState) -> Router {
    let internal = if state.request_policy.production {
        Router::new()
    } else {
        Router::new()
            .route(
                "/internal/playground/matches/{id}/review",
                get(matches::playground_review),
            )
            .route(
                "/internal/playground/matches",
                post(matches::playground_create),
            )
    };
    let cors = CorsLayer::new()
        .allow_origin(state.request_policy.origin.clone())
        .allow_credentials(true)
        .allow_methods([
            axum::http::Method::GET,
            axum::http::Method::POST,
            axum::http::Method::PUT,
            axum::http::Method::DELETE,
            axum::http::Method::OPTIONS,
        ])
        .allow_headers([
            axum::http::header::AUTHORIZATION,
            axum::http::header::CONTENT_TYPE,
            axum::http::HeaderName::from_static("idempotency-key"),
            axum::http::HeaderName::from_static("x-match-revision"),
        ]);
    Router::new()
        .route("/v1/ai/operations/{id}", get(crate::ai_work::status))
        .route("/healthz", get(health::healthz))
        .route(
            "/v1/site/visit",
            post(crate::website_status::visit).layer(DefaultBodyLimit::max(256)),
        )
        .route("/v1/meta/rules", get(meta::rules))
        .route("/v1/cards/search", get(cards::search))
        .route("/v1/cards/{card_number}", get(cards::detail))
        .route("/v1/decks/decode", post(decks::decode_deck))
        .route("/v1/decks/encode", post(decks::encode_deck))
        // Member auth.
        .route("/v1/auth/config", get(crate::turnstile::public_config))
        .route("/v1/auth/register", post(auth::register))
        .route("/v1/auth/login", post(auth::login))
        .route("/v1/auth/verify", post(auth::verify_email))
        .route("/v1/auth/resend-verify", post(auth::resend_verify))
        .route("/v1/auth/request-reset", post(auth::request_reset))
        .route("/v1/auth/reset", post(auth::reset_password))
        .route(
            "/v1/me",
            get(auth::me)
                .put(auth::update_me)
                .delete(crate::account_erasure::delete_account),
        )
        // Member saved decks. Deck codes ride in JSON bodies under axum's
        // default 2 MB body limit — ample for real codes (~hundreds of bytes), and the
        // effective DoS cap for the TEXT column.
        .route(
            "/v1/decks",
            get(decks::list_saved).post(decks::create_saved),
        )
        .route(
            "/v1/decks/{id}",
            axum::routing::put(decks::update_saved).delete(decks::delete_saved),
        )
        // Hotseat match server: server-authoritative engine drive.
        .route("/v1/matches", post(matches::create))
        .route("/v1/matches/{id}", get(matches::get_state))
        .route(
            "/v1/matches/{id}/presence",
            post(crate::website_status::bot_view),
        )
        .route("/v1/matches/{id}/log", get(matches::log))
        .route("/v1/matches/{id}/action", post(matches::action))
        .route("/v1/matches/{id}/answer", post(matches::answer))
        // Hotseat/bot surrender — the named seat forfeits, opponent wins, replay saved.
        .route("/v1/matches/{id}/concede", post(matches::concede))
        // Replays: list is owner-scoped (auth); a single replay is public by id.
        .route("/v1/lobby/rooms", get(live::lobby_rooms))
        .route("/v1/replays", get(replays::list))
        .route("/v1/replays/{id}", get(replays::get))
        // Online play: one WebSocket multiplexes lobby + room + match.
        .route("/v1/ws", get(live::ws))
        .merge(internal)
        .merge(crate::images::routes(state.storage_dir.clone()))
        // `permissive()` sets no Access-Control-Max-Age, so Chrome caches the preflight for only
        // its 5s default: every action taken after a few seconds of thinking paid an extra OPTIONS
        // round trip BEFORE its POST — which is exactly when a player notices latency. A day-long
        // max-age makes the preflight a once-per-session cost.
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            crate::ai_work::boundary,
        ))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            crate::admission::boundary,
        ))
        .layer(cors.max_age(Duration::from_secs(86_400)))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            crate::security::request_boundary,
        ))
        // Request spans (route-template names; heartbeats/images excluded) and
        // the RED histogram (which still counts every route, exclusions included).
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(make_http_span)
                .on_response(|res: &axum::http::Response<Body>, _latency, span: &Span| {
                    record_http_response(span, res.status());
                }),
        )
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            track_http_metrics,
        ))
        .with_state(state)
}

/// One span per HTTP request, named by ROUTE TEMPLATE (`/v1/cards/{card_number}`), never
/// the concrete path — concrete card numbers/ids would explode span-name cardinality.
/// Excluded routes get a disabled span (no trace at all).
fn make_http_span(req: &Request<Body>) -> Span {
    let path = req.uri().path();
    if telemetry::trace_excluded(path) {
        return Span::none();
    }
    let route = req
        .extensions()
        .get::<MatchedPath>()
        .map(|m| m.as_str())
        // 404s and other unrouted paths share one bucket — scans must not mint span names.
        .unwrap_or("unmatched");
    tracing::info_span!(
        "http.request",
        method = metric_method(req.method()),
        match_id = tracing::field::Empty,
        route = route,
        status = tracing::field::Empty
    )
}

pub(crate) fn record_http_response(span: &Span, status: axum::http::StatusCode) {
    span.record("status", status.as_u16());
    if status.is_server_error() {
        span.set_status(opentelemetry::trace::Status::error("http_server_error"));
    }
}

fn metric_method(method: &axum::http::Method) -> &'static str {
    match method.as_str() {
        "GET" => "GET",
        "POST" => "POST",
        "PUT" => "PUT",
        "PATCH" => "PATCH",
        "DELETE" => "DELETE",
        "OPTIONS" => "OPTIONS",
        "HEAD" => "HEAD",
        _ => "_OTHER",
    }
}

/// RED metrics for EVERY request (including trace-excluded routes): latency histogram
/// labelled by method / route template / status.
async fn track_http_metrics(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let method = metric_method(req.method());
    let route = req
        .extensions()
        .get::<MatchedPath>()
        .map(|m| m.as_str().to_owned())
        .unwrap_or_else(|| "unmatched".to_owned());
    let start = Instant::now();
    let res = next.run(req).await;
    state.metrics.http_duration.record(
        start.elapsed().as_secs_f64(),
        &[
            KeyValue::new("method", method),
            KeyValue::new("route", route),
            KeyValue::new("status", i64::from(res.status().as_u16())),
        ],
    );
    res
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    #[test]
    fn custom_methods_share_one_metric_category() {
        for raw in ["RETRY", "X-CUSTOM", "random-01234"] {
            assert_eq!(metric_method(&raw.parse().unwrap()), "_OTHER");
        }
        assert_eq!(metric_method(&axum::http::Method::POST), "POST");
    }

    /// Seam 1: the fully-layered router (TraceLayer + RED middleware) answers
    /// exactly like before — telemetry layers must be response-invisible. Needs the local
    /// docker compose dependencies, hence #[ignore]:
    ///   docker compose up -d --wait && cargo test -p api router_ -- --ignored
    #[tokio::test]
    #[ignore = "needs docker compose dev deps (pg/meili/redis)"]
    async fn layered_router_serves_healthz_and_404_unchanged() {
        // SAFETY: single-threaded within this ignored test; the dev default for
        // REDIS_URL is empty, and AppState refuses to start without one.
        unsafe { std::env::set_var("REDIS_URL", "redis://localhost:6381") };
        let cfg = config::AppConfig::init();
        let state = AppState::from_config(&cfg).await.expect("dev deps up?");
        let app = router(state);

        let res = app
            .clone()
            .oneshot(Request::get("/healthz").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        // An unrouted path stays a plain 404 (it buckets as "unmatched" in metrics —
        // the response contract is what this seam asserts).
        let res = app
            .oneshot(Request::get("/no/such/route").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }
}

#[cfg(test)]
#[path = "router_access_tests.rs"]
pub(crate) mod access_tests;

#[cfg(test)]
#[path = "router_database_tests.rs"]
mod database_tests;

#[cfg(test)]
#[path = "router_search_tests.rs"]
mod search_tests;

#[cfg(test)]
#[path = "router_card_data_tests.rs"]
mod card_data_tests;

#[cfg(test)]
#[path = "router_safety_tests.rs"]
mod safety_tests;
