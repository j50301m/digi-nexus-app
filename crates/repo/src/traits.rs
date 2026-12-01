//! Typed repository wrapper binding a `ConnectionTrait` (either a
//! [`sea_orm::DatabaseConnection`] or a [`sea_orm::DatabaseTransaction`]) to a
//! set of card operations.

use domain::{CardCore, CardLocalization, PrintIdentity};
use entity::{card_localizations, cards};
use sea_orm::ConnectionTrait;

use crate::RepoError;

/// Card repository bound to a connection or transaction.
pub struct CardRepoRef<'a, C: ConnectionTrait>(pub(crate) &'a C);

impl<C: ConnectionTrait> CardRepoRef<'_, C> {
    /// Upsert the language-neutral `cards` row (keyed by `card_number`), returning whether a
    /// row exists afterwards. Only the unmarked face may write these columns at all; on top of
    /// that, English is canonical for UPDATE while INSERT stays open to every language. See
    /// [`crate::card::upsert_core`].
    pub async fn upsert_core(
        &self,
        core: &CardCore,
        is_primary: bool,
        print: PrintIdentity,
    ) -> Result<bool, RepoError> {
        crate::card::upsert_core(self.0, core, is_primary, print).await
    }

    /// Upsert a per-language, per-art `card_localizations` row. A `None`
    /// `image_path` does not clobber an existing path.
    pub async fn upsert_localization(
        &self,
        card_number: &str,
        loc: &CardLocalization,
    ) -> Result<(), RepoError> {
        crate::card::upsert_localization(self.0, card_number, loc).await
    }

    /// All cards with their localizations (for reindexing).
    pub async fn list_all_with_localizations(
        &self,
    ) -> Result<Vec<(cards::Model, Vec<card_localizations::Model>)>, RepoError> {
        crate::card::list_all_with_localizations(self.0).await
    }

    /// A card (by number) with all its localizations (all languages, all arts).
    pub async fn find_with_localizations(
        &self,
        card_number: &str,
    ) -> Result<Option<(cards::Model, Vec<card_localizations::Model>)>, RepoError> {
        crate::card::find_with_localizations(self.0, card_number).await
    }

    /// Many cards (by number) with their localizations in one `IN (…)` query.
    /// See [`crate::card::find_many_with_localizations`].
    pub async fn find_many_with_localizations(
        &self,
        card_numbers: &[String],
    ) -> Result<Vec<(cards::Model, Vec<card_localizations::Model>)>, RepoError> {
        crate::card::find_many_with_localizations(self.0, card_numbers).await
    }
}

/// User repository bound to a connection or transaction.
pub struct UserRepoRef<'a, C: ConnectionTrait>(pub(crate) &'a C);

impl<C: ConnectionTrait> UserRepoRef<'_, C> {
    pub async fn insert(
        &self,
        email: &str,
        password_hash: &str,
        display_name: &str,
    ) -> Result<entity::users::Model, RepoError> {
        crate::user::insert(self.0, email, password_hash, display_name).await
    }

    pub async fn find_by_email(
        &self,
        email: &str,
    ) -> Result<Option<entity::users::Model>, RepoError> {
        crate::user::find_by_email(self.0, email).await
    }

    pub async fn find_by_id(
        &self,
        id: uuid::Uuid,
    ) -> Result<Option<entity::users::Model>, RepoError> {
        crate::user::find_by_id(self.0, id).await
    }

    pub async fn set_display_name(&self, id: uuid::Uuid, name: &str) -> Result<(), RepoError> {
        crate::user::set_display_name(self.0, id, name).await
    }

    pub async fn set_password_hash(&self, id: uuid::Uuid, hash: &str) -> Result<(), RepoError> {
        crate::user::set_password_hash(self.0, id, hash).await
    }

    /// Change the login email (lowercased) and RESET `email_verified`.
    pub async fn set_email(&self, id: uuid::Uuid, email: &str) -> Result<(), RepoError> {
        crate::user::set_email(self.0, id, email).await
    }

    pub async fn set_email_verified(&self, id: uuid::Uuid) -> Result<(), RepoError> {
        crate::user::set_email_verified(self.0, id).await
    }
}

/// Saved-deck repository bound to a connection or transaction. All operations
/// are owner-scoped — a foreign deck id is indistinguishable from a missing one.
pub struct DeckRepoRef<'a, C: ConnectionTrait>(pub(crate) &'a C);

impl<C: ConnectionTrait> DeckRepoRef<'_, C> {
    pub async fn list(&self, user_id: uuid::Uuid) -> Result<Vec<entity::decks::Model>, RepoError> {
        crate::deck::list_by_user(self.0, user_id).await
    }

    /// Insert under the per-user cap; at the cap returns [`RepoError::Conflict`].
    pub async fn insert(
        &self,
        user_id: uuid::Uuid,
        name: &str,
        code: &str,
    ) -> Result<entity::decks::Model, RepoError> {
        crate::deck::insert(self.0, user_id, name, code).await
    }

    /// Create a browser draft once per owner under the caller's account lock.
    pub async fn insert_draft(
        &self,
        user_id: uuid::Uuid,
        draft_id: uuid::Uuid,
        name: &str,
        code: &str,
    ) -> Result<entity::decks::Model, RepoError> {
        crate::deck::insert_draft(self.0, user_id, draft_id, name, code).await
    }

    pub async fn update(
        &self,
        user_id: uuid::Uuid,
        id: uuid::Uuid,
        name: Option<&str>,
        code: Option<&str>,
    ) -> Result<entity::decks::Model, RepoError> {
        crate::deck::update(self.0, user_id, id, name, code).await
    }

    pub async fn delete(&self, user_id: uuid::Uuid, id: uuid::Uuid) -> Result<(), RepoError> {
        crate::deck::delete(self.0, user_id, id).await
    }
}

/// Replay repository bound to a connection or transaction. [`Self::get`] is a public
/// read by id; [`Self::list_by_participant`] is owner-scoped to the requesting member.
pub struct ReplayRepoRef<'a, C: ConnectionTrait>(pub(crate) &'a C);

impl<C: ConnectionTrait + sea_orm::TransactionTrait> ReplayRepoRef<'_, C> {
    pub async fn insert(
        &self,
        new: crate::replay::NewReplay,
    ) -> Result<entity::replays::Model, RepoError> {
        crate::replay::insert(self.0, new).await
    }

    pub async fn get(&self, id: uuid::Uuid) -> Result<Option<entity::replays::Model>, RepoError> {
        crate::replay::get(self.0, id).await
    }

    pub async fn list_by_participant(
        &self,
        user_id: uuid::Uuid,
        limit: u64,
        before: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Result<Vec<crate::replay::ReplaySummary>, RepoError> {
        crate::replay::list_by_participant(self.0, user_id, limit, before).await
    }
}
