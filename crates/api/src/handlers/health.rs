//! Dependency readiness check.

use axum::{Json, extract::State};
use serde_json::json;

use crate::error::ApiError;
use crate::state::AppState;

/// Check required dependencies for readiness; deployment liveness is separate.
pub(crate) async fn healthz(
    State(s): State<AppState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    if !s.live_bus.subscription().borrow().connected {
        return Err(ApiError(
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            "live subscription unavailable".into(),
        ));
    }
    s.uow.db().ping().await?;
    s.search.health().await?;
    s.card_display
        .ping()
        .await
        .map_err(|e| crate::error::internal(format!("Redis unreachable: {e}")))?;
    Ok(Json(json!({ "status": "ok" })))
}
