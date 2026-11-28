//! Shared browser and BOT-view observations for aggregate-only website status.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use sea_orm::{ConnectionTrait, DatabaseBackend, FromQueryResult, Statement};
use uuid::Uuid;

use crate::RepoError;

pub async fn report_visit(
    db: &impl ConnectionTrait,
    id: Uuid,
    at: Option<DateTime<Utc>>,
    foreground: bool,
    region: Option<&str>,
) -> Result<(), RepoError> {
    db.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "WITH clock AS MATERIALIZED (SELECT COALESCE($2::timestamptz, clock_timestamp()) at),
         admitted AS (
           INSERT INTO site_status_browsers (id, first_seen_at, reported_at, foreground_at)
             SELECT $1, at, at, CASE WHEN $3 THEN at ELSE NULL END FROM clock
           ON CONFLICT (id) DO UPDATE SET
             reported_at = EXCLUDED.reported_at,
             foreground_at = COALESCE(EXCLUDED.foreground_at, site_status_browsers.foreground_at)
           WHERE site_status_browsers.reported_at <= EXCLUDED.reported_at - interval '45 seconds'
              OR ($3 AND site_status_browsers.reported_at < EXCLUDED.reported_at AND
                 (site_status_browsers.foreground_at IS NULL OR
                  site_status_browsers.foreground_at <= EXCLUDED.reported_at - interval '45 seconds'))
           RETURNING id, reported_at
         )
         INSERT INTO site_status_visits (browser_id, observed_at, region)
           SELECT id, reported_at, $4 FROM admitted",
        [
            id.into(),
            at.into(),
            foreground.into(),
            region.map(str::to_owned).into(),
        ],
    ))
    .await?;
    Ok(())
}

pub async fn report_bot_view(
    db: &impl ConnectionTrait,
    id: Uuid,
    at: Option<DateTime<Utc>>,
) -> Result<(), RepoError> {
    db.execute_raw(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "INSERT INTO site_status_bot_views (match_id, observed_at)
           VALUES ($1, COALESCE($2::timestamptz, clock_timestamp()))
         ON CONFLICT (match_id) DO UPDATE SET observed_at = EXCLUDED.observed_at
         WHERE site_status_bot_views.observed_at <= EXCLUDED.observed_at - interval '45 seconds'",
        [id.into(), at.into()],
    ))
    .await?;
    Ok(())
}

#[derive(FromQueryResult)]
struct VisitorRow {
    at: i64,
    total: i64,
    online: i64,
    since: i64,
    origins: serde_json::Value,
}

pub struct Visitors {
    pub at: i64,
    pub total: i64,
    pub online: i64,
    pub since: i64,
    pub origins: BTreeMap<String, i64>,
}

pub async fn visitors(
    db: &impl ConnectionTrait,
    at: Option<DateTime<Utc>>,
) -> Result<Visitors, RepoError> {
    // Pick the first identifiable observation still in the window. A browser with
    // only unidentified observations still belongs to the 24-hour total.
    let row = VisitorRow::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "WITH clock AS MATERIALIZED (SELECT COALESCE($1::timestamptz, clock_timestamp()) at),
         first_origin AS (
           SELECT DISTINCT ON (browser_id) region FROM site_status_visits
           WHERE observed_at > (SELECT at FROM clock) - interval '24 hours'
             AND observed_at <= (SELECT at FROM clock)
           ORDER BY browser_id, region IS NULL, observed_at
         ), totals AS (
           SELECT COALESCE(region, 'XX') region, count(*) total FROM first_origin GROUP BY 1
         )
         SELECT floor(EXTRACT(EPOCH FROM (SELECT at FROM clock)))::bigint at,
           count(*) total,
           count(*) FILTER (WHERE foreground_at > (SELECT at FROM clock) - interval '5 minutes') online,
           COALESCE(floor(EXTRACT(EPOCH FROM min(first_seen_at)))::bigint, 0) since,
           COALESCE((SELECT jsonb_object_agg(region,total) FROM totals), '{}'::jsonb) origins
         FROM site_status_browsers WHERE first_seen_at <= (SELECT at FROM clock)",
        [at.into()],
    )).one(db).await?.ok_or(RepoError::NotFound)?;
    Ok(Visitors {
        at: row.at,
        total: row.total,
        online: row.online,
        since: row.since,
        origins: serde_json::from_value(row.origins)?,
    })
}

#[derive(FromQueryResult)]
struct BotRows {
    at: i64,
    matches: serde_json::Value,
}

pub struct BotViews {
    pub at: i64,
    pub matches: Vec<Uuid>,
}

pub async fn active_bot_views(
    db: &impl ConnectionTrait,
    at: Option<DateTime<Utc>>,
) -> Result<BotViews, RepoError> {
    let row = BotRows::find_by_statement(Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        "WITH clock AS MATERIALIZED (SELECT COALESCE($1::timestamptz, clock_timestamp()) at)
         SELECT floor(EXTRACT(EPOCH FROM (SELECT at FROM clock)))::bigint at,
           COALESCE(jsonb_agg(match_id), '[]'::jsonb) matches
         FROM site_status_bot_views WHERE observed_at > (SELECT at FROM clock) - interval '5 minutes'",
        [at.into()],
    ))
    .one(db)
    .await?
    .ok_or(RepoError::NotFound)?;
    Ok(BotViews {
        at: row.at,
        matches: serde_json::from_value(row.matches)?,
    })
}

pub async fn expire(db: &impl ConnectionTrait, at: Option<DateTime<Utc>>) -> Result<(), RepoError> {
    for sql in [
        "DELETE FROM site_status_visits WHERE ctid IN (
           SELECT ctid FROM site_status_visits WHERE observed_at <= COALESCE($1::timestamptz, statement_timestamp()) - interval '24 hours'
           ORDER BY observed_at LIMIT 10000)",
        "DELETE FROM site_status_bot_views WHERE ctid IN (
           SELECT ctid FROM site_status_bot_views WHERE observed_at <= COALESCE($1::timestamptz, statement_timestamp()) - interval '5 minutes'
           ORDER BY observed_at LIMIT 10000)",
    ] {
        db.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Postgres,
            sql,
            [at.into()],
        ))
        .await?;
    }
    Ok(())
}
