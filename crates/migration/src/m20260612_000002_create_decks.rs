//! `decks` table: per-user saved decks, FK → users ON DELETE CASCADE.

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Decks::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Decks::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(Decks::UserId).uuid().not_null())
                    .col(ColumnDef::new(Decks::Name).text().not_null())
                    .col(ColumnDef::new(Decks::Code).text().not_null())
                    .col(
                        ColumnDef::new(Decks::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(Decks::UpdatedAt)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_decks_user")
                            .from(Decks::Table, Decks::UserId)
                            .to(Users::Table, Users::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;
        // The list endpoint always filters by owner.
        manager
            .create_index(
                Index::create()
                    .name("idx_decks_user")
                    .table(Decks::Table)
                    .col(Decks::UserId)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Decks::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum Decks {
    Table,
    Id,
    UserId,
    Name,
    Code,
    CreatedAt,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum Users {
    Table,
    Id,
}
