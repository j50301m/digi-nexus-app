use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::{ConnectionTrait, TransactionTrait};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r"
CREATE TABLE replay_recording_control (
    id SMALLINT PRIMARY KEY CHECK (id = 1),
    retired_through BIGINT NOT NULL DEFAULT 0 CHECK (retired_through >= 0)
);
INSERT INTO replay_recording_control (id) VALUES (1);

CREATE TABLE replay_recordings (
    id UUID PRIMARY KEY,
    match_id TEXT NOT NULL UNIQUE,
    room_id TEXT,
    format SMALLINT NOT NULL DEFAULT 1 CHECK (format = 1),
    origin JSONB NOT NULL,
    player0_user_id UUID REFERENCES users(id) ON DELETE SET NULL,
    player1_user_id UUID REFERENCES users(id) ON DELETE SET NULL,
    player0_name TEXT NOT NULL,
    player1_name TEXT NOT NULL,
    player0_deleted BOOLEAN NOT NULL DEFAULT FALSE,
    player1_deleted BOOLEAN NOT NULL DEFAULT FALSE,
    version BIGINT NOT NULL DEFAULT 0 CHECK (version >= 0),
    head UUID,
    next_seq INTEGER NOT NULL DEFAULT 0 CHECK (next_seq >= 0),
    turn_count INTEGER NOT NULL DEFAULT 0 CHECK (turn_count >= 0),
    result JSONB,
    state TEXT NOT NULL DEFAULT 'active'
        CHECK (state IN ('active', 'retiring', 'pending', 'ready', 'unavailable', 'erased')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    finished_at TIMESTAMPTZ
);
CREATE INDEX replay_recordings_player0 ON replay_recordings (player0_user_id, finished_at DESC);
CREATE INDEX replay_recordings_player1 ON replay_recordings (player1_user_id, finished_at DESC);
CREATE INDEX replay_recordings_pending ON replay_recordings (created_at)
    WHERE state IN ('active', 'retiring', 'pending');

CREATE TABLE replay_recording_commits (
    id UUID PRIMARY KEY,
    recording_id UUID NOT NULL REFERENCES replay_recordings(id) ON DELETE CASCADE,
    ticket BIGSERIAL NOT NULL UNIQUE,
    expected_version BIGINT NOT NULL CHECK (expected_version >= 0),
    parent_id UUID,
    from_seq INTEGER NOT NULL CHECK (from_seq >= 0),
    next_seq INTEGER NOT NULL CHECK (next_seq >= from_seq),
    payload_hash TEXT NOT NULL CHECK (payload_hash ~ '^[0-9a-f]{64}$'),
    frames JSONB,
    payload_bytes BIGINT NOT NULL CHECK (payload_bytes >= 0),
    result JSONB,
    turn_count INTEGER NOT NULL CHECK (turn_count >= 0),
    state TEXT NOT NULL DEFAULT 'prepared' CHECK (state IN ('prepared', 'confirmed', 'retired')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CHECK (frames IS NULL OR CASE WHEN jsonb_typeof(frames) = 'array'
        THEN jsonb_array_length(frames) = next_seq - from_seq ELSE FALSE END)
);
CREATE INDEX replay_recording_commits_recording ON replay_recording_commits (recording_id, expected_version);
CREATE UNIQUE INDEX replay_recording_commits_confirmed ON replay_recording_commits (recording_id, expected_version)
    WHERE state = 'confirmed';
CREATE INDEX replay_recording_commits_prepared ON replay_recording_commits (ticket) WHERE state = 'prepared';
CREATE INDEX replay_recording_commits_payloads ON replay_recording_commits (payload_bytes) WHERE frames IS NOT NULL;
",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let txn = manager.get_connection().begin().await?;
        txn.execute_unprepared("LOCK TABLE replay_recordings IN ACCESS EXCLUSIVE MODE")
            .await?;
        txn
            .execute_unprepared(
                r"DO $$ BEGIN
IF EXISTS (SELECT 1 FROM replay_recordings) THEN
 RAISE EXCEPTION 'preserve recording data before rollback';
END IF;
END $$;
DROP TABLE replay_recording_commits; DROP TABLE replay_recordings; DROP TABLE replay_recording_control;",
            )
            .await?;
        txn.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sea_orm_migration::sea_orm::{
        ConnectionTrait, Database, DatabaseBackend, Statement, TransactionTrait,
    };

    #[tokio::test]
    #[ignore = "requires an explicitly owned isolated Postgres fixture"]
    async fn rollback_preserves_work_and_unpublished_results() {
        let project = std::env::var("TEST_REPLAY_PROJECT").expect("isolated fixture required");
        let db = Database::connect(
            std::env::var("TEST_REPLAY_DATABASE_URL").expect("isolated database required"),
        )
        .await
        .unwrap();
        let owner = db
            .query_one_raw(Statement::from_string(
                DatabaseBackend::Postgres,
                "SELECT project FROM replay_test_fixture_owner WHERE id=1",
            ))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(owner.try_get::<String>("", "project").unwrap(), project);
        for state in ["active", "unavailable", "ready", "erased", "empty"] {
            let txn = db.begin().await.unwrap();
            txn.execute_unprepared("CREATE TEMP TABLE replay_recordings (LIKE public.replay_recordings INCLUDING ALL); CREATE TEMP TABLE replay_recording_commits (LIKE public.replay_recording_commits INCLUDING ALL); CREATE TEMP TABLE replay_recording_control (LIKE public.replay_recording_control INCLUDING ALL)").await.unwrap();
            if state != "empty" {
                txn.execute_raw(Statement::from_sql_and_values(DatabaseBackend::Postgres,
                "INSERT INTO replay_recordings (id,match_id,origin,player0_name,player1_name,state,result,finished_at) VALUES (gen_random_uuid(),'rollback-probe-'||gen_random_uuid()::text,'{}'::jsonb,'','',$1,CASE WHEN $1='active' THEN NULL ELSE '{\"kind\":\"win\",\"player\":1}'::jsonb END,CURRENT_TIMESTAMP)",
                vec![state.into()])).await.unwrap();
            }
            let result = Migration.down(&SchemaManager::new(&txn)).await;
            txn.rollback().await.unwrap();
            if state == "empty" {
                result.unwrap();
            } else {
                assert!(
                    result
                        .unwrap_err()
                        .to_string()
                        .contains("preserve recording data before rollback"),
                    "rollback must preserve {state} recording data"
                );
            }
            let tables=db.query_one_raw(Statement::from_string(DatabaseBackend::Postgres,
                "SELECT to_regclass('public.replay_recordings') IS NOT NULL AND to_regclass('public.replay_recording_commits') IS NOT NULL AS intact")).await.unwrap().unwrap();
            assert!(tables.try_get::<bool>("", "intact").unwrap());
        }
    }

    #[tokio::test]
    #[ignore = "requires an explicitly owned isolated Postgres fixture"]
    async fn rollback_waits_for_uncommitted_recording_writers() {
        let project = std::env::var("TEST_REPLAY_PROJECT").expect("isolated fixture required");
        let db = Database::connect(
            std::env::var("TEST_REPLAY_DATABASE_URL").expect("isolated database required"),
        )
        .await
        .unwrap();
        let owner = db
            .query_one_raw(Statement::from_string(
                DatabaseBackend::Postgres,
                "SELECT project FROM replay_test_fixture_owner WHERE id=1",
            ))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(owner.try_get::<String>("", "project").unwrap(), project);
        let schema = db
            .query_one_raw(Statement::from_string(
                DatabaseBackend::Postgres,
                "SELECT 'recording_rollback_'||replace(gen_random_uuid()::text,'-','') AS name",
            ))
            .await
            .unwrap()
            .unwrap()
            .try_get::<String>("", "name")
            .unwrap();
        assert!(
            schema.starts_with("recording_rollback_")
                && schema
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_')
        );
        db.execute_unprepared(&format!("CREATE SCHEMA {schema}; CREATE TABLE {schema}.replay_recordings (LIKE public.replay_recordings INCLUDING ALL); CREATE TABLE {schema}.replay_recording_commits (LIKE public.replay_recording_commits INCLUDING ALL); CREATE TABLE {schema}.replay_recording_control (LIKE public.replay_recording_control INCLUDING ALL)")).await.unwrap();
        let writer = db.begin().await.unwrap();
        writer
            .execute_unprepared(&format!("SET LOCAL search_path TO {schema},public"))
            .await
            .unwrap();
        writer.execute_unprepared("INSERT INTO replay_recordings (id,match_id,origin,player0_name,player1_name) VALUES (gen_random_uuid(),gen_random_uuid()::text,'{}'::jsonb,'','')").await.unwrap();
        let rollback = db.begin().await.unwrap();
        rollback
            .execute_unprepared(&format!("SET LOCAL search_path TO {schema},public"))
            .await
            .unwrap();
        let pid = rollback
            .query_one_raw(Statement::from_string(
                DatabaseBackend::Postgres,
                "SELECT pg_backend_pid() AS pid",
            ))
            .await
            .unwrap()
            .unwrap()
            .try_get::<i32>("", "pid")
            .unwrap();
        let dropping = tokio::spawn(async move {
            let result = Migration.down(&SchemaManager::new(&rollback)).await;
            rollback.rollback().await.unwrap();
            result
        });
        let mut waited = false;
        for _ in 0..100 {
            let state = db
                .query_one_raw(Statement::from_sql_and_values(
                    DatabaseBackend::Postgres,
                    "SELECT wait_event_type='Lock' AS waiting FROM pg_stat_activity WHERE pid=$1",
                    vec![pid.into()],
                ))
                .await
                .unwrap();
            if state.is_some_and(|row| {
                row.try_get::<Option<bool>>("", "waiting").unwrap() == Some(true)
            }) {
                waited = true;
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        writer.commit().await.unwrap();
        let result = dropping.await.unwrap();
        let rows = db
            .query_one_raw(Statement::from_string(
                DatabaseBackend::Postgres,
                format!("SELECT count(*)::bigint AS count FROM {schema}.replay_recordings"),
            ))
            .await
            .unwrap()
            .unwrap()
            .try_get::<i64>("", "count")
            .unwrap();
        db.execute_unprepared(&format!("DROP SCHEMA {schema} CASCADE"))
            .await
            .unwrap();
        assert!(waited, "the rollback must wait for the recording writer");
        assert_eq!(
            rows, 1,
            "the outer rollback must preserve the committed fixture row"
        );
        assert!(
            result.is_err(),
            "rollback discarded a descriptor committed while it waited"
        );
    }
}
