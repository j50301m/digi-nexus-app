//! Deck code encode / decode (delegates to `deck-codec`).

use axum::Json;
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::json;

use crate::error::ApiError;

#[derive(Debug, Deserialize)]
pub(crate) struct DecodeBody {
    code: String,
}

/// Decode a DCG deck code into a deck (heroi.cc-compatible). 400 on bad input.
pub(crate) async fn decode_deck(
    Json(body): Json<DecodeBody>,
) -> Result<Json<deck_codec::Deck>, ApiError> {
    deck_codec::decode(&body.code)
        .map(Json)
        .map_err(|e| ApiError(StatusCode::BAD_REQUEST, e.to_string()))
}

/// Encode a deck into a DCG deck code.
pub(crate) async fn encode_deck(
    Json(deck): Json<deck_codec::Deck>,
) -> Result<Json<serde_json::Value>, ApiError> {
    deck_codec::encode(&deck)
        .map(|code| Json(json!({ "code": code })))
        .map_err(|e| ApiError(StatusCode::BAD_REQUEST, e.to_string()))
}

// ── Saved decks: per-member cloud persistence ─────────────────────

use axum::extract::{Path, State};
use serde::Serialize;
use uuid::Uuid;

use crate::handlers::auth::AuthUser;
use crate::state::AppState;
use repo::RepoError;

/// Wire shape of one saved deck.
#[derive(Serialize)]
pub(crate) struct SavedDeck {
    id: Uuid,
    name: String,
    code: String,
    updated_at: i64,
}

impl From<entity::decks::Model> for SavedDeck {
    fn from(m: entity::decks::Model) -> Self {
        SavedDeck {
            id: m.id,
            name: m.name,
            code: m.code,
            updated_at: m.updated_at.timestamp_millis(),
        }
    }
}

fn validate_name(name: &str) -> Result<(), ApiError> {
    let n = name.trim().chars().count();
    if (1..=60).contains(&n) {
        Ok(())
    } else {
        Err(ApiError(
            StatusCode::BAD_REQUEST,
            "deck name must be 1-60 characters".into(),
        ))
    }
}

/// The code must DECODE (well-formed DCG deck code) — game legality stays the engine's and
/// the builder's concern, exactly like the hotseat/online match-start paths.
fn validate_code(code: &str) -> Result<(), ApiError> {
    deck_codec::decode(code)
        .map(|_| ())
        .map_err(|e| ApiError(StatusCode::BAD_REQUEST, format!("bad deck code: {e}")))
}

fn map_deck_err(e: RepoError) -> ApiError {
    match e {
        RepoError::Conflict => ApiError(
            StatusCode::UNPROCESSABLE_ENTITY,
            "deck limit reached (50)".into(),
        ),
        RepoError::NotFound => ApiError(StatusCode::NOT_FOUND, "deck not found".into()),
        other => other.into(),
    }
}

/// GET `/v1/decks` (auth) — the member's decks, oldest first.
pub(crate) async fn list_saved(
    State(s): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<SavedDeck>>, ApiError> {
    let decks = s.uow.deck_repo().list(user.id).await?;
    Ok(Json(decks.into_iter().map(SavedDeck::from).collect()))
}

#[derive(Deserialize)]
pub(crate) struct CreateDeckBody {
    name: String,
    code: String,
    draft_id: Option<Uuid>,
}

/// POST `/v1/decks` (auth) — save a deck (422 at the 50-deck cap).
pub(crate) async fn create_saved(
    State(s): State<AppState>,
    user: AuthUser,
    Json(body): Json<CreateDeckBody>,
) -> Result<(StatusCode, Json<SavedDeck>), ApiError> {
    require_verified(&s, user.id).await?;
    validate_name(&body.name)?;
    validate_code(&body.code)?;
    // The 50-deck cap is count-then-insert; a per-user advisory lock inside one transaction
    // makes it atomic (two concurrent POSTs at 49 would otherwise both pass — review P2).
    let txn = s.uow.begin().await?;
    sea_orm::ConnectionTrait::execute_unprepared(
        txn.txn(),
        &format!("SELECT pg_advisory_xact_lock(hashtext('{}'))", user.id),
    )
    .await
    .map_err(repo::RepoError::Db)?;
    let name = body.name.trim();
    let repo = txn.deck_repo();
    let deck = match body.draft_id {
        Some(draft_id) => repo.insert_draft(user.id, draft_id, name, &body.code).await,
        None => repo.insert(user.id, name, &body.code).await,
    }
    .map_err(map_deck_err)?;
    if body.draft_id.is_some() && (deck.name != name || deck.code != body.code) {
        return Err(ApiError(StatusCode::CONFLICT, "draft_already_saved".into()));
    }
    txn.commit().await?;
    Ok((StatusCode::CREATED, Json(deck.into())))
}

#[derive(Deserialize)]
pub(crate) struct UpdateDeckBody {
    name: Option<String>,
    code: Option<String>,
}

/// PUT `/v1/decks/{id}` (auth) — rename and/or replace the list. Foreign ids 404.
pub(crate) async fn update_saved(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateDeckBody>,
) -> Result<Json<SavedDeck>, ApiError> {
    require_verified(&s, user.id).await?;
    if let Some(n) = &body.name {
        validate_name(n)?;
    }
    if let Some(c) = &body.code {
        validate_code(c)?;
    }
    let deck = s
        .uow
        .deck_repo()
        .update(
            user.id,
            id,
            body.name.as_deref().map(str::trim),
            body.code.as_deref(),
        )
        .await
        .map_err(map_deck_err)?;
    Ok(Json(deck.into()))
}

/// DELETE `/v1/decks/{id}` (auth) — foreign ids 404.
pub(crate) async fn delete_saved(
    State(s): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    s.uow
        .deck_repo()
        .delete(user.id, id)
        .await
        .map_err(map_deck_err)?;
    Ok(Json(json!({ "deleted": true })))
}

async fn require_verified(state: &AppState, user: Uuid) -> Result<(), ApiError> {
    let verified = state
        .uow
        .user_repo()
        .find_by_id(user)
        .await?
        .is_some_and(|user| user.email_verified);
    if verified {
        Ok(())
    } else {
        Err(ApiError(
            StatusCode::FORBIDDEN,
            "email_verification_required".into(),
        ))
    }
}
