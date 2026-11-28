//! Admit requests before parsing bodies, database lookups or game work.

use std::time::Duration;

use axum::RequestExt;
use axum::body::{Body, to_bytes};
use axum::extract::{ConnectInfo, MatchedPath, Request, State};
use axum::http::{Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::error::ApiError;
use crate::rate_limit::{Budget, busy, limited, require};
use crate::state::AppState;

fn public_read(method: &Method, route: &str) -> bool {
    *method == Method::GET
        && (matches!(
            route,
            "/healthz"
                | "/v1/meta/rules"
                | "/v1/auth/config"
                | "/v1/cards/search"
                | "/v1/cards/{card_number}"
                | "/v1/replays/{id}"
        ) || route.starts_with("/images/"))
}

fn operation(method: &Method, route: &str) -> (&'static str, usize, usize) {
    match route {
        "/v1/auth/register" => ("register", 120, 10),
        "/v1/auth/login" => ("login", 600, 120),
        "/v1/auth/resend-verify" | "/v1/auth/request-reset" => ("mail", 120, 60),
        "/v1/ws" => ("upgrade", 600, 240),
        "/v1/replays/{id}" => ("replay-read", 600, 120),
        "/v1/cards/search" => ("search", 3000, 1500),
        "/v1/site/visit" => ("site-visit", 480, 120),
        "/v1/matches/{id}/presence" => ("site-bot-view", 240, 120),
        "/v1/matches" if *method == Method::POST => ("create-match", 120, 60),
        _ if route.starts_with("/v1/matches/") => ("game", 6000, 3000),
        _ if public_read(method, route) => ("public-read", 12000, 6000),
        _ if *method == Method::GET => ("member-read", 6000, 3000),
        _ => ("write", 1200, 600),
    }
}

fn client_ip(req: &Request) -> String {
    req.extensions()
        .get::<ConnectInfo<std::net::SocketAddr>>()
        .map(|c| c.0.ip().to_string())
        .unwrap_or_else(|| "unknown".into())
}

fn validate_input(req: &Request) -> Result<(), ApiError> {
    if req.uri().to_string().len() > 4096 {
        return Err(ApiError(
            StatusCode::URI_TOO_LONG,
            "request too large".into(),
        ));
    }
    if req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .is_some_and(|h| h.len() > 8192)
    {
        return Err(ApiError(
            StatusCode::REQUEST_HEADER_FIELDS_TOO_LARGE,
            "request too large".into(),
        ));
    }
    Ok(())
}

fn status_report(route: &MatchedPath) -> bool {
    matches!(
        route.as_str(),
        "/v1/site/visit" | "/v1/matches/{id}/presence"
    )
}

pub(crate) async fn boundary(State(s): State<AppState>, mut req: Request, next: Next) -> Response {
    if let Err(error) = validate_input(&req) {
        return error.into_response();
    }
    if req
        .extensions()
        .get::<MatchedPath>()
        .is_some_and(|path| path.as_str() == "/healthz")
    {
        let Ok(_permit) = s.rate_limiter.health.clone().try_acquire_owned() else {
            return busy().into_response();
        };
        if !s.rate_limiter.health_read(&client_ip(&req)) {
            return limited().into_response();
        }
        return tokio::time::timeout(Duration::from_secs(2), next.run(req))
            .await
            .unwrap_or_else(|_| {
                ApiError(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "health_check_timeout".into(),
                )
                .into_response()
            });
    }
    let is_status_report = req
        .extensions()
        .get::<MatchedPath>()
        .is_some_and(status_report);
    match admit(&s, &mut req).await {
        Ok(_permit) if is_status_report => {
            tokio::time::timeout(Duration::from_secs(3), next.run(req))
                .await
                .unwrap_or_else(|_| {
                    ApiError(
                        StatusCode::SERVICE_UNAVAILABLE,
                        "status reporting timeout".into(),
                    )
                    .into_response()
                })
        }
        Ok(_permit) => next.run(req).await,
        Err(error) => error.into_response(),
    }
}

async fn admit(
    s: &AppState,
    req: &mut Request,
) -> Result<tokio::sync::OwnedSemaphorePermit, ApiError> {
    let permit = s
        .rate_limiter
        .requests
        .clone()
        .try_acquire_owned()
        .map_err(|_| busy())?;
    let ip = client_ip(req);
    let matched = req.extensions().get::<MatchedPath>().cloned();
    let route = matched.as_ref().map(|p| p.as_str()).unwrap_or("unmatched");
    let method = req.method().clone();
    let (class, service, per_ip) = operation(&method, route);
    let shared = require(
        &s.rate_limiter,
        &[
            Budget::new("http-service", "all", 20000, 60),
            Budget::new("http-ip", &ip, 10000, 60),
        ],
    )
    .await;
    match shared {
        Err(e) if e.0 == StatusCode::SERVICE_UNAVAILABLE && public_read(&method, route) => {
            if !s.rate_limiter.fallback_read(&ip) {
                return Err(limited());
            }
            return Ok(permit);
        }
        other => other?,
    }
    let class_admission = require(
        &s.rate_limiter,
        &[
            Budget::new(&format!("http-{class}-service"), "all", service, 60),
            Budget::new(&format!("http-{class}-ip"), &ip, per_ip, 60),
        ],
    )
    .await;
    match class_admission {
        Err(e) if e.0 == StatusCode::SERVICE_UNAVAILABLE && public_read(&method, route) => {
            if !s.rate_limiter.fallback_read(&ip) {
                return Err(limited());
            }
            return Ok(permit);
        }
        other => other?,
    }
    if let Some(id) = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "))
        .and_then(|jwt| auth::verify_session(&s.jwt_keys, jwt).ok())
        .and_then(|claims| uuid::Uuid::parse_str(&claims.sub).ok())
    {
        let max = match class {
            "create-match" => 10,
            "game" => 360,
            "member-read" => 600,
            "site-bot-view" => 20,
            _ => 120,
        };
        require(
            &s.rate_limiter,
            &[Budget::new(
                &format!("http-{class}-account"),
                &id.to_string(),
                max,
                60,
            )],
        )
        .await?;
        if class == "game" {
            let params = req
                .extract_parts::<axum::extract::RawPathParams>()
                .await
                .map_err(|_| ApiError(StatusCode::BAD_REQUEST, "invalid path".into()))?;
            let match_id = params
                .iter()
                .find_map(|(key, value)| (key == "id").then_some(value))
                .unwrap_or("");
            require(
                &s.rate_limiter,
                &[Budget::new(
                    "http-match-account",
                    &format!("{id}:{match_id}"),
                    180,
                    60,
                )],
            )
            .await?;
        }
    }
    if !matches!(method, Method::GET | Method::HEAD) {
        let (limit, timeout) = if matches!(class, "site-visit" | "site-bot-view") {
            (256, 3)
        } else if route.starts_with("/v1/auth/") || route == "/v1/me" {
            (8192, 10)
        } else {
            (65536, 10)
        };
        let body = std::mem::replace(req.body_mut(), Body::empty());
        let bytes = tokio::time::timeout(Duration::from_secs(timeout), to_bytes(body, limit))
            .await
            .map_err(|_| ApiError(StatusCode::REQUEST_TIMEOUT, "request body timeout".into()))?
            .map_err(|_| ApiError(StatusCode::PAYLOAD_TOO_LARGE, "request too large".into()))?;
        *req.body_mut() = Body::from(bytes);
    }
    Ok(permit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_fallback_excludes_gets_that_heal_games_or_read_private_data() {
        assert!(public_read(&Method::GET, "/v1/cards/search"));
        assert!(public_read(&Method::GET, "/v1/replays/{id}"));
        for route in [
            "/v1/matches/{id}",
            "/v1/matches/{id}/log",
            "/v1/replays",
            "/v1/me",
            "/v1/ws",
        ] {
            assert!(!public_read(&Method::GET, route), "{route}");
        }
        assert!(!public_read(&Method::POST, "/v1/cards/search"));
    }
}
