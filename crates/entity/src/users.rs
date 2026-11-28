//! `users` — member accounts. Identity is a surrogate uuid (so the login email
//! can change and third-party logins can attach later); `email` is the UNIQUE login handle.

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    #[sea_orm(unique)]
    pub email: String,
    /// argon2id PHC string — parameters travel with the hash.
    pub password_hash: String,
    /// Shown to other players (2–20 chars, NOT unique — identity is the email).
    pub display_name: String,
    /// Flipped by the email-verification link; PvP is gated on it.
    pub email_verified: bool,
    pub created_at: DateTimeUtc,
    pub updated_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
