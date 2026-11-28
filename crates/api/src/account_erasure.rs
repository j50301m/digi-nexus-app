use anyhow::{Result, ensure};
use axum::Json;
use axum::extract::{ConnectInfo, State};
use axum::http::{HeaderMap, StatusCode};
use serde::Deserialize;
use uuid::Uuid;

use crate::{error::ApiError, state::AppState};

mod journal;
pub(crate) use journal::ErasureJournal;
#[cfg(test)]
mod replica_test;

pub(crate) async fn operator(cfg: &config::AppConfig, args: &[String]) -> Result<()> {
    ensure!(
        args == ["check"] || args == ["recover"],
        "usage: api erasure-journal <check|recover>"
    );
    let path = cfg.erasure_journal_path();
    ensure!(path.is_dir(), "the existing erasure journal is required");
    let journal = ErasureJournal::open(path, cfg.erasure_journal_durability, None)?;
    let mut inventory = journal.inventory()?;
    if args == ["recover"] {
        // Build state without starting HTTP, recording workers or disconnect reapers.
        let state = AppState::from_config(cfg).await?;
        let current = state.erasure_journal.inventory()?;
        ensure!(
            inventory
                .iter()
                .all(|(name, hash)| current.get(name) == Some(hash)),
            "erasure evidence changed during recovery"
        );
        inventory = current;
    }
    println!("{}", serde_json::to_string(&inventory)?);
    Ok(())
}

impl ErasureJournal {
    pub(crate) async fn recover(&self, state: &AppState) -> Result<()> {
        self.reapply(state, false).await
    }

    pub(crate) async fn recover_pending(&self, state: &AppState) -> Result<()> {
        self.reapply(state, true).await
    }

    async fn reapply(&self, state: &AppState, pending_only: bool) -> Result<()> {
        let tx = state.uow.begin().await?;
        repo::erasure::lock(tx.txn()).await?;
        let records = self.records()?;
        let ids: Vec<_> = records.iter().map(|r| r.user_id.to_string()).collect();
        state
            .live
            .release_unrecorded_preparations(&ids)
            .await
            .map_err(|e| anyhow::anyhow!(e.message))?;
        let selected: Vec<_> = records
            .into_iter()
            .filter(|r| !pending_only || !r.completed)
            .collect();
        for record in &selected {
            state
                .local_sockets
                .revoke(&record.user_id.to_string())
                .await;
            state
                .live
                .erase_account_data(&record.user_id.to_string())
                .await
                .map_err(|e| anyhow::anyhow!(e.message))?;
            repo::erasure::erase_user(tx.txn(), record.user_id).await?;
        }
        tx.commit().await?;
        for record in selected {
            self.complete(&record)?;
        }
        Ok(())
    }
}

#[derive(Deserialize)]
pub(crate) struct DeleteAccountBody {
    current_password: String,
    confirm: bool,
}

pub(crate) async fn delete_account(
    State(s): State<AppState>,
    ConnectInfo(addr): ConnectInfo<std::net::SocketAddr>,
    headers: HeaderMap,
    Json(body): Json<DeleteAccountBody>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let unauthorized = || ApiError(StatusCode::UNAUTHORIZED, "unauthorized".into());
    let jwt = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or_else(unauthorized)?;
    let claims = auth::verify_session(&s.jwt_keys, jwt).map_err(|_| unauthorized())?;
    let id = Uuid::parse_str(&claims.sub).map_err(|_| unauthorized())?;
    if !crate::rate_limit::policy::delete_account(
        &s.rate_limiter,
        &id.to_string(),
        &addr.ip().to_string(),
    )
    .await?
    {
        return Err(ApiError(
            StatusCode::TOO_MANY_REQUESTS,
            "too many requests".into(),
        ));
    }
    if !body.confirm {
        return Err(ApiError(
            StatusCode::BAD_REQUEST,
            "confirmation_required".into(),
        ));
    }
    let tx = s.uow.begin().await?;
    repo::erasure::lock(tx.txn()).await?;
    let recorded = s
        .erasure_journal
        .contains(id)
        .map_err(erasure_unconfirmed)?;
    if !recorded {
        let row = repo::user::find_for_update(tx.txn(), id)
            .await?
            .ok_or_else(unauthorized)?;
        if !crate::password_work::verify(
            &s,
            Some(row.password_hash.clone()),
            &body.current_password,
        )
        .await?
        {
            return Err(ApiError(
                StatusCode::UNAUTHORIZED,
                "invalid_current_password".into(),
            ));
        }
        if !s
            .live
            .begin_account_erasure(&id.to_string())
            .await
            .map_err(|e| erasure_unconfirmed(e.message))?
        {
            return Err(ApiError(StatusCode::CONFLICT, "active_match".into()));
        }
    }
    let intent = match s.erasure_journal.record(id) {
        Ok(intent) => intent,
        Err(error) => {
            // A possibly published intent is retained even when its acknowledgement was lost.
            if !recorded && matches!(s.erasure_journal.contains(id), Ok(false)) {
                s.live
                    .release_account_erasure(&id.to_string())
                    .await
                    .map_err(|e| erasure_unconfirmed(e.message))?;
            }
            return Err(erasure_unconfirmed(error));
        }
    };
    s.local_sockets.revoke(&id.to_string()).await;
    s.live
        .erase_account_data(&id.to_string())
        .await
        .map_err(|e| erasure_failed(e.message))?;
    repo::erasure::erase_user(tx.txn(), id)
        .await
        .map_err(erasure_failed)?;
    tx.commit().await.map_err(erasure_failed)?;
    s.erasure_journal
        .complete(&intent)
        .map_err(erasure_failed)?;
    Ok(Json(serde_json::json!({ "deleted": true })))
}

fn erasure_unconfirmed(error: impl std::fmt::Display) -> ApiError {
    tracing::error!(error = %error, "account erasure not confirmed");
    ApiError(
        StatusCode::SERVICE_UNAVAILABLE,
        "deletion_unconfirmed".into(),
    )
}

fn erasure_failed(error: impl std::fmt::Display) -> ApiError {
    tracing::error!(error = %error, "account erasure incomplete");
    ApiError(StatusCode::SERVICE_UNAVAILABLE, "deletion_pending".into())
}

pub(crate) fn spawn_recovery(state: AppState) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(30));
        loop {
            interval.tick().await;
            if let Err(error) = state.erasure_journal.recover_pending(&state).await {
                tracing::error!(%error, "pending account erasure retry failed");
            }
        }
    })
}

#[cfg(test)]
mod operator_tests {
    #[tokio::test]
    async fn inspection_never_manufactures_a_missing_recovery_journal() {
        let mut cfg = config::AppConfig::init();
        let path =
            std::env::temp_dir().join(format!("missing-erasure-journal-{}", uuid::Uuid::new_v4()));
        cfg.erasure_journal_dir = path.to_string_lossy().into_owned();
        assert!(super::operator(&cfg, &["check".into()]).await.is_err());
        assert!(!path.exists());
        assert!(super::operator(&cfg, &["recover".into()]).await.is_err());
        assert!(!path.exists());
    }
}
