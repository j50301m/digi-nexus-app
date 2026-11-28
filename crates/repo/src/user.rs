//! User account persistence. Callers go through [`crate::traits::UserRepoRef`].
//! All mutation helpers stamp `updated_at`; uniqueness violations on `email` surface as
//! [`RepoError::Conflict`] so the delivery layer can answer 409 without string-matching.

use chrono::Utc;
use entity::users;
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter,
    QuerySelect,
};
use uuid::Uuid;

use crate::RepoError;

/// Detect a unique-constraint violation (the only expected conflict source here: the
/// `users.email` unique index) via the TYPED SqlErr api — string-matching the message
/// would break on server locale/wording changes.
fn map_db_err(e: sea_orm::DbErr) -> RepoError {
    if matches!(
        e.sql_err(),
        Some(sea_orm::SqlErr::UniqueConstraintViolation(_))
    ) {
        RepoError::Conflict
    } else {
        RepoError::Db(e)
    }
}

/// Insert a new account; `email` is stored lowercased (lookup is case-insensitive by
/// normalizing at the edges, not via CITEXT — keeps the schema plain).
pub async fn insert(
    conn: &impl ConnectionTrait,
    email: &str,
    password_hash: &str,
    display_name: &str,
) -> Result<users::Model, RepoError> {
    let now = Utc::now();
    users::ActiveModel {
        id: Set(Uuid::new_v4()),
        email: Set(email.to_lowercase()),
        password_hash: Set(password_hash.to_string()),
        display_name: Set(display_name.to_string()),
        email_verified: Set(false),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(conn)
    .await
    .map_err(map_db_err)
}

pub async fn find_by_email(
    conn: &impl ConnectionTrait,
    email: &str,
) -> Result<Option<users::Model>, RepoError> {
    users::Entity::find()
        .filter(users::Column::Email.eq(email.to_lowercase()))
        .one(conn)
        .await
        .map_err(RepoError::Db)
}

pub async fn find_by_id(
    conn: &impl ConnectionTrait,
    id: Uuid,
) -> Result<Option<users::Model>, RepoError> {
    users::Entity::find_by_id(id)
        .one(conn)
        .await
        .map_err(RepoError::Db)
}

pub async fn set_display_name(
    conn: &impl ConnectionTrait,
    id: Uuid,
    display_name: &str,
) -> Result<(), RepoError> {
    update(conn, id, |m| m.display_name = Set(display_name.to_string())).await
}

pub async fn set_password_hash(
    conn: &impl ConnectionTrait,
    id: Uuid,
    password_hash: &str,
) -> Result<(), RepoError> {
    update(conn, id, |m| {
        m.password_hash = Set(password_hash.to_string())
    })
    .await
}

/// Change the login email: stores lowercased and RESETS `email_verified` — ownership of the
/// new address is unproven until the fresh verification link is clicked.
pub async fn set_email(
    conn: &impl ConnectionTrait,
    id: Uuid,
    email: &str,
) -> Result<(), RepoError> {
    update(conn, id, |m| {
        m.email = Set(email.to_lowercase());
        m.email_verified = Set(false);
    })
    .await
}

pub async fn set_email_verified(conn: &impl ConnectionTrait, id: Uuid) -> Result<(), RepoError> {
    update(conn, id, |m| m.email_verified = Set(true)).await
}

async fn update(
    conn: &impl ConnectionTrait,
    id: Uuid,
    apply: impl FnOnce(&mut users::ActiveModel),
) -> Result<(), RepoError> {
    let Some(user) = users::Entity::find_by_id(id).one(conn).await? else {
        return Err(RepoError::NotFound);
    };
    let mut active: users::ActiveModel = user.into();
    apply(&mut active);
    active.updated_at = Set(Utc::now());
    active.update(conn).await.map_err(map_db_err)?;
    Ok(())
}

pub async fn find_for_update(
    conn: &impl ConnectionTrait,
    id: Uuid,
) -> Result<Option<users::Model>, RepoError> {
    Ok(users::Entity::find_by_id(id)
        .lock_exclusive()
        .one(conn)
        .await?)
}
