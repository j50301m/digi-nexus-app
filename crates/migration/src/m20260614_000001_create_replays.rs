//! `replays` table: one finished match's frozen full-information replay.
//! Per-seat ownership is nullable (anonymous hotseat seats) with FK → users ON DELETE SET
//! NULL, so deleting a user keeps a replay the other player may still own.

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Replays::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Replays::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(Replays::Player0UserId).uuid())
                    .col(ColumnDef::new(Replays::Player1UserId).uuid())
                    .col(ColumnDef::new(Replays::Player0Name).text().not_null())
                    .col(ColumnDef::new(Replays::Player1Name).text().not_null())
                    .col(ColumnDef::new(Replays::Winner).small_integer())
                    .col(
                        ColumnDef::new(Replays::TurnCount)
                            .integer()
                            .not_null()
                            .default(0),
                    )
                    .col(ColumnDef::new(Replays::Data).json_binary().not_null())
                    .col(
                        ColumnDef::new(Replays::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_replays_player0")
                            .from(Replays::Table, Replays::Player0UserId)
                            .to(Users::Table, Users::Id)
                            .on_delete(ForeignKeyAction::SetNull),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_replays_player1")
                            .from(Replays::Table, Replays::Player1UserId)
                            .to(Users::Table, Users::Id)
                            .on_delete(ForeignKeyAction::SetNull),
                    )
                    .to_owned(),
            )
            .await?;
        // "My replays" lists by participation (player0 OR player1), newest first. Two indexes
        // (one per seat) let Postgres bitmap-OR them; created_at is the sort key.
        manager
            .create_index(
                Index::create()
                    .name("idx_replays_player0")
                    .table(Replays::Table)
                    .col(Replays::Player0UserId)
                    .col(Replays::CreatedAt)
                    .to_owned(),
            )
            .await?;
        manager
            .create_index(
                Index::create()
                    .name("idx_replays_player1")
                    .table(Replays::Table)
                    .col(Replays::Player1UserId)
                    .col(Replays::CreatedAt)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Replays::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum Replays {
    Table,
    Id,
    Player0UserId,
    Player1UserId,
    Player0Name,
    Player1Name,
    Winner,
    TurnCount,
    Data,
    CreatedAt,
}

#[derive(DeriveIden)]
enum Users {
    Table,
    Id,
}
