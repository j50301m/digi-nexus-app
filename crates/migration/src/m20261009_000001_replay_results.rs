use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::ConnectionTrait;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Replays::Table)
                    .add_column(ColumnDef::new(Replays::Result).json_binary())
                    .to_owned(),
            )
            .await?;
        // Preserve explicit frozen verdicts on reapply; a legacy null winner proves no draw.
        manager.get_connection().execute_unprepared(
            "UPDATE replays SET result = CASE
                WHEN data->'result'->>'kind' = 'draw' THEN jsonb_build_object('kind', 'draw')
                WHEN data->'result'->>'kind' = 'win' AND data->'result'->'player' IN ('0'::jsonb, '1'::jsonb)
                    THEN jsonb_build_object('kind', 'win', 'player', data->'result'->'player')
                WHEN winner IN (0, 1) THEN jsonb_build_object('kind', 'win', 'player', winner)
                ELSE NULL END"
        ).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Replays::Table)
                    .drop_column(Replays::Result)
                    .to_owned(),
            )
            .await
    }
}

#[derive(DeriveIden)]
enum Replays {
    Table,
    Result,
}
