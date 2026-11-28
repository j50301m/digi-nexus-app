pub use sea_orm_migration::prelude::*;

mod m20260525_000001_create_cards;
mod m20260612_000001_create_users;
mod m20260612_000002_create_decks;
mod m20260614_000001_create_replays;
mod m20261009_000001_replay_results;

mod m20261025_000001_replay_erasure;
mod m20261031_000001_replay_recordings;
mod m20261105_000001_service_interruptions;
mod m20261126_000001_website_status;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20260525_000001_create_cards::Migration),
            Box::new(m20260612_000001_create_users::Migration),
            Box::new(m20260612_000002_create_decks::Migration),
            Box::new(m20260614_000001_create_replays::Migration),
            Box::new(m20261009_000001_replay_results::Migration),
            Box::new(m20261025_000001_replay_erasure::Migration),
            Box::new(m20261031_000001_replay_recordings::Migration),
            Box::new(m20261105_000001_service_interruptions::Migration),
            Box::new(m20261126_000001_website_status::Migration),
        ]
    }
}
