//! Error → HTTP response.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

/// An HTTP error: a status code + a message rendered as `{ "error": msg }`.
#[derive(Debug)]
pub(crate) struct ApiError(pub(crate) StatusCode, pub(crate) String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let retry = self.0 == StatusCode::TOO_MANY_REQUESTS
            || matches!(self.1.as_str(), "resource_busy" | "protection_unavailable");
        let mut response = (self.0, Json(json!({ "error": self.1 }))).into_response();
        if retry {
            response.headers_mut().insert(
                axum::http::header::RETRY_AFTER,
                axum::http::HeaderValue::from_static("60"),
            );
        }
        response
    }
}

pub(crate) const CARD_TEXT_REVIEW_REQUIRED: &str = "card_text_review_required";

pub(crate) fn unreviewed_card_text() -> ApiError {
    ApiError(StatusCode::CONFLICT, CARD_TEXT_REVIEW_REQUIRED.into())
}

/// Wrap any error as a 500.
pub(crate) fn internal<E: std::fmt::Display>(_error: E) -> ApiError {
    tracing::error!(
        error_type = std::any::type_name::<E>(),
        "internal request failure"
    );
    ApiError(
        StatusCode::INTERNAL_SERVER_ERROR,
        "internal server error".into(),
    )
}

/// Wrap any error as a 400 (bad client input — e.g. an undecodable deck code).
pub(crate) fn bad_request(e: impl std::fmt::Display) -> ApiError {
    ApiError(StatusCode::BAD_REQUEST, e.to_string())
}

impl From<repo::RepoError> for ApiError {
    fn from(e: repo::RepoError) -> Self {
        internal(e)
    }
}
impl From<search::SearchError> for ApiError {
    fn from(e: search::SearchError) -> Self {
        internal(e)
    }
}
impl From<sea_orm::DbErr> for ApiError {
    fn from(e: sea_orm::DbErr) -> Self {
        internal(e)
    }
}
impl From<live_match::StepError> for ApiError {
    fn from(e: live_match::StepError) -> Self {
        // The body of this one reaches the battle table, so it is a MARKER the client localizes
        // (the `play.matchDamaged` arrangement), not a sentence. What the operator needs — which
        // card, which box, which bound — has no reader at the table and goes to the log instead:
        // a player who just lost an action needs to know the board did not change, and an engine
        // noun in English tells them neither thing.
        match e {
            live_match::StepError::Recording(error) => {
                tracing::warn!(%error, "replay capture unavailable");
                return Self(StatusCode::SERVICE_UNAVAILABLE, "resource_busy".into());
            }
            live_match::StepError::Panicked => {
                tracing::error!("engine panicked while resolving the step");
            }
            // An abandoned step is not a panic: there is no backtrace to look for, and the card /
            // box / bound identify which effect gave up; identity faults identify broken state.
            live_match::StepError::Faulted(fault) => {
                let (box_id, limit, what) = match fault {
                    engine_core::EngineFault::RuleChecksTooLong { limit } => {
                        (None, Some(limit), "rule checks")
                    }
                    engine_core::EngineFault::PendingEffectsTooLong { limit } => {
                        (None, Some(limit), "pending effects")
                    }
                    engine_core::EngineFault::LoopRestartForbidden => {
                        (None, None, "stopped loop restarted")
                    }
                    engine_core::EngineFault::InvalidCardIdentity => {
                        (None, None, "invalid card identity")
                    }
                    engine_core::EngineFault::PersistentReadDidNotSettle { .. } => {
                        (None, None, "persistent read did not settle")
                    }
                    engine_core::EngineFault::MissingEffectOrigin => {
                        (None, None, "missing effect origin")
                    }
                    engine_core::EngineFault::PendingSequenceExhausted => {
                        (None, Some(usize::MAX), "pending sequence")
                    }
                    engine_core::EngineFault::ThenChainTooLong { box_id, limit } => {
                        (box_id, Some(limit), "Then chain")
                    }
                    engine_core::EngineFault::RedirectChainTooLong { box_id, limit } => {
                        (box_id, Some(limit), "digivolution-trash redirect chain")
                    }
                };
                tracing::error!(
                    card = box_id.map(|b| b.card),
                    effect_idx = box_id.map(|b| b.index),
                    effect_active_at = box_id.map(|b| format!("{:?}", b.active_at)),
                    limit,
                    iid = match fault {
                        engine_core::EngineFault::PersistentReadDidNotSettle { iid } => Some(iid),
                        _ => None,
                    },
                    what,
                    "engine abandoned the step"
                );
            }
        }
        ApiError(
            StatusCode::INTERNAL_SERVER_ERROR,
            ENGINE_STEP_FAILED.to_string(),
        )
    }
}

/// The stable marker an engine-step failure sends to the client, which localizes it into "that
/// action could not be resolved". A marker rather than a message for the same reason
/// `"match record is damaged"` is one: the table renders the body verbatim, and a server-side
/// English sentence is not a thing four locales can show. Owned by `live-match` so the online
/// transport, which reports the same failure over the WS, cannot drift from this one.
pub(crate) const ENGINE_STEP_FAILED: &str = live_match::ENGINE_STEP_FAILED;

impl From<live_match::StoreError> for ApiError {
    fn from(e: live_match::StoreError) -> Self {
        if matches!(&e, live_match::StoreError::RecordingUnavailable) {
            return Self(StatusCode::SERVICE_UNAVAILABLE, "resource_busy".into());
        }
        if matches!(&e, live_match::StoreError::PublicationUncertain) {
            return Self(
                StatusCode::INTERNAL_SERVER_ERROR,
                "recording_commit_uncertain".into(),
            );
        }
        // A CAS conflict means a concurrent write advanced the match (e.g. the client fired two
        // actions at once) — a retryable client condition, not a server fault.
        if matches!(&e, live_match::StoreError::Conflict { .. }) {
            ApiError(StatusCode::CONFLICT, e.to_string())
        } else {
            internal(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unsettled_persistent_read_uses_the_existing_failure_marker() {
        let err = ApiError::from(live_match::StepError::Faulted(
            engine_core::EngineFault::PersistentReadDidNotSettle { iid: 7 },
        ));
        assert_eq!(err.0, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(err.1, ENGINE_STEP_FAILED);
    }

    #[test]
    fn a_faulted_step_sends_the_marker_and_no_engine_nouns() {
        let err = ApiError::from(live_match::StepError::Faulted(
            engine_core::EngineFault::ThenChainTooLong {
                box_id: Some(engine_core::EffectBoxId {
                    card: "BT18-052",
                    index: 1,
                    active_at: engine_core::ActiveAt::Top,
                }),
                limit: 64,
            },
        ));
        assert_eq!(err.0, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(err.1, ENGINE_STEP_FAILED);
        // The card, the box and the bound are the operator's, and the table is not the log.
        assert!(!err.1.contains("BT18-052"), "{}", err.1);
        assert!(!err.1.contains("panic"), "{}", err.1);
    }

    /// A panic and an abandoned step read the same at the table — both are "this action did not
    /// resolve" — so they send the same marker. Which one it was lives in the log.
    #[test]
    fn a_panicking_step_sends_the_same_marker() {
        let err = ApiError::from(live_match::StepError::Panicked);
        assert_eq!(err.0, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(err.1, ENGINE_STEP_FAILED);
    }

    #[test]
    fn a_run_with_no_printed_box_still_sends_the_marker() {
        let err = ApiError::from(live_match::StepError::Faulted(
            engine_core::EngineFault::ThenChainTooLong {
                box_id: None,
                limit: 64,
            },
        ));
        assert_eq!(err.1, ENGINE_STEP_FAILED);
    }
}
