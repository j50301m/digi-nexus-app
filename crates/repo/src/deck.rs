//! Saved-deck persistence. Every operation is OWNER-SCOPED: the `user_id` is part
//! of each query, so another user's deck id behaves exactly like a missing one (NotFound —
//! the delivery layer answers 404 either way, no ownership oracle).

use chrono::Utc;
use entity::decks;
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, ConnectionTrait, EntityTrait, PaginatorTrait,
    QueryFilter, QueryOrder,
};
use sha2::{Digest, Sha256};
use uuid::{Builder, Uuid};

use crate::RepoError;

/// Per-user deck cap.
pub const MAX_DECKS_PER_USER: u64 = 50;

pub async fn list_by_user(
    conn: &impl ConnectionTrait,
    user_id: Uuid,
) -> Result<Vec<decks::Model>, RepoError> {
    decks::Entity::find()
        .filter(decks::Column::UserId.eq(user_id))
        .order_by_asc(decks::Column::CreatedAt)
        .all(conn)
        .await
        .map_err(RepoError::Db)
}

/// Insert under the 50-deck cap; at the cap returns [`RepoError::Conflict`] (the delivery
/// layer maps it to 422 with a cap message).
pub async fn insert(
    conn: &impl ConnectionTrait,
    user_id: Uuid,
    name: &str,
    code: &str,
) -> Result<decks::Model, RepoError> {
    insert_with_id(conn, user_id, name, code, Uuid::new_v4()).await
}

pub(crate) async fn insert_draft(
    conn: &impl ConnectionTrait,
    user_id: Uuid,
    draft_id: Uuid,
    name: &str,
    code: &str,
) -> Result<decks::Model, RepoError> {
    // One account row per browser draft, even if a save response was lost.
    let mut key = Sha256::new();
    key.update(b"diginexus:saved-deck-draft:");
    key.update(user_id.as_bytes());
    key.update(draft_id.as_bytes());
    let mut bytes = [0; 16];
    bytes.copy_from_slice(&key.finalize()[..16]);
    let id = Builder::from_custom_bytes(bytes).into_uuid();
    if let Some(saved) = decks::Entity::find_by_id(id)
        .filter(decks::Column::UserId.eq(user_id))
        .one(conn)
        .await?
    {
        return Ok(saved);
    }
    insert_with_id(conn, user_id, name, code, id).await
}

async fn insert_with_id(
    conn: &impl ConnectionTrait,
    user_id: Uuid,
    name: &str,
    code: &str,
    id: Uuid,
) -> Result<decks::Model, RepoError> {
    let count = decks::Entity::find()
        .filter(decks::Column::UserId.eq(user_id))
        .count(conn)
        .await?;
    if count >= MAX_DECKS_PER_USER {
        return Err(RepoError::Conflict);
    }
    let now = Utc::now();
    decks::ActiveModel {
        id: Set(id),
        user_id: Set(user_id),
        name: Set(name.to_string()),
        code: Set(code.to_string()),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(conn)
    .await
    .map_err(RepoError::Db)
}

pub async fn update(
    conn: &impl ConnectionTrait,
    user_id: Uuid,
    id: Uuid,
    name: Option<&str>,
    code: Option<&str>,
) -> Result<decks::Model, RepoError> {
    let Some(deck) = decks::Entity::find_by_id(id)
        .filter(decks::Column::UserId.eq(user_id))
        .one(conn)
        .await?
    else {
        return Err(RepoError::NotFound);
    };
    let mut active: decks::ActiveModel = deck.into();
    if let Some(n) = name {
        active.name = Set(n.to_string());
    }
    if let Some(c) = code {
        active.code = Set(c.to_string());
    }
    active.updated_at = Set(Utc::now());
    active.update(conn).await.map_err(RepoError::Db)
}

pub async fn delete(conn: &impl ConnectionTrait, user_id: Uuid, id: Uuid) -> Result<(), RepoError> {
    let res = decks::Entity::delete_many()
        .filter(decks::Column::Id.eq(id))
        .filter(decks::Column::UserId.eq(user_id))
        .exec(conn)
        .await?;
    if res.rows_affected == 0 {
        return Err(RepoError::NotFound);
    }
    Ok(())
}
