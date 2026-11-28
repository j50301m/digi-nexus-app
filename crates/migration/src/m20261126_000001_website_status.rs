use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::ConnectionTrait;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.get_connection().execute_unprepared(
            "CREATE TABLE site_status_browsers (
               id UUID PRIMARY KEY,
               first_seen_at TIMESTAMPTZ NOT NULL,
               reported_at TIMESTAMPTZ NOT NULL,
               foreground_at TIMESTAMPTZ
             );
             CREATE INDEX site_status_browsers_foreground_idx ON site_status_browsers (foreground_at);
             CREATE TABLE site_status_visits (
               browser_id UUID NOT NULL REFERENCES site_status_browsers (id),
               observed_at TIMESTAMPTZ NOT NULL,
               region TEXT CHECK (region ~ '^[A-Z]{2}$'),
               PRIMARY KEY (browser_id, observed_at)
             );
             CREATE INDEX site_status_visits_expiry_idx ON site_status_visits (observed_at);
             CREATE TABLE site_status_bot_views (
               match_id UUID PRIMARY KEY,
               observed_at TIMESTAMPTZ NOT NULL
             );
             CREATE INDEX site_status_bot_views_expiry_idx ON site_status_bot_views (observed_at);",
        ).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "DROP TABLE site_status_bot_views;
             DROP TABLE site_status_visits;
             DROP TABLE site_status_browsers;",
            )
            .await?;
        Ok(())
    }
}
