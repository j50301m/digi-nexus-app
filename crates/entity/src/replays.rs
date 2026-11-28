//! `replays` — one finished match's frozen full-information replay.
//!
//! The `data` column holds the serialized `live_match::Replay` (origin + result + the frozen
//! frame stream); the row's own columns are a denormalized SUMMARY for the history list, so it
//! never has to deserialize `data` to render "P0 vs P1, winner, turn N".
//!
//! Ownership is per-seat and nullable: an online PvP match records each member's `user_id`; a
//! local hotseat match records none (it is shareable by id but appears in no member's history).
//! A user deletion nulls their ownership (`ON DELETE SET NULL`) rather than dropping a replay
//! the OTHER player may still own.

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "replays")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    /// Seat 0's owner (`None` = anonymous hotseat seat).
    pub player0_user_id: Option<Uuid>,
    /// Seat 1's owner (`None` = anonymous hotseat seat).
    pub player1_user_id: Option<Uuid>,
    /// Display-name snapshot at finish time (a later rename does not rewrite past replays).
    pub player0_name: String,
    pub player1_name: String,
    pub player0_deleted: bool,
    pub player1_deleted: bool,
    /// Winning seat projection (0 / 1); absent for draws and old unknown results.
    pub winner: Option<i16>,
    /// Explicit verdict for summaries; null keeps old undecided records distinct from draws.
    pub result: Option<Json>,
    /// The match's final elapsed-turn count — a summary marker for the list.
    pub turn_count: i32,
    /// The frozen `live_match::Replay` as jsonb. Self-contained: replaying it never touches the
    /// engine (immune to later engine/card changes).
    pub data: Json,
    pub created_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::users::Entity",
        from = "Column::Player0UserId",
        to = "super::users::Column::Id",
        on_delete = "SetNull"
    )]
    Player0,
    #[sea_orm(
        belongs_to = "super::users::Entity",
        from = "Column::Player1UserId",
        to = "super::users::Column::Id",
        on_delete = "SetNull"
    )]
    Player1,
}

impl ActiveModelBehavior for ActiveModel {}
