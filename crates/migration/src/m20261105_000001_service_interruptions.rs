use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::ConnectionTrait;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.get_connection().execute_unprepared(
            "ALTER TABLE replay_recordings DROP CONSTRAINT replay_recordings_state_check,
             ADD CONSTRAINT replay_recordings_state_check
             CHECK (state IN ('active','retiring','pending','ready','unavailable','erased','interrupted'));
             ALTER TABLE replay_recording_commits ADD COLUMN blob_sha256 TEXT
             CHECK (blob_sha256 ~ '^[0-9a-f]{64}$')",
        ).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "ALTER TABLE replay_recordings DROP CONSTRAINT replay_recordings_state_check,
             ADD CONSTRAINT replay_recordings_state_check
             CHECK (state IN ('active','retiring','pending','ready','unavailable','erased'));
             ALTER TABLE replay_recording_commits DROP COLUMN blob_sha256",
            )
            .await?;
        Ok(())
    }
}
